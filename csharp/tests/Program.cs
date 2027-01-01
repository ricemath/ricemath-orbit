using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Orbit;

// A console test program: it returns a non-zero exit code when a check fails.
internal static class Program
{
    private static int failures;

    private static int Main()
    {
        string root = FindRoot();
        Run("replay f64", () => Replay.Run(root, "values.tsv", false));
        Run("replay f32", () => Replay.Run(root, "values_f32.tsv", true));
        Run("coverage", () => Coverage.Run(root));
        Run("relative motion and low thrust", () => RelativeCheck.Replay(root));
        Run("relative single checks", RelativeCheck.Single);
        Run("errors", Errors.Run);
        Run("three-body and covariance", () => ThreeBodyCheck.Run(root));
        Run("uncertain scope", UncertainCheck.Scope);
        Run("uncertain replay", () => UncertainCheck.Replay(root));
        Run("uncertain plain calls", UncertainCheck.PlainCalls);
        Run("uncertain correlation", UncertainCheck.Correlation);
        Run("uncertain errors", UncertainCheck.Errors);
        Run("threads", Threads.Run);
        Run("tle and sgp4", Sgp4Check.Run);
        Run("readme", () => Readme.Run(root));
        Console.WriteLine(failures == 0 ? "C# tests OK" : "C# tests FAILED: " + failures);
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok   " + name);
        }
        catch (Exception e)
        {
            failures++;
            Console.WriteLine("FAIL " + name + ": " + e.Message);
        }
    }

    private static string FindRoot()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir != null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_orbit.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }

        return dir ?? throw new InvalidOperationException("The repository root was not found.");
    }
}

internal static class Check
{
    internal static void That(bool ok, string message)
    {
        if (!ok)
        {
            throw new InvalidOperationException(message);
        }
    }
}

