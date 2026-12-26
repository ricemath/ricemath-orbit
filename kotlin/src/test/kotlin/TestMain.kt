import com.ricemath.orbit.kotlin.Direction
import com.ricemath.orbit.kotlin.ErrorKind
import com.ricemath.orbit.kotlin.Lagrange
import com.ricemath.orbit.kotlin.Measured
import com.ricemath.orbit.kotlin.OrbitException
import com.ricemath.orbit.kotlin.State
import com.ricemath.orbit.kotlin.cr3bpAcceleration
import com.ricemath.orbit.kotlin.cr3bpAngularRate
import com.ricemath.orbit.kotlin.cr3bpFromSi
import com.ricemath.orbit.kotlin.cr3bpMassRatio
import com.ricemath.orbit.kotlin.cr3bpTimeFromSi
import com.ricemath.orbit.kotlin.cr3bpTimeToSi
import com.ricemath.orbit.kotlin.cr3bpToSi
import com.ricemath.orbit.kotlin.jacobiConstant
import com.ricemath.orbit.kotlin.lagrangePoints
import com.ricemath.orbit.kotlin.propagateCovariance
import com.ricemath.orbit.kotlin.propagateCovarianceWithNoise
import com.ricemath.orbit.kotlin.stateTransitionMatrix
import com.ricemath.orbit.kotlin.trueFromEccentric
import java.io.File
import java.lang.reflect.InvocationTargetException
import kotlin.math.abs
import kotlin.math.pow
import kotlin.math.sqrt

private const val WRAPPERS = "kotlin/src/main/kotlin/com/ricemath/orbit/kotlin/Orbit.kt"
private const val WRAPPER_CLASS = "com.ricemath.orbit.kotlin.OrbitKt"

private fun check(ok: Boolean, what: String) {
    if (!ok) throw AssertionError(what)
}

private fun num(s: String): Double = when (s) {
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    "nan" -> Double.NaN
    else -> s.toDouble()
}

