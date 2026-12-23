using System.Runtime.InteropServices;

namespace RiceMath.Orbit;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NVector
{
    public fixed double v[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NVectorF32
{
    public fixed float v[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NPair
{
    public double axis;
    public double time;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NPairF32
{
    public float axis;
    public float time;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NDelaunay
{
    public double big_l;
    public double big_g;
    public double big_h;
    public double l;
    public double g;
    public double h;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NDelaunayF32
{
    public float big_l;
    public float big_g;
    public float big_h;
    public float l;
    public float g;
    public float h;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NTle
{
    public uint satnum;
    public byte classification;
    public fixed byte designator[8];
    public uint epoch_year;
    public double epoch_day;
    public double ndot;
    public double nddot;
    public double bstar;
    public byte ephemeris_type;
    public uint element_number;
    public double inclination;
    public double raan;
    public double eccentricity;
    public double arg_perigee;
    public double mean_anomaly;
    public double mean_motion;
    public uint rev_number;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NState
{
    public fixed double r[3];
    public fixed double v[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NStateF32
{
    public fixed float r[3];
    public fixed float v[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NClassical
{
    public double p;
    public double e;
    public double i;
    public double raan;
    public double argp;
    public double nu;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NClassicalF32
{
    public float p;
    public float e;
    public float i;
    public float raan;
    public float argp;
    public float nu;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NEquinoctial
{
    public double p;
    public double f;
    public double g;
    public double h;
    public double k;
    public double l;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NEquinoctialF32
{
    public float p;
    public float f;
    public float g;
    public float h;
    public float k;
    public float l;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NLambertResult
{
    public fixed double v1[3];
    public fixed double v2[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NLambertResultF32
{
    public fixed float v1[3];
    public fixed float v2[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NHohmannResult
{
    public double dv1;
    public double dv2;
    public double tof;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NHohmannResultF32
{
    public float dv1;
    public float dv2;
    public float tof;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NBiellipticResult
{
    public double dv1;
    public double dv2;
    public double dv3;
    public double tof;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NBiellipticResultF32
{
    public float dv1;
    public float dv2;
    public float dv3;
    public float tof;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NJ2RatesResult
{
    public double raan_dot;
    public double argp_dot;
    public double mean_anomaly_dot;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NJ2RatesResultF32
{
    public float raan_dot;
    public float argp_dot;
    public float mean_anomaly_dot;
}
