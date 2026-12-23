namespace RiceMath.Orbit;

internal static unsafe class Conv
{
    internal static Vector From(NVector n) => new(n.v[0], n.v[1], n.v[2]);
    internal static NVector To(Vector p)
    {
        NVector n = default;
        n.v[0] = p.X;
        n.v[1] = p.Y;
        n.v[2] = p.Z;
        return n;
    }

    internal static VectorF32 From(NVectorF32 n) => new(n.v[0], n.v[1], n.v[2]);
    internal static NVectorF32 To(VectorF32 p)
    {
        NVectorF32 n = default;
        n.v[0] = p.X;
        n.v[1] = p.Y;
        n.v[2] = p.Z;
        return n;
    }

    internal static Pair From(NPair n) => new(n.axis, n.time);
    internal static NPair To(Pair p)
    {
        NPair n = default;
        n.axis = p.Axis;
        n.time = p.Time;
        return n;
    }

    internal static PairF32 From(NPairF32 n) => new(n.axis, n.time);
    internal static NPairF32 To(PairF32 p)
    {
        NPairF32 n = default;
        n.axis = p.Axis;
        n.time = p.Time;
        return n;
    }

    internal static Delaunay From(NDelaunay n) => new(n.big_l, n.big_g, n.big_h, n.l, n.g, n.h);
    internal static NDelaunay To(Delaunay p)
    {
        NDelaunay n = default;
        n.big_l = p.BigL;
        n.big_g = p.BigG;
        n.big_h = p.BigH;
        n.l = p.L;
        n.g = p.G;
        n.h = p.H;
        return n;
    }

    internal static DelaunayF32 From(NDelaunayF32 n) => new(n.big_l, n.big_g, n.big_h, n.l, n.g, n.h);
    internal static NDelaunayF32 To(DelaunayF32 p)
    {
        NDelaunayF32 n = default;
        n.big_l = p.BigL;
        n.big_g = p.BigG;
        n.big_h = p.BigH;
        n.l = p.L;
        n.g = p.G;
        n.h = p.H;
        return n;
    }

    internal static Tle From(NTle n) => new(n.satnum, n.classification, ReadAscii(n.designator, 8), n.epoch_year, n.epoch_day, n.ndot, n.nddot, n.bstar, n.ephemeris_type, n.element_number, n.inclination, n.raan, n.eccentricity, n.arg_perigee, n.mean_anomaly, n.mean_motion, n.rev_number);
    internal static NTle To(Tle p)
    {
        NTle n = default;
        n.satnum = p.Satnum;
        n.classification = p.Classification;
        WriteAscii(n.designator, 8, p.Designator);
        n.epoch_year = p.EpochYear;
        n.epoch_day = p.EpochDay;
        n.ndot = p.Ndot;
        n.nddot = p.Nddot;
        n.bstar = p.Bstar;
        n.ephemeris_type = p.EphemerisType;
        n.element_number = p.ElementNumber;
        n.inclination = p.Inclination;
        n.raan = p.Raan;
        n.eccentricity = p.Eccentricity;
        n.arg_perigee = p.ArgPerigee;
        n.mean_anomaly = p.MeanAnomaly;
        n.mean_motion = p.MeanMotion;
        n.rev_number = p.RevNumber;
        return n;
    }

    internal static State From(NState n) => new(new(n.r[0], n.r[1], n.r[2]), new(n.v[0], n.v[1], n.v[2]));
    internal static NState To(State p)
    {
        NState n = default;
        n.r[0] = p.R.X;
        n.r[1] = p.R.Y;
        n.r[2] = p.R.Z;
        n.v[0] = p.V.X;
        n.v[1] = p.V.Y;
        n.v[2] = p.V.Z;
        return n;
    }

    internal static StateF32 From(NStateF32 n) => new(new(n.r[0], n.r[1], n.r[2]), new(n.v[0], n.v[1], n.v[2]));
    internal static NStateF32 To(StateF32 p)
    {
        NStateF32 n = default;
        n.r[0] = p.R.X;
        n.r[1] = p.R.Y;
        n.r[2] = p.R.Z;
        n.v[0] = p.V.X;
        n.v[1] = p.V.Y;
        n.v[2] = p.V.Z;
        return n;
    }

    internal static Classical From(NClassical n) => new(n.p, n.e, n.i, n.raan, n.argp, n.nu);
    internal static NClassical To(Classical p)
    {
        NClassical n = default;
        n.p = p.P;
        n.e = p.E;
        n.i = p.I;
        n.raan = p.Raan;
        n.argp = p.Argp;
        n.nu = p.Nu;
        return n;
    }

    internal static ClassicalF32 From(NClassicalF32 n) => new(n.p, n.e, n.i, n.raan, n.argp, n.nu);
    internal static NClassicalF32 To(ClassicalF32 p)
    {
        NClassicalF32 n = default;
        n.p = p.P;
        n.e = p.E;
        n.i = p.I;
        n.raan = p.Raan;
        n.argp = p.Argp;
        n.nu = p.Nu;
        return n;
    }