private fun camel(s: String): String {
    val p = s.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private fun spec(function: String): String = when (function) {
    "classical_to_state" -> "Cs"
    "state_to_classical" -> "Ts"
    "equinoctial_to_state" -> "Es"
    "state_to_equinoctial" -> "Ts"
    "classical_to_equinoctial" -> "C"
    "equinoctial_to_classical" -> "E"
    "propagate" -> "Tss"
    "lambert" -> "vvssD"
    else -> ""
}

private fun recordClass(kind: Char, f32: Boolean): Class<*> {
    val n = when (kind) {
        'C' -> "Classical"
        'E' -> "Equinoctial"
        else -> "State"
    }
    return Class.forName("com.ricemath.orbit.Orbit$" + n + (if (f32) "F32" else ""))
}

private fun number(v: Double, f32: Boolean): Any = if (f32) v.toFloat() else v

private fun build(type: Class<*>, a: DoubleArray, from: Int, f32: Boolean): Any {
    val c = type.declaredConstructors[0]
    return c.newInstance(*Array(c.parameterCount) { number(a[from + it], f32) })
}

/** Calls the wrapper of [function] by reflection, like the Java replay does. */
private fun call(function: String, variant: String, a: DoubleArray, n: Int, f32: Boolean): Any? {
    val args = ArrayList<Any>()
    val types = ArrayList<Class<*>>()
    var at = 0
    val sc: Class<*> = if (f32) Float::class.javaPrimitiveType!! else Double::class.javaPrimitiveType!!
    val spec = spec(function)
    if (spec.isEmpty()) {
        for (i in 0 until n) {
            args.add(number(a[i], f32))
            types.add(sc)
        }
    }
    for (k in spec) {
        when (k) {
            's' -> {
                args.add(number(a[at++], f32))
                types.add(sc)
            }
            'v' -> {
                if (f32) {
                    args.add(floatArrayOf(a[at].toFloat(), a[at + 1].toFloat(), a[at + 2].toFloat()))
                    types.add(FloatArray::class.java)
                } else {
                    args.add(doubleArrayOf(a[at], a[at + 1], a[at + 2]))
                    types.add(DoubleArray::class.java)
                }
                at += 3
            }
            'D' -> {
                args.add(if (variant.startsWith("retro")) Direction.RETROGRADE else Direction.PROGRADE)
                types.add(Direction::class.java)
            }
            else -> {
                val rc = recordClass(k, f32)
                args.add(build(rc, a, at, f32))
                types.add(rc)
                at += rc.recordComponents.size
            }
        }
    }
    val m = Class.forName(WRAPPER_CLASS).getMethod(camel(function), *types.toTypedArray())
    try {
        return m.invoke(null, *args.toTypedArray())
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private fun field(result: Any?, name: String): Double {
    if (result is Number) return result.toDouble()
    val want = name.replace("_", "").lowercase()
    for (rc in result!!.javaClass.recordComponents) {
        if (rc.name.lowercase() == want) return (rc.accessor.invoke(result) as Number).toDouble()
    }
    throw AssertionError("no field $name")
}

private fun replay(file: String, f32: Boolean): Int {
    val eps = if (f32) 2.0.pow(-23) else 2.0.pow(-52)
    var rows = 0
    var errors = 0
    for (line in File("tests/fixtures/$file").readLines()) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val c = line.split("\t")
        val function = c[0]
        val variant = c[1]
        val a = DoubleArray(8)
        var n = 0
        for (i in 0 until 8) if (c[2 + i] != "-") a[n++] = num(c[2 + i])
        val error = c[10]
        val fieldName = if (variant.contains("/")) variant.substring(variant.indexOf('/') + 1) else variant
        val where = "$file $function $variant $line"
        rows++
        if (error != "-") {
            try {
                call(function, variant, a, n, f32)
            } catch (e: OrbitException) {
                errors++
                if (error == "NoValue") {
                    check(e.kind() == ErrorKind.NO_VALUE, "kind $where")
                } else {
                    check(e.kind() == ErrorKind.INVALID_INPUT, "kind $where")
                    check(e.field() == error.removePrefix("InvalidInput:"), "field ${e.field()} $where")
                }
                continue
            }
            throw AssertionError("no error $where")
        }
        val y = field(call(function, variant, a, n, f32), fieldName)
        val o = num(c[11])
        var bound = num(c[13]) * eps * num(c[12])
        val diff: Double
        if (c[14] != "-") {
            bound += abs(num(c[14]) - o)
            diff = abs(y - num(c[14]))
        } else {
            diff = abs(y - o)
        }
        check(diff <= bound, "value $y $where")
    }
    check(rows > 2000, "rows $rows")
    check(errors > 100, "error rows $errors")
    return rows
}

private fun lagrangePoint(p: Lagrange, n: Int) = when (n) {
    1 -> p.l1()
    2 -> p.l2()
    3 -> p.l3()
    4 -> p.l4()
    else -> p.l5()
}

private fun stateArray(s: State) = doubleArrayOf(s.rx(), s.ry(), s.rz(), s.vx(), s.vy(), s.vz())

private fun replayThreeBody(): Int {
    val eps = 2.0.pow(-52)
    val cov = DoubleArray(36)
    val diagonal = doubleArrayOf(1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12)
    for (i in 0 until 6) cov[i * 7] = diagonal[i]
    cov[3] = 3e-10
    cov[18] = 3e-10
    cov[10] = -5e-10
    cov[25] = -5e-10
    var rows = 0
    for (line in File("tests/data/three_body.tsv").readLines()) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val f = line.split("\t")
        val a = DoubleArray(8) { if (f[2 + it] == "-") 0.0 else num(f[2 + it]) }
        val oracle = num(f[10])
        val scale = num(f[11])
        val name = f[0]
        val variant = f[1]
        val state = State(a[0], a[1], a[2], a[3], a[4], a[5])
        val first = if (variant[0].isDigit()) variant[0] - '0' else 0
        val at = 6 * first + (variant.last() - '0')
        var bound = abs(oracle)
        val got: Double = when (name) {
            "lagrange_points" -> {
                bound = maxOf(bound, 1.0)
                lagrangePoint(lagrangePoints(m = a[0]), variant[1] - '0').vx()
            }
            "jacobi_constant" -> {
                bound = maxOf(bound, 1.0)
                if (variant[0] == 'L') {
                    val q = lagrangePoint(lagrangePoints(m = a[0]), variant[1] - '0')
                    jacobiConstant(doubleArrayOf(q.vx(), q.vy(), q.vz()), doubleArrayOf(0.0, 0.0, 0.0), a[0])
                } else {
                    jacobiConstant(doubleArrayOf(a[0], a[1], a[2]), doubleArrayOf(a[3], a[4], a[5]), a[6])
                }
            }
            "cr3bp_acceleration" -> {
                bound = maxOf(bound, 1.0)
                val w = cr3bpAcceleration(doubleArrayOf(a[0], a[1], a[2]), doubleArrayOf(a[3], a[4], a[5]), a[6])
                doubleArrayOf(w.vx(), w.vy(), w.vz())[first]
            }
            "state_transition_matrix" -> {
                bound = scale
                stateTransitionMatrix(state, a[6], a[7])[at]
            }
            "propagate_covariance" -> {
                bound = scale
                propagateCovariance(state, cov, a[6], a[7])[at]
            }
            "propagate_covariance_with_noise" -> {
                bound = scale
                propagateCovarianceWithNoise(state, cov, cov, a[6], a[7])[at]
            }
            "cr3bp_mass_ratio" -> cr3bpMassRatio(a[0], a[1])
            "cr3bp_angular_rate" -> cr3bpAngularRate(a[0], a[1])
            "cr3bp_time_to_si" -> cr3bpTimeToSi(a[0], a[1])
            "cr3bp_time_from_si" -> cr3bpTimeFromSi(a[0], a[1])
            "cr3bp_to_si" -> stateArray(cr3bpToSi(state, a[6], a[7]))[first]
            "cr3bp_from_si" -> stateArray(cr3bpFromSi(state, a[6], a[7]))[first]
            else -> throw AssertionError("unknown function $name")
        }
        check(abs(got - oracle) <= 64.0 * eps * bound, "$name $variant: $got vs $oracle")
        rows++
    }
    check(rows > 500, "three_body rows $rows")
    return rows
}

private fun testReplay() {
    val a = replay("values.tsv", false)
    val b = replay("values_f32.tsv", true)
    val c = replayThreeBody()
    // The replay data has no row for these functions: the output names them.
    println("replay: functions with no replay data are named in the list below")
    val covered = File("tests/fixtures/values.tsv").readLines().filter { !it.startsWith("#") }
        .map { camel(it.substringBefore("\t")) }.toSet() +
        File("tests/data/three_body.tsv").readLines().filter { !it.startsWith("#") }
            .map { camel(it.substringBefore("\t")) }.toSet()
    val wrapped = Regex("(?m)^fun (\\w+)\\(").findAll(File(WRAPPERS).readText()).map { it.groupValues[1] }.toSortedSet()
    for (name in wrapped) {
        if (name !in covered) println("  no replay data: $name (the wrapper passes its arguments to the Java method)")
    }
    println("ReplayTest ok: $a + $b + $c rows")
}

private fun testErrors() {
    try {
        trueFromEccentric(eccentricAnomaly = Double.NaN, e = 0.5)
        throw AssertionError("no error for NaN")
    } catch (e: OrbitException) {
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind ${e.kind()}")
        check(e.field() == "eccentric_anomaly", "field ${e.field()}")
        check(e.reason() == "must be finite", "reason ${e.reason()}")
    }
    try {
        Measured(1.0, -1.0)
        throw AssertionError("no error for negative std_dev")
    } catch (e: OrbitException) {
        check(e.kind() == ErrorKind.INVALID_STD_DEV, "kind ${e.kind()}")
    }
    val ok = State(1.0, 0.0, 0.0, 0.0, 1.0, 0.0)
    val bad = listOf<() -> Any?>(
        { cr3bpMassRatio(1.0, 2.0) },
        { cr3bpTimeToSi(1.0, 0.0) },
        { cr3bpToSi(ok, 0.0, 1.0) },
        { lagrangePoints(0.6) },
        { stateTransitionMatrix(ok, 1.0, 0.0) },
        { propagateCovariance(ok, DoubleArray(3), 1.0, 1.0) },
    )
    for ((i, f) in bad.withIndex()) {
        try {
            val unused = f()
            println("call $i returned ${unused?.javaClass?.simpleName}")
            throw AssertionError("no OrbitException for call $i")
        } catch (e: OrbitException) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind of call $i is ${e.kind()}")
        }
    }
    val r = trueFromEccentric(Measured(1.0, 0.01), Measured.exact(0.5))
    check(r.isAvailable && r.stdDev() > 0.0 && sqrt(r.stdDev()) > 0.0, "uncertain result")
    println("ErrorTest ok")
}

