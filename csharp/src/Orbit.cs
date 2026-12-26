namespace RiceMath.Orbit;

/// <summary>The functions of the orbit library.</summary>
public static unsafe partial class Orbit
{
    /// <summary>Calls the orbit library function: true from eccentric.</summary>
    public static double TrueFromEccentric(double eccentricAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_eccentric(eccentricAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true from eccentric.</summary>
    public static float TrueFromEccentric(float eccentricAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_eccentric_f32(eccentricAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: eccentric from true.</summary>
    public static double EccentricFromTrue(double trueAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_eccentric_from_true(trueAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: eccentric from true.</summary>
    public static float EccentricFromTrue(float trueAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_eccentric_from_true_f32(trueAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: mean from eccentric.</summary>
    public static double MeanFromEccentric(double eccentricAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_mean_from_eccentric(eccentricAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: mean from eccentric.</summary>
    public static float MeanFromEccentric(float eccentricAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_mean_from_eccentric_f32(eccentricAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true from hyperbolic.</summary>
    public static double TrueFromHyperbolic(double hyperbolicAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_hyperbolic(hyperbolicAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true from hyperbolic.</summary>
    public static float TrueFromHyperbolic(float hyperbolicAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_hyperbolic_f32(hyperbolicAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: hyperbolic from true.</summary>
    public static double HyperbolicFromTrue(double trueAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hyperbolic_from_true(trueAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: hyperbolic from true.</summary>
    public static float HyperbolicFromTrue(float trueAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hyperbolic_from_true_f32(trueAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: mean from hyperbolic.</summary>
    public static double MeanFromHyperbolic(double hyperbolicAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_mean_from_hyperbolic(hyperbolicAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: mean from hyperbolic.</summary>
    public static float MeanFromHyperbolic(float hyperbolicAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_mean_from_hyperbolic_f32(hyperbolicAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: eccentric from mean.</summary>
    public static double EccentricFromMean(double meanAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_eccentric_from_mean(meanAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: eccentric from mean.</summary>
    public static float EccentricFromMean(float meanAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_eccentric_from_mean_f32(meanAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: hyperbolic from mean.</summary>
    public static double HyperbolicFromMean(double meanAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hyperbolic_from_mean(meanAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: hyperbolic from mean.</summary>
    public static float HyperbolicFromMean(float meanAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hyperbolic_from_mean_f32(meanAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true from parabolic mean.</summary>
    public static double TrueFromParabolicMean(double meanAnomaly)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_parabolic_mean(meanAnomaly, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true from parabolic mean.</summary>
    public static float TrueFromParabolicMean(float meanAnomaly)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_parabolic_mean_f32(meanAnomaly, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: parabolic mean from true.</summary>
    public static double ParabolicMeanFromTrue(double trueAnomaly)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_parabolic_mean_from_true(trueAnomaly, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: parabolic mean from true.</summary>
    public static float ParabolicMeanFromTrue(float trueAnomaly)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_parabolic_mean_from_true_f32(trueAnomaly, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true from mean.</summary>
    public static double TrueFromMean(double meanAnomaly, double e)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_mean(meanAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true from mean.</summary>
    public static float TrueFromMean(float meanAnomaly, float e)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_from_mean_f32(meanAnomaly, e, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: stumpff c2.</summary>
    public static double StumpffC2(double psi)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_stumpff_c2(psi, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: stumpff c2.</summary>
    public static float StumpffC2(float psi)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_stumpff_c2_f32(psi, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: stumpff c3.</summary>
    public static double StumpffC3(double psi)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_stumpff_c3(psi, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: stumpff c3.</summary>
    public static float StumpffC3(float psi)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_stumpff_c3_f32(psi, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: classical to state.</summary>
    public static State ClassicalToState(Classical elements, double mu)
    {
        NClassical n_elements = Conv.To(elements);

        NState rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_classical_to_state(&n_elements, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: classical to state.</summary>
    public static StateF32 ClassicalToState(ClassicalF32 elements, float mu)
    {
        NClassicalF32 n_elements = Conv.To(elements);

        NStateF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_classical_to_state_f32(&n_elements, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: state to classical.</summary>
    public static Classical StateToClassical(State state, double mu)
    {
        NState n_state = Conv.To(state);

        NClassical rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_state_to_classical(&n_state, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: state to classical.</summary>
    public static ClassicalF32 StateToClassical(StateF32 state, float mu)
    {
        NStateF32 n_state = Conv.To(state);

        NClassicalF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_state_to_classical_f32(&n_state, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: equinoctial to state.</summary>
    public static State EquinoctialToState(Equinoctial elements, double mu)
    {
        NEquinoctial n_elements = Conv.To(elements);

        NState rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_equinoctial_to_state(&n_elements, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: equinoctial to state.</summary>
    public static StateF32 EquinoctialToState(EquinoctialF32 elements, float mu)
    {
        NEquinoctialF32 n_elements = Conv.To(elements);

        NStateF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_equinoctial_to_state_f32(&n_elements, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: state to equinoctial.</summary>
    public static Equinoctial StateToEquinoctial(State state, double mu)
    {
        NState n_state = Conv.To(state);

        NEquinoctial rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_state_to_equinoctial(&n_state, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: state to equinoctial.</summary>
    public static EquinoctialF32 StateToEquinoctial(StateF32 state, float mu)
    {
        NStateF32 n_state = Conv.To(state);

        NEquinoctialF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_state_to_equinoctial_f32(&n_state, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: classical to equinoctial.</summary>
    public static Equinoctial ClassicalToEquinoctial(Classical elements)
    {
        NClassical n_elements = Conv.To(elements);

        NEquinoctial rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_classical_to_equinoctial(&n_elements, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: classical to equinoctial.</summary>
    public static EquinoctialF32 ClassicalToEquinoctial(ClassicalF32 elements)
    {
        NClassicalF32 n_elements = Conv.To(elements);

        NEquinoctialF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_classical_to_equinoctial_f32(&n_elements, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: equinoctial to classical.</summary>
    public static Classical EquinoctialToClassical(Equinoctial elements)
    {
        NEquinoctial n_elements = Conv.To(elements);

        NClassical rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_equinoctial_to_classical(&n_elements, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: equinoctial to classical.</summary>
    public static ClassicalF32 EquinoctialToClassical(EquinoctialF32 elements)
    {
        NEquinoctialF32 n_elements = Conv.To(elements);

        NClassicalF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_equinoctial_to_classical_f32(&n_elements, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: propagate.</summary>
    public static State Propagate(State state, double dt, double mu)
    {
        NState n_state = Conv.To(state);

        NState rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate(&n_state, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: propagate.</summary>
    public static StateF32 Propagate(StateF32 state, float dt, float mu)
    {
        NStateF32 n_state = Conv.To(state);

        NStateF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate_f32(&n_state, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: j2 rates.</summary>
    public static J2RatesResult J2Rates(double a, double e, double i, double mu, double j2, double rEq)
    {
        NJ2RatesResult rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_j2_rates(a, e, i, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: j2 rates.</summary>
    public static J2RatesResultF32 J2Rates(float a, float e, float i, float mu, float j2, float rEq)
    {
        NJ2RatesResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_j2_rates_f32(a, e, i, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: hohmann.</summary>
    public static HohmannResult Hohmann(double r1, double r2, double mu)
    {
        NHohmannResult rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hohmann(r1, r2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: hohmann.</summary>
    public static HohmannResultF32 Hohmann(float r1, float r2, float mu)
    {
        NHohmannResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hohmann_f32(r1, r2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: bielliptic.</summary>
    public static BiellipticResult Bielliptic(double r1, double rb, double r2, double mu)
    {
        NBiellipticResult rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_bielliptic(r1, rb, r2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: bielliptic.</summary>
    public static BiellipticResultF32 Bielliptic(float r1, float rb, float r2, float mu)
    {
        NBiellipticResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_bielliptic_f32(r1, rb, r2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: plane change.</summary>
    public static double PlaneChange(double v, double angle)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_plane_change(v, angle, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: plane change.</summary>
    public static float PlaneChange(float v, float angle)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_plane_change_f32(v, angle, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: combined plane change.</summary>
    public static double CombinedPlaneChange(double v1, double v2, double angle)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_combined_plane_change(v1, v2, angle, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: combined plane change.</summary>
    public static float CombinedPlaneChange(float v1, float v2, float angle)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_combined_plane_change_f32(v1, v2, angle, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: universal anomaly.</summary>
    public static double UniversalAnomaly(double r0, double rv0, double alpha, double dt, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_universal_anomaly(r0, rv0, alpha, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: universal anomaly.</summary>
    public static float UniversalAnomaly(float r0, float rv0, float alpha, float dt, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_universal_anomaly_f32(r0, rv0, alpha, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: sun synchronous inclination.</summary>
    public static double SunSynchronousInclination(double a, double e, double raanDot, double mu, double j2, double rEq)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_sun_synchronous_inclination(a, e, raanDot, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: sun synchronous inclination.</summary>
    public static float SunSynchronousInclination(float a, float e, float raanDot, float mu, float j2, float rEq)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_sun_synchronous_inclination_f32(a, e, raanDot, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: lambert.</summary>
    public static LambertResult Lambert(ReadOnlySpan<double> r1, ReadOnlySpan<double> r2, double tof, double mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResult rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r1 = r1)
        {
            fixed (double* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert(p_r1, p_r2, tof, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert.</summary>
    public static LambertResultF32 Lambert(ReadOnlySpan<float> r1, ReadOnlySpan<float> r2, float tof, float mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r1 = r1)
        {
            fixed (float* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_f32(p_r1, p_r2, tof, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: nodal period.</summary>
    public static double NodalPeriod(double a, double e, double i, double mu, double j2, double rEq)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_nodal_period(a, e, i, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: nodal period.</summary>
    public static float NodalPeriod(float a, float e, float i, float mu, float j2, float rEq)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_nodal_period_f32(a, e, i, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: apsidal period.</summary>
    public static double ApsidalPeriod(double a, double e, double i, double mu, double j2, double rEq)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_apsidal_period(a, e, i, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: apsidal period.</summary>
    public static float ApsidalPeriod(float a, float e, float i, float mu, float j2, float rEq)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_apsidal_period_f32(a, e, i, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: sun synchronous semi major axis.</summary>
    public static double SunSynchronousSemiMajorAxis(double e, double i, double raanDot, double mu, double j2, double rEq)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_sun_synchronous_semi_major_axis(e, i, raanDot, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: sun synchronous semi major axis.</summary>
    public static float SunSynchronousSemiMajorAxis(float e, float i, float raanDot, float mu, float j2, float rEq)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_sun_synchronous_semi_major_axis_f32(e, i, raanDot, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: time of flight.</summary>
    public static double TimeOfFlight(double p, double e, double nu1, double nu2, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_time_of_flight(p, e, nu1, nu2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: time of flight.</summary>
    public static float TimeOfFlight(float p, float e, float nu1, float nu2, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_time_of_flight_f32(p, e, nu1, nu2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true at time.</summary>
    public static double TrueAtTime(double p, double e, double nu0, double dt, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_at_time(p, e, nu0, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true at time.</summary>
    public static float TrueAtTime(float p, float e, float nu0, float dt, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_at_time_f32(p, e, nu0, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: departure delta v.</summary>
    public static double DepartureDeltaV(double r, double vInf, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_departure_delta_v(r, vInf, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: departure delta v.</summary>
    public static float DepartureDeltaV(float r, float vInf, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_departure_delta_v_f32(r, vInf, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: rendezvous phase angle.</summary>
    public static double RendezvousPhaseAngle(double r1, double r2, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_rendezvous_phase_angle(r1, r2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: rendezvous phase angle.</summary>
    public static float RendezvousPhaseAngle(float r1, float r2, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_rendezvous_phase_angle_f32(r1, r2, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: phasing.</summary>
    public static HohmannResult Phasing(double r, double phase, uint revs, double mu)
    {
        NHohmannResult rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_phasing(r, phase, revs, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: phasing.</summary>
    public static HohmannResultF32 Phasing(float r, float phase, uint revs, float mu)
    {
        NHohmannResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_phasing_f32(r, phase, revs, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: flight path angle.</summary>
    public static double FlightPathAngle(double e, double nu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_flight_path_angle(e, nu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: flight path angle.</summary>
    public static float FlightPathAngle(float e, float nu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_flight_path_angle_f32(e, nu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: radius at true.</summary>
    public static double RadiusAtTrue(double p, double e, double nu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_radius_at_true(p, e, nu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: radius at true.</summary>
    public static float RadiusAtTrue(float p, float e, float nu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_radius_at_true_f32(p, e, nu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: speed at true.</summary>
    public static double SpeedAtTrue(double p, double e, double nu, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_speed_at_true(p, e, nu, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: speed at true.</summary>
    public static float SpeedAtTrue(float p, float e, float nu, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_speed_at_true_f32(p, e, nu, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true at radius.</summary>
    public static double TrueAtRadius(double p, double e, double r)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_at_radius(p, e, r, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true at radius.</summary>
    public static float TrueAtRadius(float p, float e, float r)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_at_radius_f32(p, e, r, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: mean longitude from true.</summary>
    public static double MeanLongitudeFromTrue(double f, double g, double trueLongitude)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_mean_longitude_from_true(f, g, trueLongitude, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: mean longitude from true.</summary>
    public static float MeanLongitudeFromTrue(float f, float g, float trueLongitude)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_mean_longitude_from_true_f32(f, g, trueLongitude, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: eccentric longitude from mean.</summary>
    public static double EccentricLongitudeFromMean(double f, double g, double meanLongitude)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_eccentric_longitude_from_mean(f, g, meanLongitude, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: eccentric longitude from mean.</summary>
    public static float EccentricLongitudeFromMean(float f, float g, float meanLongitude)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_eccentric_longitude_from_mean_f32(f, g, meanLongitude, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true longitude from mean.</summary>
    public static double TrueLongitudeFromMean(double f, double g, double meanLongitude)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_longitude_from_mean(f, g, meanLongitude, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: true longitude from mean.</summary>
    public static float TrueLongitudeFromMean(float f, float g, float meanLongitude)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_true_longitude_from_mean_f32(f, g, meanLongitude, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: propagate j2 secular.</summary>
    public static Classical PropagateJ2Secular(Classical elements, double dt, double mu, double j2, double rEq)
    {
        NClassical n_elements = Conv.To(elements);

        NClassical rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate_j2_secular(&n_elements, dt, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: propagate j2 secular.</summary>
    public static ClassicalF32 PropagateJ2Secular(ClassicalF32 elements, float dt, float mu, float j2, float rEq)
    {
        NClassicalF32 n_elements = Conv.To(elements);

        NClassicalF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate_j2_secular_f32(&n_elements, dt, mu, j2, rEq, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: add.</summary>
    public static Vector Add(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        NVector rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_a = a)
        {
            fixed (double* p_b = b)
            {
                int rmStatus = Native.rm_orbit_add(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: add.</summary>
    public static VectorF32 Add(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        NVectorF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_a = a)
        {
            fixed (float* p_b = b)
            {
                int rmStatus = Native.rm_orbit_add_f32(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: sub.</summary>
    public static Vector Sub(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        NVector rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_a = a)
        {
            fixed (double* p_b = b)
            {
                int rmStatus = Native.rm_orbit_sub(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: sub.</summary>
    public static VectorF32 Sub(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        NVectorF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_a = a)
        {
            fixed (float* p_b = b)
            {
                int rmStatus = Native.rm_orbit_sub_f32(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: scale.</summary>
    public static Vector Scale(double s, ReadOnlySpan<double> a)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        NVector rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_a = a)
        {
            int rmStatus = Native.rm_orbit_scale(s, p_a, &rmOut, &rmDetail);
            if (rmStatus != 0)
            {
                throw OrbitException.Create(rmStatus, rmDetail);
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: scale.</summary>
    public static VectorF32 Scale(float s, ReadOnlySpan<float> a)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        NVectorF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_a = a)
        {
            int rmStatus = Native.rm_orbit_scale_f32(s, p_a, &rmOut, &rmDetail);
            if (rmStatus != 0)
            {
                throw OrbitException.Create(rmStatus, rmDetail);
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: dot.</summary>
    public static double Dot(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        double rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_a = a)
        {
            fixed (double* p_b = b)
            {
                int rmStatus = Native.rm_orbit_dot(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: dot.</summary>
    public static float Dot(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        float rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_a = a)
        {
            fixed (float* p_b = b)
            {
                int rmStatus = Native.rm_orbit_dot_f32(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cross.</summary>
    public static Vector Cross(ReadOnlySpan<double> a, ReadOnlySpan<double> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        NVector rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_a = a)
        {
            fixed (double* p_b = b)
            {
                int rmStatus = Native.rm_orbit_cross(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: cross.</summary>
    public static VectorF32 Cross(ReadOnlySpan<float> a, ReadOnlySpan<float> b)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        if (b.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(b));
        }

        NVectorF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_a = a)
        {
            fixed (float* p_b = b)
            {
                int rmStatus = Native.rm_orbit_cross_f32(p_a, p_b, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: norm.</summary>
    public static double Norm(ReadOnlySpan<double> a)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        double rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_a = a)
        {
            int rmStatus = Native.rm_orbit_norm(p_a, &rmOut, &rmDetail);
            if (rmStatus != 0)
            {
                throw OrbitException.Create(rmStatus, rmDetail);
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: norm.</summary>
    public static float Norm(ReadOnlySpan<float> a)
    {
        if (a.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(a));
        }

        float rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_a = a)
        {
            int rmStatus = Native.rm_orbit_norm_f32(p_a, &rmOut, &rmDetail);
            if (rmStatus != 0)
            {
                throw OrbitException.Create(rmStatus, rmDetail);
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: classical to delaunay.</summary>
    public static Delaunay ClassicalToDelaunay(Classical elements, double mu)
    {
        NClassical n_elements = Conv.To(elements);

        NDelaunay rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_classical_to_delaunay(&n_elements, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: classical to delaunay.</summary>
    public static DelaunayF32 ClassicalToDelaunay(ClassicalF32 elements, float mu)
    {
        NClassicalF32 n_elements = Conv.To(elements);

        NDelaunayF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_classical_to_delaunay_f32(&n_elements, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: delaunay to classical.</summary>
    public static Classical DelaunayToClassical(Delaunay d, double mu)
    {
        NDelaunay n_d = Conv.To(d);

        NClassical rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_delaunay_to_classical(&n_d, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: delaunay to classical.</summary>
    public static ClassicalF32 DelaunayToClassical(DelaunayF32 d, float mu)
    {
        NDelaunayF32 n_d = Conv.To(d);

        NClassicalF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_delaunay_to_classical_f32(&n_d, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert multi.</summary>
    public static LambertResult LambertMulti(ReadOnlySpan<double> r1, ReadOnlySpan<double> r2, double tof, double mu, Direction direction, uint revs, bool rightBranch)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResult rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r1 = r1)
        {
            fixed (double* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_multi(p_r1, p_r2, tof, mu, (int)direction, revs, rightBranch ? 1 : 0, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert multi.</summary>
    public static LambertResultF32 LambertMulti(ReadOnlySpan<float> r1, ReadOnlySpan<float> r2, float tof, float mu, Direction direction, uint revs, bool rightBranch)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r1 = r1)
        {
            fixed (float* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_multi_f32(p_r1, p_r2, tof, mu, (int)direction, revs, rightBranch ? 1 : 0, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert izzo.</summary>
    public static LambertResult LambertIzzo(ReadOnlySpan<double> r1, ReadOnlySpan<double> r2, double tof, double mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResult rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r1 = r1)
        {
            fixed (double* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_izzo(p_r1, p_r2, tof, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert izzo.</summary>
    public static LambertResultF32 LambertIzzo(ReadOnlySpan<float> r1, ReadOnlySpan<float> r2, float tof, float mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r1 = r1)
        {
            fixed (float* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_izzo_f32(p_r1, p_r2, tof, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert izzo multi.</summary>
    public static LambertResult LambertIzzoMulti(ReadOnlySpan<double> r1, ReadOnlySpan<double> r2, double tof, double mu, Direction direction, uint revs, bool rightBranch)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResult rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r1 = r1)
        {
            fixed (double* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_izzo_multi(p_r1, p_r2, tof, mu, (int)direction, revs, rightBranch ? 1 : 0, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert izzo multi.</summary>
    public static LambertResultF32 LambertIzzoMulti(ReadOnlySpan<float> r1, ReadOnlySpan<float> r2, float tof, float mu, Direction direction, uint revs, bool rightBranch)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NLambertResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r1 = r1)
        {
            fixed (float* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_izzo_multi_f32(p_r1, p_r2, tof, mu, (int)direction, revs, rightBranch ? 1 : 0, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert min energy.</summary>
    public static Pair LambertMinEnergy(ReadOnlySpan<double> r1, ReadOnlySpan<double> r2, double mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NPair rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r1 = r1)
        {
            fixed (double* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_min_energy(p_r1, p_r2, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert min energy.</summary>
    public static PairF32 LambertMinEnergy(ReadOnlySpan<float> r1, ReadOnlySpan<float> r2, float mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        NPairF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r1 = r1)
        {
            fixed (float* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_min_energy_f32(p_r1, p_r2, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: lambert parabolic time.</summary>
    public static double LambertParabolicTime(ReadOnlySpan<double> r1, ReadOnlySpan<double> r2, double mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        double rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r1 = r1)
        {
            fixed (double* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_parabolic_time(p_r1, p_r2, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: lambert parabolic time.</summary>
    public static float LambertParabolicTime(ReadOnlySpan<float> r1, ReadOnlySpan<float> r2, float mu, Direction direction)
    {
        if (r1.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r1));
        }

        if (r2.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r2));
        }

        float rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r1 = r1)
        {
            fixed (float* p_r2 = r2)
            {
                int rmStatus = Native.rm_orbit_lambert_parabolic_time_f32(p_r1, p_r2, mu, (int)direction, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cw state transition.</summary>
    public static double[,] CwStateTransition(double n, double t)
    {
        double* rmBuf = stackalloc double[36];
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cw_state_transition(n, t, rmBuf, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        double[,] rmM = new double[6, 6];
        for (int k = 0; k < 36; k++)
        {
            rmM[k / 6, k % 6] = rmBuf[k];
        }

        return rmM;
    }

    /// <summary>Calls the orbit library function: cw state transition.</summary>
    public static float[,] CwStateTransition(float n, float t)
    {
        float* rmBuf = stackalloc float[36];
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cw_state_transition_f32(n, t, rmBuf, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        float[,] rmM = new float[6, 6];
        for (int k = 0; k < 36; k++)
        {
            rmM[k / 6, k % 6] = rmBuf[k];
        }

        return rmM;
    }

    /// <summary>Calls the orbit library function: cw propagate.</summary>
    public static State CwPropagate(State state, double n, double t)
    {
        NState n_state = Conv.To(state);

        NState rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cw_propagate(&n_state, n, t, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: cw propagate.</summary>
    public static StateF32 CwPropagate(StateF32 state, float n, float t)
    {
        NStateF32 n_state = Conv.To(state);

        NStateF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cw_propagate_f32(&n_state, n, t, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: cw two impulse.</summary>
    public static LambertResult CwTwoImpulse(State state, double n, double tof)
    {
        NState n_state = Conv.To(state);

        NLambertResult rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cw_two_impulse(&n_state, n, tof, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: cw two impulse.</summary>
    public static LambertResultF32 CwTwoImpulse(StateF32 state, float n, float tof)
    {
        NStateF32 n_state = Conv.To(state);

        NLambertResultF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cw_two_impulse_f32(&n_state, n, tof, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }

    /// <summary>Calls the orbit library function: hill drift per orbit.</summary>
    public static double HillDriftPerOrbit(double da)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hill_drift_per_orbit(da, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: hill drift per orbit.</summary>
    public static float HillDriftPerOrbit(float da)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hill_drift_per_orbit_f32(da, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: hill drift rate.</summary>
    public static double HillDriftRate(double n, double da)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hill_drift_rate(n, da, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: hill drift rate.</summary>
    public static float HillDriftRate(float n, float da)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_hill_drift_rate_f32(n, da, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: edelbaum delta v.</summary>
    public static double EdelbaumDeltaV(double v0, double vf, double di)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_edelbaum_delta_v(v0, vf, di, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: edelbaum delta v.</summary>
    public static float EdelbaumDeltaV(float v0, float vf, float di)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_edelbaum_delta_v_f32(v0, vf, di, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: edelbaum start yaw.</summary>
    public static double EdelbaumStartYaw(double v0, double vf, double di)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_edelbaum_start_yaw(v0, vf, di, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: edelbaum start yaw.</summary>
    public static float EdelbaumStartYaw(float v0, float vf, float di)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_edelbaum_start_yaw_f32(v0, vf, di, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: constant acceleration time.</summary>
    public static double ConstantAccelerationTime(double dv, double a)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_constant_acceleration_time(dv, a, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: constant acceleration time.</summary>
    public static float ConstantAccelerationTime(float dv, float a)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_constant_acceleration_time_f32(dv, a, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: oberth excess speed.</summary>
    public static double OberthExcessSpeed(double vInf, double dv, double rp, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_oberth_excess_speed(vInf, dv, rp, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: oberth excess speed.</summary>
    public static float OberthExcessSpeed(float vInf, float dv, float rp, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_oberth_excess_speed_f32(vInf, dv, rp, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: ground track shift.</summary>
    public static double GroundTrackShift(double period, double omega)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_ground_track_shift(period, omega, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: ground track shift.</summary>
    public static float GroundTrackShift(float period, float omega)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_ground_track_shift_f32(period, omega, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: repeat ground track semi major axis.</summary>
    public static double RepeatGroundTrackSemiMajorAxis(uint revs, uint days, double omega, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_repeat_ground_track_semi_major_axis(revs, days, omega, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: repeat ground track semi major axis.</summary>
    public static float RepeatGroundTrackSemiMajorAxis(uint revs, uint days, float omega, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_repeat_ground_track_semi_major_axis_f32(revs, days, omega, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }
}
