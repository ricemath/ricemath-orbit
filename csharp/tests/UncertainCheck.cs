using System.Globalization;
using System.Reflection;
using RiceMath.Orbit;

// Checks of the Measured overloads and the Propagate methods against the C library.
internal static class UncertainCheck
{
    private static string Pascal(string s) => string.Concat(s.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static UncertainResult[] Call(string fn, double[] v, double s)
    {
        string name = Pascal(fn);
        MethodInfo m = typeof(Orbit).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Single(x => x.Name == name && x.GetParameters().All(p => p.ParameterType == typeof(Measured) || p.ParameterType == typeof(uint)));
        List<object> args = v.Select(x => (object)new Measured(x, s)).ToList();
        if (fn == "phasing")
        {
            args.Insert(2, 2u);
        }

        object? r = m.Invoke(null, args.ToArray());
        return r is UncertainResult[] many ? many : new[] { (UncertainResult)r! };
    }

    internal static void Scope()
    {
        int propagate = typeof(Orbit).GetMethods(BindingFlags.Public | BindingFlags.Static).Count(m => m.Name.EndsWith("Propagate", StringComparison.Ordinal) && m.ReturnType == typeof(UncertainResult[]) && m.Name != "Sgp4Propagate" && m.Name != "PropagateJ2Secular" && m.Name != "UniversalAnomaly" || m.Name == "PropagateJ2SecularPropagate");
        Check.That(propagate == 42, "propagate methods " + propagate);
    }

    internal static void Replay(string root)
    {
        int rows = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.StartsWith('#') || string.IsNullOrWhiteSpace(line))
            {
                continue;
            }

            string[] f = line.Split('\t');
            string name = f[0];
            int colon = name.IndexOf(':', StringComparison.Ordinal);
            string fn = colon < 0 ? name : name[..colon];
            string output = colon < 0 ? fn : name[(colon + 1)..];
            if (fn.StartsWith("delaunay", StringComparison.Ordinal))
            {
                continue;
            }

            double[] v = f[2].Split(',').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            int slot = (int)double.Parse(f[1], CultureInfo.InvariantCulture);
            double wantValue = double.Parse(f[3], CultureInfo.InvariantCulture);
            double wantGrad = double.Parse(f[4], CultureInfo.InvariantCulture);
            UncertainResult[] r = Call(fn, v, v.Length == 6 ? 1e-9 : 0.01);
            UncertainResult? hit = null;
            foreach (UncertainResult x in r)
            {
                if (x.Output == output || r.Length == 1 || (fn == "phasing" && x.Output == (output == "dv" ? "dv1" : "tof")))
                {
                    hit = x;
                }
            }

            Check.That(hit != null, "output " + name);
            Check.That(Math.Abs(hit!.Value - wantValue) <= 1e-9 * Math.Max(1.0, Math.Abs(wantValue)), "value " + name + " " + f[2]);
            double g = hit.Gradient[slot];
            Check.That(Math.Abs(g - wantGrad) <= 1e-6 * Math.Max(1.0, Math.Abs(wantGrad)), "gradient " + name + " " + f[2] + " slot " + slot + " got " + g + " want " + wantGrad);
            rows++;
        }

        Check.That(rows > 40, "replayed rows " + rows);
    }

    // Plain calls with double and float arguments must compile without a cast and keep their bits.
    internal static void PlainCalls()
    {
        double d = Orbit.RadiusAtTrue(7000.0, 0.1, 0.5);
        float f = Orbit.RadiusAtTrue(7000.0f, 0.1f, 0.5f);
        HohmannResult h = Orbit.Hohmann(7000, 9000, 398600);
        double mixed = Orbit.TrueFromEccentric(0.5, 0.3);
        Check.That(d > 0 && f > 0 && h.Dv1 != 0 && mixed != 0, "plain calls");
        UncertainResult r = Orbit.RadiusAtTrue(new Measured(7000, 1), new Measured(0.1, 0.001), new Measured(0.5, 0.01));
        Check.That(BitConverter.DoubleToInt64Bits(r.Value) == BitConverter.DoubleToInt64Bits(d), "plain bits");
        UncertainResult dv2 = Orbit.Hohmann(Measured.Exact(7000), Measured.Exact(9000), Measured.Exact(398600))[1];
        Check.That(dv2.StdDev == 0.0, "exact std_dev");
        Check.That(BitConverter.DoubleToInt64Bits(dv2.Value) == BitConverter.DoubleToInt64Bits(h.Dv2), "hohmann bits");
    }

    internal static void Correlation()
    {
        double[] v = { 7000, 0.1, 0.5 };
        double[] u = { 1, 0.001, 0.01 };
        UncertainResult ind = Orbit.RadiusAtTruePropagate(v, u, default)[0];
        UncertainResult idm = Orbit.RadiusAtTruePropagate(v, u, new double[] { 1, 0, 0, 0, 1, 0, 0, 0, 1 })[0];
        Check.That(ind.StdDev == idm.StdDev, "identity equals omitted");
        double[] r = { 1, 0.5, -0.3, 0.5, 1, 0.2, -0.3, 0.2, 1 };
        UncertainResult c = Orbit.RadiusAtTruePropagate(v, u, r)[0];
        double[] g = c.Gradient;
        double var = 0;
        for (int i = 0; i < 3; i++)
        {
            for (int j = 0; j < 3; j++)
            {
                var += g[i] * g[j] * u[i] * u[j] * r[(i * 3) + j];
            }
        }

        Check.That(Math.Abs(Math.Sqrt(var) - c.StdDev) <= 1e-12 * c.StdDev, "variance sum");
        Throws(() => Orbit.RadiusAtTruePropagate(v, u, new double[] { 1, 2, 0, 2, 1, 0, 0, 0, 1 }), ErrorKind.InvalidInput, null);
    }

    internal static void Errors()
    {
        Throws(() => Orbit.TrueFromEccentric(new Measured(0.5, 0.1), new Measured(1.5, 0.01)), ErrorKind.InvalidInput, "e");
        UncertainResult w = Orbit.TrueFromEccentric(new Measured(0.5, 0.1), new Measured(0.99, 0.01));
        Check.That(w.Warnings.Count == 1 && w.Warnings[0].Contains('e', StringComparison.Ordinal), "near_limit");
        Check.That(w.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString warning");
        Throws(() => Orbit.HohmannPropagate(new double[2], new double[3], default), ErrorKind.InvalidInput, null);
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            Throws(() => Orbit.TrueFromEccentric(new Measured(0.5, bad), new Measured(0.3, 0.0)), ErrorKind.InvalidInput, "std_dev");
        }

        UncertainResult[] all = Orbit.Hohmann(Measured.Exact(7000), Measured.Exact(9000), Measured.Exact(398600));
        Check.That(all.All(x => x.IsAvailable && x.Warnings.Count == 0), "available outputs");
    }

    private static void Throws(Action action, ErrorKind kind, string? field)
    {
        try
        {
            action();
        }
        catch (OrbitException e)
        {
            Check.That(e.Kind == kind, "kind " + e.Kind);
            Check.That(field == null || e.Field == field, "field " + e.Field);
            return;
        }

        throw new InvalidOperationException("no error was thrown");
    }
}