internal static class Replay
{
    private static double Num(string s) => s switch
    {
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        "nan" => double.NaN,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static string Spec(string function) => function switch
    {
        "classical_to_state" => "Cs",
        "state_to_classical" => "Ts",
        "equinoctial_to_state" => "Es",
        "state_to_equinoctial" => "Ts",
        "classical_to_equinoctial" => "C",
        "equinoctial_to_classical" => "E",
        "propagate" => "Tss",
        _ => string.Empty,
    };

    private static Type RecordType(char kind, bool f32)
    {
        string n = kind switch
        {
            'C' => "Classical",
            'E' => "Equinoctial",
            _ => "State",
        };
        return typeof(Orbit).Assembly.GetType("RiceMath.Orbit." + n + (f32 ? "F32" : ""), true)!;
    }

    private static object Build(Type t, double[] a, ref int at)
    {
        if (t == typeof(double))
        {
            return a[at++];
        }

        if (t == typeof(float))
        {
            return (float)a[at++];
        }

        ConstructorInfo ctor = t.GetConstructors().Single(c => c.GetParameters().Length > 0);
        ParameterInfo[] ps = ctor.GetParameters();
        object[] args = new object[ps.Length];
        for (int i = 0; i < ps.Length; i++)
        {
            args[i] = Build(ps[i].ParameterType, a, ref at);
        }

        return ctor.Invoke(args);
    }

    private static string Pascal(string s) =>
        string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static object Call(string function, string variant, double[] a, int n, bool f32)
    {
        if (function == "lambert")
        {
            Direction d = variant.StartsWith("retro", StringComparison.Ordinal) ? Direction.Retrograde : Direction.Prograde;
            if (f32)
            {
                float[] r1 = { (float)a[0], (float)a[1], (float)a[2] };
                float[] r2 = { (float)a[3], (float)a[4], (float)a[5] };
                return Orbit.Lambert(r1, r2, (float)a[6], (float)a[7], d);
            }

            return Orbit.Lambert(new[] { a[0], a[1], a[2] }, new[] { a[3], a[4], a[5] }, a[6], a[7], d);
        }

        string spec = Spec(function);
        Type sc = f32 ? typeof(float) : typeof(double);
        List<Type> types = new();
        List<object> args = new();
        int at = 0;
        if (spec.Length == 0)
        {
            for (int i = 0; i < n; i++)
            {
                types.Add(sc);
                args.Add(Build(sc, a, ref at));
            }
        }

        foreach (char k in spec)
        {
            Type t = k == 's' ? sc : RecordType(k, f32);
            types.Add(t);
            args.Add(Build(t, a, ref at));
        }

        MethodInfo m = typeof(Orbit).GetMethod(Pascal(function), types.ToArray())
            ?? throw new InvalidOperationException("no method " + function);
        try
        {
            return m.Invoke(null, args.ToArray())!;
        }
        catch (TargetInvocationException e) when (e.InnerException is not null)
        {
            throw e.InnerException;
        }
    }

    private static double Field(object result, string name)
    {
        if (result is double or float)
        {
            return Convert.ToDouble(result, CultureInfo.InvariantCulture);
        }

        string want = name.Replace("_", string.Empty, StringComparison.Ordinal);
        PropertyInfo? whole = result.GetType().GetProperty(want, BindingFlags.Public | BindingFlags.Instance | BindingFlags.IgnoreCase);
        if (whole != null)
        {
            return Convert.ToDouble(whole.GetValue(result), CultureInfo.InvariantCulture);
        }

        int cut = name.LastIndexOf('_');
        Check.That(cut > 0, "no field " + name);
        object inner = result.GetType().GetProperty(name[..cut].Replace("_", string.Empty, StringComparison.Ordinal), BindingFlags.Public | BindingFlags.Instance | BindingFlags.IgnoreCase)!.GetValue(result)!;
        return Convert.ToDouble(inner.GetType().GetProperty(name[(cut + 1)..].ToUpperInvariant())!.GetValue(inner), CultureInfo.InvariantCulture);
    }

    internal static void Run(string root, string file, bool f32)
    {
        double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
        int rows = 0;
        int errors = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "fixtures", file)))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal))
            {
                continue;
            }

            string[] c = line.Split('\t');
            string function = c[0];
            string variant = c[1];
            double[] a = new double[8];
            int n = 0;
            for (int i = 0; i < 8; i++)
            {
                if (c[2 + i] != "-")
                {
                    a[n++] = Num(c[2 + i]);
                }
            }

            string error = c[10];
            string field = variant.Contains('/', StringComparison.Ordinal) ? variant[(variant.IndexOf('/', StringComparison.Ordinal) + 1)..] : variant;
            string where = file + " " + function + " " + variant + " " + line;
            rows++;
            if (error != "-")
            {
                try
                {
                    Call(function, variant, a, n, f32);
                }
                catch (OrbitException e)
                {
                    errors++;
                    if (error == "NoValue")
                    {
                        Check.That(e.Kind == ErrorKind.NoValue, "kind " + where);
                    }
                    else
                    {
                        Check.That(e.Kind == ErrorKind.InvalidInput, "kind " + where);
                        Check.That(e.Field == error["InvalidInput:".Length..], "field " + e.Field + " " + where);
                    }

                    continue;
                }

                throw new InvalidOperationException("no error " + where);
            }

            double y = Field(Call(function, variant, a, n, f32), field);
            double o = Num(c[11]);
            double scale = Num(c[12]);
            double k = Num(c[13]);
            bool hasX = c[14] != "-";
            double bound = k * eps * scale;
            double diff;
            if (hasX)
            {
                bound += Math.Abs(Num(c[14]) - o);
                diff = Math.Abs(y - Num(c[14]));
            }
            else
            {
                diff = Math.Abs(y - o);
            }

            Check.That(diff <= bound, "value " + y.ToString("R", CultureInfo.InvariantCulture) + " " + where);
        }

        Check.That(rows > 2000, "rows " + rows);
        Check.That(errors > 0, "no error rows");
    }
}

