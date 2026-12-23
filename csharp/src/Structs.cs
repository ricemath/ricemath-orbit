using System.Runtime.InteropServices;

namespace RiceMath.Orbit;

/// <summary>A vector of three numbers.</summary>
public readonly record struct Vector(double X, double Y, double Z);

/// <summary>A vector of three numbers.</summary>
public readonly record struct VectorF32(float X, float Y, float Z);

/// <summary>The C struct pair as a value.</summary>
public readonly record struct Pair(double Axis, double Time);

/// <summary>The C struct pair_f32 as a value.</summary>
public readonly record struct PairF32(float Axis, float Time);

/// <summary>The C struct delaunay as a value.</summary>
public readonly record struct Delaunay(double BigL, double BigG, double BigH, double L, double G, double H);

/// <summary>The C struct delaunay_f32 as a value.</summary>
public readonly record struct DelaunayF32(float BigL, float BigG, float BigH, float L, float G, float H);

/// <summary>The C struct tle as a value.</summary>
public readonly record struct Tle(uint Satnum, byte Classification, string Designator, uint EpochYear, double EpochDay, double Ndot, double Nddot, double Bstar, byte EphemerisType, uint ElementNumber, double Inclination, double Raan, double Eccentricity, double ArgPerigee, double MeanAnomaly, double MeanMotion, uint RevNumber);

/// <summary>The C struct state as a value.</summary>
public readonly record struct State(Vector R, Vector V);

/// <summary>The C struct state_f32 as a value.</summary>
public readonly record struct StateF32(VectorF32 R, VectorF32 V);

/// <summary>The C struct classical as a value.</summary>
public readonly record struct Classical(double P, double E, double I, double Raan, double Argp, double Nu);

/// <summary>The C struct classical_f32 as a value.</summary>
public readonly record struct ClassicalF32(float P, float E, float I, float Raan, float Argp, float Nu);

/// <summary>The C struct equinoctial as a value.</summary>
public readonly record struct Equinoctial(double P, double F, double G, double H, double K, double L);

/// <summary>The C struct equinoctial_f32 as a value.</summary>
public readonly record struct EquinoctialF32(float P, float F, float G, float H, float K, float L);

/// <summary>The C struct lambert_result as a value.</summary>
public readonly record struct LambertResult(Vector V1, Vector V2);

/// <summary>The C struct lambert_result_f32 as a value.</summary>
public readonly record struct LambertResultF32(VectorF32 V1, VectorF32 V2);

/// <summary>The C struct hohmann_result as a value.</summary>
public readonly record struct HohmannResult(double Dv1, double Dv2, double Tof);

/// <summary>The C struct hohmann_result_f32 as a value.</summary>
public readonly record struct HohmannResultF32(float Dv1, float Dv2, float Tof);

/// <summary>The C struct bielliptic_result as a value.</summary>
public readonly record struct BiellipticResult(double Dv1, double Dv2, double Dv3, double Tof);

/// <summary>The C struct bielliptic_result_f32 as a value.</summary>
public readonly record struct BiellipticResultF32(float Dv1, float Dv2, float Dv3, float Tof);

/// <summary>The C struct j2_rates_result as a value.</summary>
public readonly record struct J2RatesResult(double RaanDot, double ArgpDot, double MeanAnomalyDot);

/// <summary>The C struct j2_rates_result_f32 as a value.</summary>
public readonly record struct J2RatesResultF32(float RaanDot, float ArgpDot, float MeanAnomalyDot);

