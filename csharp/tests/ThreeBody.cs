using System.Globalization;
using RiceMath.Orbit;

// Replays tests/data/three_body.tsv through the C# methods at 64 eps and checks the README example.
internal static class ThreeBodyCheck
{
    private const double Eps = 2.220446049250313e-16;

    internal static string Example()
    {
        double m = 0.01215058560962404;
        Lagrange p = Orbit.LagrangePoints(m);
        double c = Orbit.JacobiConstant(new double[] { p.L1.X, p.L1.Y, p.L1.Z }, new double[] { 0, 0, 0 }, m);
        return string.Create(CultureInfo.InvariantCulture, $"L1 x = {p.L1.X:F9}, Jacobi constant at L1 = {c:F9}");
    }

    internal static void Run(string root)
    {
        string path = Path.Combine(root, "tests", "data", "three_body.tsv");
        double[] cov = new double[36];
        double[] diagonal = { 1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12 };
        for (int i = 0; i < 6; i++)
        {
            cov[i * 7] = diagonal[i];
        }

        cov[3] = cov[18] = 3e-10;
        cov[10] = cov[25] = -5e-10;
        Matrix6 matrix = new(cov);
        int rows = 0;
        foreach (string line in File.ReadLines(path).Where(l => !l.StartsWith('#')).Skip(1))
        {
            string[] f = line.Split('\t');
            double[] a = f.Skip(2).Take(8).Select(x => x == "-" ? 0.0 : double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            double oracle = double.Parse(f[10], CultureInfo.InvariantCulture);
            double scale = double.Parse(f[11], CultureInfo.InvariantCulture);
            string name = f[0];
            string variant = f[1];
            State state = new(new(a[0], a[1], a[2]), new(a[3], a[4], a[5]));
            int first = char.IsDigit(variant[0]) ? variant[0] - '0' : 0;
            int at = (6 * first) + (variant[^1] - '0');
            double got;
            double bound = Math.Abs(oracle);
            switch (name)
            {
                case "lagrange_points":
                    got = Point(Orbit.LagrangePoints(a[0]), variant[1] - '0').X;
                    bound = Math.Max(bound, 1);
                    break;
                case "jacobi_constant" when variant[0] == 'L':
                    Vector q = Point(Orbit.LagrangePoints(a[0]), variant[1] - '0');
                    got = Orbit.JacobiConstant(new[] { q.X, q.Y, q.Z }, new double[] { 0, 0, 0 }, a[0]);
                    bound = Math.Max(bound, 1);
                    break;
                case "jacobi_constant":
                    got = Orbit.JacobiConstant(a[..3], a[3..6], a[6]);
                    bound = Math.Max(bound, 1);
                    break;
                case "cr3bp_acceleration":
                    Vector w = Orbit.Cr3bpAcceleration(a[..3], a[3..6], a[6]);
                    got = new[] { w.X, w.Y, w.Z }[first];
                    bound = Math.Max(bound, 1);
                    break;
                case "state_transition_matrix":
                    got = Orbit.StateTransitionMatrix(state, a[6], a[7]).Values[at];
                    bound = scale;
                    break;
                case "propagate_covariance":
                    got = Orbit.PropagateCovariance(state, matrix, a[6], a[7]).Values[at];
                    bound = scale;
                    break;
                case "propagate_covariance_with_noise":
                    got = Orbit.PropagateCovarianceWithNoise(state, matrix, matrix, a[6], a[7]).Values[at];
                    bound = scale;
                    break;
                case "cr3bp_mass_ratio":
                    got = Orbit.Cr3bpMassRatio(a[0], a[1]);
                    break;
                case "cr3bp_angular_rate":
                    got = Orbit.Cr3bpAngularRate(a[0], a[1]);
                    break;
                case "cr3bp_time_to_si":
                    got = Orbit.Cr3bpTimeToSi(a[0], a[1]);
                    break;
                case "cr3bp_time_from_si":
                    got = Orbit.Cr3bpTimeFromSi(a[0], a[1]);
                    break;
                case "cr3bp_to_si":
                case "cr3bp_from_si":
                    State s = name == "cr3bp_to_si" ? Orbit.Cr3bpToSi(state, a[6], a[7]) : Orbit.Cr3bpFromSi(state, a[6], a[7]);
                    got = new[] { s.R.X, s.R.Y, s.R.Z, s.V.X, s.V.Y, s.V.Z }[first];
                    break;
                default:
                    throw new InvalidOperationException("unknown function " + name);
            }

            Check.That(Math.Abs(got - oracle) <= 64 * Eps * bound, name + " " + variant + ": " + got.ToString("R", CultureInfo.InvariantCulture) + " vs " + oracle.ToString("R", CultureInfo.InvariantCulture));
            rows++;
        }

        Check.That(rows > 500, "rows " + rows);
        Invalid();
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        Check.That(readme.Contains(Example(), StringComparison.Ordinal), "the three-body example output is not in the README: " + Example());
    }

    private static Vector Point(Lagrange p, int n) => n switch { 1 => p.L1, 2 => p.L2, 3 => p.L3, 4 => p.L4, _ => p.L5 };

    private static void Invalid()
    {
        OrbitException e = Throws(() => Orbit.Cr3bpMassRatio(1.0, 2.0));
        Check.That(e.Kind == ErrorKind.InvalidInput, "kind " + e.Kind);
        Check.That(e.Field == "m2", "field " + e.Field);
        Check.That(Orbit.Cr3bpMassRatio(1f, 1f) == 0.5f, "single precision");
        bool short3 = false;
        try
        {
            Orbit.JacobiConstant(new double[] { 1, 2 }, new double[] { 0, 0, 0 }, 0.1);
        }
        catch (ArgumentException)
        {
            short3 = true;
        }

        Check.That(short3, "a short slice must throw ArgumentException");
        bool short36 = false;
        try
        {
            Orbit.PropagateCovariance(new State(new(1, 0, 0), new(0, 1, 0)), new Matrix6(new double[3]), 1.0, 1.0);
        }
        catch (ArgumentException)
        {
            short36 = true;
        }

        Check.That(short36, "a short matrix must throw ArgumentException");
    }

    private static OrbitException Throws(Action call)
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