internal static class Coverage
{
    internal static readonly Dictionary<string, string> Exceptions = new()
    {
        ["eccentric_from_mean_batch"] = "caller-buffer batches are exposed in Rust, C and Python; use EccentricFromMean for each row",
        ["true_from_mean_batch"] = "caller-buffer batches are exposed in Rust, C and Python; use TrueFromMean for each row",
        ["stumpff_c2_batch"] = "caller-buffer batches are exposed in Rust, C and Python; use StumpffC2 for each row",
        ["cr3bp_angular_rate_batch"] = "caller-buffer batches are exposed in Rust, C and Python; use Cr3bpAngularRate for each row",
        ["true_from_eccentric_ratio"] = "the forms of this language come with its own task",
        ["true_from_eccentric_i64"] = "the forms of this language come with its own task",
        ["eccentric_from_true_ratio"] = "the forms of this language come with its own task",
        ["eccentric_from_true_i64"] = "the forms of this language come with its own task",
        ["mean_from_eccentric_ratio"] = "the forms of this language come with its own task",
        ["mean_from_eccentric_i64"] = "the forms of this language come with its own task",
        ["true_from_hyperbolic_ratio"] = "the forms of this language come with its own task",
        ["true_from_hyperbolic_i64"] = "the forms of this language come with its own task",
        ["hyperbolic_from_true_ratio"] = "the forms of this language come with its own task",
        ["hyperbolic_from_true_i64"] = "the forms of this language come with its own task",
        ["mean_from_hyperbolic_ratio"] = "the forms of this language come with its own task",
        ["mean_from_hyperbolic_i64"] = "the forms of this language come with its own task",
        ["flight_path_angle_ratio"] = "the forms of this language come with its own task",
        ["flight_path_angle_i64"] = "the forms of this language come with its own task",
        ["radius_at_true_ratio"] = "the forms of this language come with its own task",
        ["radius_at_true_i64"] = "the forms of this language come with its own task",
        ["speed_at_true_ratio"] = "the forms of this language come with its own task",
        ["speed_at_true_i64"] = "the forms of this language come with its own task",
        ["true_at_radius_ratio"] = "the forms of this language come with its own task",
        ["true_at_radius_i64"] = "the forms of this language come with its own task",
        ["mean_longitude_from_true_ratio"] = "the forms of this language come with its own task",
        ["mean_longitude_from_true_i64"] = "the forms of this language come with its own task",
        ["eccentric_longitude_from_mean_ratio"] = "the forms of this language come with its own task",
        ["eccentric_longitude_from_mean_i64"] = "the forms of this language come with its own task",
        ["true_longitude_from_mean_ratio"] = "the forms of this language come with its own task",
        ["true_longitude_from_mean_i64"] = "the forms of this language come with its own task",
        ["j2_rates_ratio"] = "the forms of this language come with its own task",
        ["j2_rates_i64"] = "the forms of this language come with its own task",
        ["sun_synchronous_inclination_ratio"] = "the forms of this language come with its own task",
        ["sun_synchronous_inclination_i64"] = "the forms of this language come with its own task",
        ["nodal_period_ratio"] = "the forms of this language come with its own task",
        ["nodal_period_i64"] = "the forms of this language come with its own task",
        ["apsidal_period_ratio"] = "the forms of this language come with its own task",
        ["apsidal_period_i64"] = "the forms of this language come with its own task",
        ["sun_synchronous_semi_major_axis_ratio"] = "the forms of this language come with its own task",
        ["sun_synchronous_semi_major_axis_i64"] = "the forms of this language come with its own task",
        ["eccentric_from_mean_ratio"] = "the forms of this language come with its own task",
        ["eccentric_from_mean_i64"] = "the forms of this language come with its own task",
        ["hyperbolic_from_mean_ratio"] = "the forms of this language come with its own task",
        ["hyperbolic_from_mean_i64"] = "the forms of this language come with its own task",
        ["true_from_parabolic_mean_ratio"] = "the forms of this language come with its own task",
        ["true_from_parabolic_mean_i64"] = "the forms of this language come with its own task",
        ["parabolic_mean_from_true_ratio"] = "the forms of this language come with its own task",
        ["parabolic_mean_from_true_i64"] = "the forms of this language come with its own task",
        ["true_from_mean_ratio"] = "the forms of this language come with its own task",
        ["true_from_mean_i64"] = "the forms of this language come with its own task",
        ["time_of_flight_ratio"] = "the forms of this language come with its own task",
        ["time_of_flight_i64"] = "the forms of this language come with its own task",
        ["true_at_time_ratio"] = "the forms of this language come with its own task",
        ["true_at_time_i64"] = "the forms of this language come with its own task",
        ["edelbaum_delta_v_ratio"] = "the forms of this language come with its own task",
        ["edelbaum_delta_v_i64"] = "the forms of this language come with its own task",
        ["edelbaum_start_yaw_ratio"] = "the forms of this language come with its own task",
        ["edelbaum_start_yaw_i64"] = "the forms of this language come with its own task",
        ["constant_acceleration_time_ratio"] = "the forms of this language come with its own task",
        ["constant_acceleration_time_i64"] = "the forms of this language come with its own task",
        ["oberth_excess_speed_ratio"] = "the forms of this language come with its own task",
        ["oberth_excess_speed_i64"] = "the forms of this language come with its own task",
        ["ground_track_shift_ratio"] = "the forms of this language come with its own task",
        ["ground_track_shift_i64"] = "the forms of this language come with its own task",
        ["repeat_ground_track_semi_major_axis_ratio"] = "the forms of this language come with its own task",
        ["repeat_ground_track_semi_major_axis_i64"] = "the forms of this language come with its own task",
        ["hohmann_ratio"] = "the forms of this language come with its own task",
        ["hohmann_i64"] = "the forms of this language come with its own task",
        ["bielliptic_ratio"] = "the forms of this language come with its own task",
        ["bielliptic_i64"] = "the forms of this language come with its own task",
        ["plane_change_ratio"] = "the forms of this language come with its own task",
        ["plane_change_i64"] = "the forms of this language come with its own task",
        ["combined_plane_change_ratio"] = "the forms of this language come with its own task",
        ["combined_plane_change_i64"] = "the forms of this language come with its own task",
        ["departure_delta_v_ratio"] = "the forms of this language come with its own task",
        ["departure_delta_v_i64"] = "the forms of this language come with its own task",
        ["phasing_ratio"] = "the forms of this language come with its own task",
        ["phasing_i64"] = "the forms of this language come with its own task",
        ["rendezvous_phase_angle_ratio"] = "the forms of this language come with its own task",
        ["rendezvous_phase_angle_i64"] = "the forms of this language come with its own task",
        ["universal_anomaly_ratio"] = "the forms of this language come with its own task",
        ["universal_anomaly_i64"] = "the forms of this language come with its own task",
        ["cw_state_transition_ratio"] = "the forms of this language come with its own task",
        ["cw_state_transition_i64"] = "the forms of this language come with its own task",
        ["hill_drift_per_orbit_ratio"] = "the forms of this language come with its own task",
        ["hill_drift_per_orbit_i64"] = "the forms of this language come with its own task",
        ["hill_drift_rate_ratio"] = "the forms of this language come with its own task",
        ["hill_drift_rate_i64"] = "the forms of this language come with its own task",
        ["stumpff_c2_ratio"] = "the forms of this language come with its own task",
        ["stumpff_c2_i64"] = "the forms of this language come with its own task",
        ["stumpff_c3_ratio"] = "the forms of this language come with its own task",
        ["stumpff_c3_i64"] = "the forms of this language come with its own task",
        ["cr3bp_mass_ratio_ratio"] = "the forms of this language come with its own task",
        ["cr3bp_mass_ratio_i64"] = "the forms of this language come with its own task",
        ["lagrange_points_ratio"] = "the forms of this language come with its own task",
        ["lagrange_points_i64"] = "the forms of this language come with its own task",
        ["cr3bp_angular_rate_ratio"] = "the forms of this language come with its own task",
        ["cr3bp_angular_rate_i64"] = "the forms of this language come with its own task",
        ["cr3bp_time_to_si_ratio"] = "the forms of this language come with its own task",
        ["cr3bp_time_to_si_i64"] = "the forms of this language come with its own task",
        ["cr3bp_time_from_si_ratio"] = "the forms of this language come with its own task",
        ["cr3bp_time_from_si_i64"] = "the forms of this language come with its own task",
        ["error_kind"] = "the error kind is the Kind property of OrbitException; a status code is never returned",
        ["error_kind_name"] = "the name of the kind is the text of OrbitException; a status code is never returned",
    };

