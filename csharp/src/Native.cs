using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Orbit;

internal static unsafe partial class Native
{
    private const string Lib = "ricemath_orbit_capi";

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_error_kind(int code);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial byte* rm_orbit_error_kind_name(int code);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial byte* rm_orbit_version();

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_eccentric(double eccentric_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_eccentric_f32(float eccentric_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_eccentric_from_true(double true_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_eccentric_from_true_f32(float true_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_mean_from_eccentric(double eccentric_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_mean_from_eccentric_f32(float eccentric_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_hyperbolic(double hyperbolic_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_hyperbolic_f32(float hyperbolic_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hyperbolic_from_true(double true_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hyperbolic_from_true_f32(float true_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_mean_from_hyperbolic(double hyperbolic_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_mean_from_hyperbolic_f32(float hyperbolic_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_eccentric_from_mean(double mean_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_eccentric_from_mean_f32(float mean_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hyperbolic_from_mean(double mean_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hyperbolic_from_mean_f32(float mean_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_parabolic_mean(double mean_anomaly, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_parabolic_mean_f32(float mean_anomaly, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_parabolic_mean_from_true(double true_anomaly, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_parabolic_mean_from_true_f32(float true_anomaly, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_mean(double mean_anomaly, double e, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_from_mean_f32(float mean_anomaly, float e, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_stumpff_c2(double psi, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_stumpff_c2_f32(float psi, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_stumpff_c3(double psi, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_stumpff_c3_f32(float psi, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_classical_to_state(NClassical* elements, double mu, NState* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_classical_to_state_f32(NClassicalF32* elements, float mu, NStateF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_state_to_classical(NState* state, double mu, NClassical* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_state_to_classical_f32(NStateF32* state, float mu, NClassicalF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_equinoctial_to_state(NEquinoctial* elements, double mu, NState* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_equinoctial_to_state_f32(NEquinoctialF32* elements, float mu, NStateF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_state_to_equinoctial(NState* state, double mu, NEquinoctial* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_state_to_equinoctial_f32(NStateF32* state, float mu, NEquinoctialF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_classical_to_equinoctial(NClassical* elements, NEquinoctial* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_classical_to_equinoctial_f32(NClassicalF32* elements, NEquinoctialF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_equinoctial_to_classical(NEquinoctial* elements, NClassical* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_equinoctial_to_classical_f32(NEquinoctialF32* elements, NClassicalF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate(NState* state, double dt, double mu, NState* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate_f32(NStateF32* state, float dt, float mu, NStateF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_j2_rates(double a, double e, double i, double mu, double j2, double r_eq, NJ2RatesResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_j2_rates_f32(float a, float e, float i, float mu, float j2, float r_eq, NJ2RatesResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hohmann(double r1, double r2, double mu, NHohmannResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hohmann_f32(float r1, float r2, float mu, NHohmannResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_bielliptic(double r1, double rb, double r2, double mu, NBiellipticResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_bielliptic_f32(float r1, float rb, float r2, float mu, NBiellipticResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_plane_change(double v, double angle, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_plane_change_f32(float v, float angle, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_combined_plane_change(double v1, double v2, double angle, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_combined_plane_change_f32(float v1, float v2, float angle, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_universal_anomaly(double r0, double rv0, double alpha, double dt, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_universal_anomaly_f32(float r0, float rv0, float alpha, float dt, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sun_synchronous_inclination(double a, double e, double raan_dot, double mu, double j2, double r_eq, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sun_synchronous_inclination_f32(float a, float e, float raan_dot, float mu, float j2, float r_eq, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert(double* r1, double* r2, double tof, double mu, int direction, NLambertResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_f32(float* r1, float* r2, float tof, float mu, int direction, NLambertResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_nodal_period(double a, double e, double i, double mu, double j2, double r_eq, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_nodal_period_f32(float a, float e, float i, float mu, float j2, float r_eq, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_apsidal_period(double a, double e, double i, double mu, double j2, double r_eq, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_apsidal_period_f32(float a, float e, float i, float mu, float j2, float r_eq, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sun_synchronous_semi_major_axis(double e, double i, double raan_dot, double mu, double j2, double r_eq, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sun_synchronous_semi_major_axis_f32(float e, float i, float raan_dot, float mu, float j2, float r_eq, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_time_of_flight(double p, double e, double nu1, double nu2, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_time_of_flight_f32(float p, float e, float nu1, float nu2, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_at_time(double p, double e, double nu0, double dt, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_at_time_f32(float p, float e, float nu0, float dt, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_departure_delta_v(double r, double v_inf, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_departure_delta_v_f32(float r, float v_inf, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_rendezvous_phase_angle(double r1, double r2, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_rendezvous_phase_angle_f32(float r1, float r2, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_phasing(double r, double phase, uint revs, double mu, NHohmannResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_phasing_f32(float r, float phase, uint revs, float mu, NHohmannResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_flight_path_angle(double e, double nu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_flight_path_angle_f32(float e, float nu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_radius_at_true(double p, double e, double nu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_radius_at_true_f32(float p, float e, float nu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_speed_at_true(double p, double e, double nu, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_speed_at_true_f32(float p, float e, float nu, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_at_radius(double p, double e, double r, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_at_radius_f32(float p, float e, float r, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_mean_longitude_from_true(double f, double g, double true_longitude, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_mean_longitude_from_true_f32(float f, float g, float true_longitude, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_eccentric_longitude_from_mean(double f, double g, double mean_longitude, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_eccentric_longitude_from_mean_f32(float f, float g, float mean_longitude, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_longitude_from_mean(double f, double g, double mean_longitude, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_true_longitude_from_mean_f32(float f, float g, float mean_longitude, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate_j2_secular(NClassical* elements, double dt, double mu, double j2, double r_eq, NClassical* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_propagate_j2_secular_f32(NClassicalF32* elements, float dt, float mu, float j2, float r_eq, NClassicalF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_add(double* a, double* b, NVector* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_add_f32(float* a, float* b, NVectorF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sub(double* a, double* b, NVector* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sub_f32(float* a, float* b, NVectorF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_scale(double s, double* a, NVector* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_scale_f32(float s, float* a, NVectorF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_dot(double* a, double* b, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_dot_f32(float* a, float* b, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cross(double* a, double* b, NVector* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cross_f32(float* a, float* b, NVectorF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_norm(double* a, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_norm_f32(float* a, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_classical_to_delaunay(NClassical* elements, double mu, NDelaunay* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_classical_to_delaunay_f32(NClassicalF32* elements, float mu, NDelaunayF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_delaunay_to_classical(NDelaunay* d, double mu, NClassical* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_delaunay_to_classical_f32(NDelaunayF32* d, float mu, NClassicalF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_multi(double* r1, double* r2, double tof, double mu, int direction, uint revs, int right_branch, NLambertResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_multi_f32(float* r1, float* r2, float tof, float mu, int direction, uint revs, int right_branch, NLambertResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_izzo(double* r1, double* r2, double tof, double mu, int direction, NLambertResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_izzo_f32(float* r1, float* r2, float tof, float mu, int direction, NLambertResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_izzo_multi(double* r1, double* r2, double tof, double mu, int direction, uint revs, int right_branch, NLambertResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_izzo_multi_f32(float* r1, float* r2, float tof, float mu, int direction, uint revs, int right_branch, NLambertResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_min_energy(double* r1, double* r2, double mu, int direction, NPair* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_min_energy_f32(float* r1, float* r2, float mu, int direction, NPairF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_parabolic_time(double* r1, double* r2, double mu, int direction, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_lambert_parabolic_time_f32(float* r1, float* r2, float mu, int direction, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_tle_checksum(byte* line, ulong len, byte* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_parse_tle(byte* line1, ulong len1, byte* line2, ulong len2, NTle* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sgp4_init(NTle* tle, int gravity, NSgp4* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_sgp4_propagate(NSgp4* model, double minutes, NState* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cw_state_transition(double n, double t, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cw_state_transition_f32(float n, float t, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cw_propagate(NState* state, double n, double t, NState* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cw_propagate_f32(NStateF32* state, float n, float t, NStateF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cw_two_impulse(NState* state, double n, double tof, NLambertResult* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_cw_two_impulse_f32(NStateF32* state, float n, float tof, NLambertResultF32* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hill_drift_per_orbit(double da, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hill_drift_per_orbit_f32(float da, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hill_drift_rate(double n, double da, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_hill_drift_rate_f32(float n, float da, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_edelbaum_delta_v(double v0, double vf, double di, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_edelbaum_delta_v_f32(float v0, float vf, float di, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_edelbaum_start_yaw(double v0, double vf, double di, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_edelbaum_start_yaw_f32(float v0, float vf, float di, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_constant_acceleration_time(double dv, double a, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_constant_acceleration_time_f32(float dv, float a, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_oberth_excess_speed(double vInf, double dv, double rp, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_oberth_excess_speed_f32(float vInf, float dv, float rp, float mu, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_ground_track_shift(double period, double omega, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_ground_track_shift_f32(float period, float omega, float* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_repeat_ground_track_semi_major_axis(uint revs, uint days, double omega, double mu, double* @out, ErrorDetail* detail);

    [LibraryImport(Lib)]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_orbit_repeat_ground_track_semi_major_axis_f32(uint revs, uint days, float omega, float mu, float* @out, ErrorDetail* detail);
}
