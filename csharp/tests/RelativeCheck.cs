using System.Globalization;
using RiceMath.Orbit;

// Replay of tests/data/relative.tsv (read in place) with the tolerance of tests/relative.rs.
internal static class RelativeCheck
{
    private static double[] Vec(double[] a, int at) => new[] { a[at], a[at + 1], a[at + 2] };

    private static double Num(string s) => s switch
    {
        "inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        "nan" => double.NaN,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static State Pair(double[] a) => new(new(a[2], a[3], a[4]), new(a[5], a[6], a[7]));

    private static double Call(string function, string variant, double[] a)
    {
        int Index(int i) => i < variant.Length ? variant[i] - '0' : 0;
        switch (function)
        {
            case "cw_state_transition":
                return Orbit.CwStateTransition(a[0], a[1])[Index(0), Index(1)];
            case "cw_propagate":
                State s = Orbit.CwPropagate(Pair(a), a[0], a[1]);
                return new[] { s.R.X, s.R.Y, s.R.Z, s.V.X, s.V.Y, s.V.Z }[Index(0)];
            case "cw_two_impulse":
                LambertResult l = Orbit.CwTwoImpulse(Pair(a), a[0], a[1]);
                Vector d = variant.StartsWith("dv1", StringComparison.Ordinal) ? l.V1 : l.V2;
                return new[] { d.X, d.Y, d.Z }[Index(3)];
            case "hill_drift_per_orbit":
                return Orbit.HillDriftPerOrbit(a[0]);
            case "hill_drift_rate":
                return Orbit.HillDriftRate(a[0], a[1]);
            case "edelbaum_delta_v":
                return Orbit.EdelbaumDeltaV(a[0], a[1], a[2]);
            case "edelbaum_start_yaw":
                return Orbit.EdelbaumStartYaw(a[0], a[1], a[2]);
            case "constant_acceleration_time":
                return Orbit.ConstantAccelerationTime(a[0], a[1]);
            case "oberth_excess_speed":
                return Orbit.OberthExcessSpeed(a[0], a[1], a[2], a[3]);
            case "ground_track_shift":
                return Orbit.GroundTrackShift(a[0], a[1]);
            case "repeat_ground_track_semi_major_axis":
                return Orbit.RepeatGroundTrackSemiMajorAxis((uint)a[0], (uint)a[1], a[2], a[3]);
            default:
                throw new InvalidOperationException("unknown function " + function);
        }
    }

    internal static void Replay(string root)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests", "data", "relative.tsv"));
        int rows = 0;
        int errors = 0;
        foreach (string line in lines.Where(l => !l.StartsWith('#')).Skip(1))
        {
            string[] f = line.Split('\t');
            Check.That(f.Length == 14, "malformed row: " + line);
            double[] a = f[2..10].Where(x => x != "-").Select(Num).ToArray();
            rows++;
            if (f[10] == "-")
            {
                double oracle = double.Parse(f[11], CultureInfo.InvariantCulture);
                double scale = double.Parse(f[12], CultureInfo.InvariantCulture);
                double k = double.Parse(f[13], CultureInfo.InvariantCulture);
                double got = Call(f[0], f[1], a);
                Check.That(Math.Abs(got - oracle) <= k * 2.220446049250313e-16 * scale, line + ": got " + got);
            }
            else
            {
                errors++;
                ErrorKind want = f[10] == "!" ? ErrorKind.NoValue : ErrorKind.InvalidInput;
                try
                {
                    Call(f[0], f[1], a);
                }
                catch (OrbitException e)
                {
                    Check.That(e.Kind == want, line + ": kind " + e.Kind);
                    continue;
                }

                throw new InvalidOperationException("no error for " + line);
            }
        }

        Check.That(rows > 500 && errors > 10, "rows " + rows + " errors " + errors);
    }

    internal static void Single()
    {
        State s = Orbit.CwPropagate(new State(new(100, -250, 40), new(0.2, -0.1, 0.05)), 0.00113, 1700);
        Check.That(Math.Abs(s.R.X - 431.46014095872) < 1e-8, "propagate x");
        StateF32 f = Orbit.CwPropagate(new StateF32(new(100f, -250f, 40f), new(0.2f, -0.1f, 0.05f)), 0.00113f, 1700f);
        Check.That(Math.Abs(f.R.X - 431.46f) < 0.05f, "propagate f32 x");
        Check.That(Math.Abs(Orbit.HillDriftRate(0.00113f, 1f) - Orbit.HillDriftRate(0.00113, 1.0)) < 1e-6, "f32 drift rate");
        Check.That(Orbit.CwStateTransition(0.00113f, 1700f).GetLength(0) == 6, "matrix f32");
        try
        {
            Orbit.ConstantAccelerationTime(1.0, -1.0);
        }
        catch (OrbitException e)
        {
            Check.That(e.Kind == ErrorKind.InvalidInput && e.Argument == 1, "invalid input names the argument");
            return;
        }

        throw new InvalidOperationException("no error for a negative acceleration");
    }
}