    internal static string Pascal(string s) =>
        string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    internal static void Run(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_orbit.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        MethodInfo[] methods = typeof(Orbit).GetMethods(BindingFlags.Public | BindingFlags.Static);
        int count = 0;
        foreach (Match m in Regex.Matches(header, @"^(?:const char \*|int32_t )rm_orbit_(\w+)\(", RegexOptions.Multiline))
        {
            string name = m.Groups[1].Value;
            count++;
            if (Exceptions.ContainsKey(name))
            {
                Check.That(readme.Contains("`" + name + "`", StringComparison.Ordinal), "README does not name " + name);
                continue;
            }

            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string method = Pascal(f32 ? name[..^4] : name);
            IEnumerable<MethodInfo> found = methods.Where(x => x.Name == method);
            if (f32)
            {
                found = found.Where(x => x.ReturnType.Name.EndsWith("F32", StringComparison.Ordinal) || x.ReturnType == typeof(float)
                    || x.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType.Name.EndsWith("F32", StringComparison.Ordinal) || p.ParameterType == typeof(ReadOnlySpan<float>)));
            }

            Check.That(found.Any(), "no method for " + name);
        }

        Check.That(count > 100, "functions in the header " + count);
    }
}

internal static class Errors
{
    internal static void Run()
    {
        OrbitException e = Assert(() => Orbit.Hohmann(-1.0, 2.0, 1.0));
        Check.That(e.Kind == ErrorKind.InvalidInput, "kind " + e.Kind);
        Check.That(e.Argument == 0, "argument " + e.Argument);
        Check.That(e.Field.Length > 0, "field is empty");
        Check.That(e.Message.Contains(e.Field, StringComparison.Ordinal), "message " + e.Message);
        OrbitException f = Assert(() => Orbit.Hohmann(-1f, 2f, 1f));
        Check.That(f.Kind == ErrorKind.InvalidInput, "f32 kind");
        Check.That(Assert(() => Orbit.ParseTle("x", "y")).Kind == ErrorKind.InvalidInput, "tle kind");
        bool short3 = false;
        try
        {
            Orbit.Dot(new double[] { 1, 2 }, new double[] { 1, 2, 3 });
        }
        catch (ArgumentException)
        {
            short3 = true;
        }

        Check.That(short3, "a short slice must throw ArgumentException");
        Check.That(Orbit.Hohmann(7000.0, 8000.0, 398600.4418).Tof > 0, "process still works");
    }