private fun headerNames(): List<String> {
    val pattern = Regex("(?m)^(?!\\s*(?://|\\*|/\\*|typedef|#))[^;(\\n]*?\\b(rm_orbit_\\w+)\\s*\\(")
    val names = ArrayList<String>()
    for (h in listOf("ricemath_orbit.h", "ricemath_orbit_uncertain.h")) {
        pattern.findAll(File("capi/include/$h").readText()).forEach { names.add(it.groupValues[1]) }
    }
    return names.distinct()
}

private fun testCoverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no function in the C headers")
    val source = File(WRAPPERS).readText()
    val wrappers = Regex("(?m)^fun (\\w+)\\((.*)$").findAll(source).map { it.groupValues[1] to it.groupValues[2] }.toList()
    val listed = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .map { it.substringBefore("\t") }.toSet()
    val missing = ArrayList<String>()
    for (c in names) {
        if (c in listed) continue
        var base = c.removePrefix("rm_orbit_")
        val f32 = base.endsWith("_f32")
        if (f32) base = base.removeSuffix("_f32")
        val found = wrappers.any { (n, rest) ->
            n == camel(base) && ((rest.contains("Float") || rest.contains("F32")) == f32 || !rest.contains(":"))
        }
        if (!found) missing.add(c)
    }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv: $missing")
    println("CoverageTest ok: ${names.size} functions, ${listed.size} listed")
}

private fun testPage() {
    val page = File("kotlin/README.md").readText()
    check(!page.contains("<!-- package: in preparation -->"), "page still in preparation")
    check(page.contains("<!-- functions:begin -->") && page.contains("<!-- functions:end -->"), "markers")
    val wrapped = Regex("(?m)^fun (\\w+)\\(").findAll(File(WRAPPERS).readText()).map { it.groupValues[1] }.toSet()
    val rows = Regex("(?m)^\\| `(\\w+)` \\|").findAll(page).map { it.groupValues[1] }.toSet()
    val notes = Regex("(?m)^Not in this language: (.*)$").find(page)?.groupValues?.get(1) ?: ""
    for (name in wrapped) {
        check(name in rows || name.removeSuffix("Propagate") in rows || notes.contains(name),
            "page has no line for $name")
    }
    println("PageTest ok: ${rows.size} table lines")
}

fun main(args: Array<String>) {
    when (val name = args.firstOrNull()) {
        "coverage" -> testCoverage()
        "replay" -> testReplay()
        "errors" -> testErrors()
        "page" -> testPage()
        else -> throw IllegalArgumentException("unknown test: $name")
    }
}