    internal static Equinoctial From(NEquinoctial n) => new(n.p, n.f, n.g, n.h, n.k, n.l);
    internal static NEquinoctial To(Equinoctial p)
    {
        NEquinoctial n = default;
        n.p = p.P;
        n.f = p.F;
        n.g = p.G;
        n.h = p.H;
        n.k = p.K;
        n.l = p.L;
        return n;
    }

    internal static EquinoctialF32 From(NEquinoctialF32 n) => new(n.p, n.f, n.g, n.h, n.k, n.l);
    internal static NEquinoctialF32 To(EquinoctialF32 p)
    {
        NEquinoctialF32 n = default;
        n.p = p.P;
        n.f = p.F;
        n.g = p.G;
        n.h = p.H;
        n.k = p.K;
        n.l = p.L;
        return n;
    }

    internal static LambertResult From(NLambertResult n) => new(new(n.v1[0], n.v1[1], n.v1[2]), new(n.v2[0], n.v2[1], n.v2[2]));
    internal static NLambertResult To(LambertResult p)
    {
        NLambertResult n = default;
        n.v1[0] = p.V1.X;
        n.v1[1] = p.V1.Y;
        n.v1[2] = p.V1.Z;
        n.v2[0] = p.V2.X;
        n.v2[1] = p.V2.Y;
        n.v2[2] = p.V2.Z;
        return n;
    }

    internal static LambertResultF32 From(NLambertResultF32 n) => new(new(n.v1[0], n.v1[1], n.v1[2]), new(n.v2[0], n.v2[1], n.v2[2]));
    internal static NLambertResultF32 To(LambertResultF32 p)
    {
        NLambertResultF32 n = default;
        n.v1[0] = p.V1.X;
        n.v1[1] = p.V1.Y;
        n.v1[2] = p.V1.Z;
        n.v2[0] = p.V2.X;
        n.v2[1] = p.V2.Y;
        n.v2[2] = p.V2.Z;
        return n;
    }

    internal static HohmannResult From(NHohmannResult n) => new(n.dv1, n.dv2, n.tof);
    internal static NHohmannResult To(HohmannResult p)
    {
        NHohmannResult n = default;
        n.dv1 = p.Dv1;
        n.dv2 = p.Dv2;
        n.tof = p.Tof;
        return n;
    }

    internal static HohmannResultF32 From(NHohmannResultF32 n) => new(n.dv1, n.dv2, n.tof);
    internal static NHohmannResultF32 To(HohmannResultF32 p)
    {
        NHohmannResultF32 n = default;
        n.dv1 = p.Dv1;
        n.dv2 = p.Dv2;
        n.tof = p.Tof;
        return n;
    }

    internal static BiellipticResult From(NBiellipticResult n) => new(n.dv1, n.dv2, n.dv3, n.tof);
    internal static NBiellipticResult To(BiellipticResult p)
    {
        NBiellipticResult n = default;
        n.dv1 = p.Dv1;
        n.dv2 = p.Dv2;
        n.dv3 = p.Dv3;
        n.tof = p.Tof;
        return n;
    }

    internal static BiellipticResultF32 From(NBiellipticResultF32 n) => new(n.dv1, n.dv2, n.dv3, n.tof);
    internal static NBiellipticResultF32 To(BiellipticResultF32 p)
    {
        NBiellipticResultF32 n = default;
        n.dv1 = p.Dv1;
        n.dv2 = p.Dv2;
        n.dv3 = p.Dv3;
        n.tof = p.Tof;
        return n;
    }

    internal static J2RatesResult From(NJ2RatesResult n) => new(n.raan_dot, n.argp_dot, n.mean_anomaly_dot);
    internal static NJ2RatesResult To(J2RatesResult p)
    {
        NJ2RatesResult n = default;
        n.raan_dot = p.RaanDot;
        n.argp_dot = p.ArgpDot;
        n.mean_anomaly_dot = p.MeanAnomalyDot;
        return n;
    }

    internal static J2RatesResultF32 From(NJ2RatesResultF32 n) => new(n.raan_dot, n.argp_dot, n.mean_anomaly_dot);
    internal static NJ2RatesResultF32 To(J2RatesResultF32 p)
    {
        NJ2RatesResultF32 n = default;
        n.raan_dot = p.RaanDot;
        n.argp_dot = p.ArgpDot;
        n.mean_anomaly_dot = p.MeanAnomalyDot;
        return n;
    }

    internal static unsafe string ReadAscii(byte* p, int n)
    {
        int len = 0;
        while (len < n && p[len] != 0)
        {
            len++;
        }

        return System.Text.Encoding.Latin1.GetString(p, len);
    }

    internal static unsafe void WriteAscii(byte* p, int n, string s)
    {
        byte[] b = System.Text.Encoding.Latin1.GetBytes(s);
        for (int i = 0; i < n; i++)
        {
            p[i] = i < b.Length ? b[i] : (byte)0;
        }
    }
}