    private static OrbitException Assert(Action call)
    {
        try
        {
            call();
        }
        catch (OrbitException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }
}

internal static class Threads
{
    internal static void Run()
    {
        State s0 = Orbit.ClassicalToState(new Classical(7000.0, 0.01, 0.9, 0.5, 0.3, 0.2), 398600.4418);
        HohmannResult h0 = Orbit.Hohmann(7000.0, 42164.0, 398600.4418);
        int bad = 0;
        Thread[] ts = new Thread[4];
        for (int t = 0; t < ts.Length; t++)
        {
            ts[t] = new Thread(() =>
            {
                for (int i = 0; i < 2000; i++)
                {
                    if (Orbit.ClassicalToState(new Classical(7000.0, 0.01, 0.9, 0.5, 0.3, 0.2), 398600.4418) != s0
                        || Orbit.Hohmann(7000.0, 42164.0, 398600.4418) != h0)
                    {
                        Interlocked.Increment(ref bad);
                    }
                }
            });
            ts[t].Start();
        }

        foreach (Thread t in ts)
        {
            t.Join();
        }

        Check.That(bad == 0, "wrong results in threads: " + bad);
    }
}

internal static class Sgp4Check
{
    internal const string Line1 = "1 25544U 98067A   08264.51782528 -.00002182  00000-0 -11606-4 0  2927";
    internal const string Line2 = "2 25544  51.6416 247.4627 0006703 130.5360 325.0288 15.72125391563537";

