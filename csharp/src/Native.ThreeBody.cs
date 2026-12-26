using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Orbit;

internal static unsafe partial class Native
{
    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_mass_ratio(double m1, double m2, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_mass_ratio_f32(float m1, float m2, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_angular_rate(double a, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_angular_rate_f32(float a, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_time_to_si(double t, double n, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_time_to_si_f32(float t, float n, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_time_from_si(double t, double n, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_time_from_si_f32(float t, float n, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_to_si(NState* state, double a, double n, NState* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_to_si_f32(NStateF32* state, float a, float n, NStateF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_from_si(NState* state, double a, double n, NState* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_from_si_f32(NStateF32* state, float a, float n, NStateF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_acceleration(double* r, double* v, double m, NVector* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cr3bp_acceleration_f32(float* r, float* v, float m, NVectorF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_jacobi_constant(double* r, double* v, double m, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_jacobi_constant_f32(float* r, float* v, float m, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lagrange_points(double m, NLagrange* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lagrange_points_f32(float m, NLagrangeF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_state_transition_matrix(NState* state, double dt, double mu, NMatrix6* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_state_transition_matrix_f32(NStateF32* state, float dt, float mu, NMatrix6F32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate_covariance(NState* state, NMatrix6* cov, double dt, double mu, NMatrix6* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate_covariance_f32(NStateF32* state, NMatrix6F32* cov, float dt, float mu, NMatrix6F32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate_covariance_with_noise(NState* state, NMatrix6* cov, NMatrix6* noise, double dt, double mu, NMatrix6* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate_covariance_with_noise_f32(NStateF32* state, NMatrix6F32* cov, NMatrix6F32* noise, float dt, float mu, NMatrix6F32* @out, ErrorDetail* detail);
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NLagrange
{
    public fixed double l1[3];
    public fixed double l2[3];
    public fixed double l3[3];
    public fixed double l4[3];
    public fixed double l5[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NMatrix6
{
    public fixed double m[36];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NLagrangeF32
{
    public fixed float l1[3];
    public fixed float l2[3];
    public fixed float l3[3];
    public fixed float l4[3];
    public fixed float l5[3];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NMatrix6F32
{
    public fixed float m[36];
}