    internal static void Run()
    {
        Check.That(Orbit.TleChecksum(Line1[..68]) == 7, "checksum 1");
        Check.That(Orbit.TleChecksum(Line2[..68]) == 7, "checksum 2");
        Tle tle = Orbit.ParseTle(Line1, Line2);
        Check.That(tle.Satnum == 25544, "satnum");
        Sgp4Model model = Orbit.Sgp4Init(tle, Gravity.Wgs72);
        State s = Orbit.Sgp4Propagate(model, 0.0);
        double r = Math.Sqrt((s.R.X * s.R.X) + (s.R.Y * s.R.Y) + (s.R.Z * s.R.Z));
        Check.That(r > 6500.0 && r < 7000.0, "radius " + r);
        Check.That(Orbit.Version().Length > 0, "version");
    }
}

internal static class Readme
{
    internal static string Example()
    {
        HohmannResult h = Orbit.Hohmann(6678.137, 42164.169, 398600.4418);
        return string.Create(CultureInfo.InvariantCulture, $"dv1 = {h.Dv1:F4} km/s, dv2 = {h.Dv2:F4} km/s, tof = {h.Tof:F1} s");
    }

    internal static string[] UncertainExamples()
    {
        double plain = Orbit.TrueFromMean(1.0, 0.1);
        UncertainResult r = Orbit.TrueFromMean(new Measured(1.0, 0.01), new Measured(0.1, 0.005));
        UncertainResult w = Orbit.TrueFromMean(new Measured(1.0, 0.01), new Measured(0.99, 0.01));
        CultureInfo c = CultureInfo.InvariantCulture;
        return new[]
        {
            string.Create(c, $"{plain:F6}"),
            string.Create(c, $"{r.Value:F6} +/- {r.StdDev:F6}"),
            string.Create(c, $"{w.Value:F6} +/- {w.StdDev:F6} ({w.Warnings[0]})"),
        };
    }

    internal static void Run(string root)
    {
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        foreach (string line in UncertainExamples())
        {
            Check.That(readme.Contains("\n" + line + "\n", StringComparison.Ordinal), "the uncertain example output is not in the README: " + line + " / " + string.Join(" | ", UncertainExamples()));
        }

        Check.That(readme.Contains(Example(), StringComparison.Ordinal), "the example output is not in the README: " + Example());
        Check.That(readme.Contains("<!-- user-page -->", StringComparison.Ordinal), "user-page mark");
        Check.That(readme.Contains("https://github.com/ricemath/ricemath-orbit/tree/main/csharp", StringComparison.Ordinal), "link");
        foreach (string name in typeof(Orbit).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).Where(n => !n.EndsWith("Propagate", StringComparison.Ordinal) || n == "Propagate").Distinct())
        {
            Check.That(readme.Contains("### " + name + "\n", StringComparison.Ordinal), "README has no section for " + name);
        }
    }
}
