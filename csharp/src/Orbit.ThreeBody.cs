namespace RiceMath.Orbit;

/// <summary>The three-body and covariance functions of the orbit library.</summary>
public static unsafe partial class Orbit
{
    /// <summary>Calls the orbit library function: cr3bp mass ratio.</summary>
    public static double Cr3bpMassRatio(double m1, double m2)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_mass_ratio(m1, m2, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp mass ratio.</summary>
    public static float Cr3bpMassRatio(float m1, float m2)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_mass_ratio_f32(m1, m2, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp angular rate.</summary>
    public static double Cr3bpAngularRate(double a, double mu)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_angular_rate(a, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp angular rate.</summary>
    public static float Cr3bpAngularRate(float a, float mu)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_angular_rate_f32(a, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp time to si.</summary>
    public static double Cr3bpTimeToSi(double t, double n)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_time_to_si(t, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp time to si.</summary>
    public static float Cr3bpTimeToSi(float t, float n)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_time_to_si_f32(t, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp time from si.</summary>
    public static double Cr3bpTimeFromSi(double t, double n)
    {
        double rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_time_from_si(t, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp time from si.</summary>
    public static float Cr3bpTimeFromSi(float t, float n)
    {
        float rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_time_from_si_f32(t, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: cr3bp to si.</summary>
    public static State Cr3bpToSi(State state, double a, double n)
    {
        NState n_state = ToNative(state);
        NState rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_to_si(&n_state, a, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: cr3bp to si.</summary>
    public static StateF32 Cr3bpToSi(StateF32 state, float a, float n)
    {
        NStateF32 n_state = ToNative(state);
        NStateF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_to_si_f32(&n_state, a, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: cr3bp from si.</summary>
    public static State Cr3bpFromSi(State state, double a, double n)
    {
        NState n_state = ToNative(state);
        NState rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_from_si(&n_state, a, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: cr3bp from si.</summary>
    public static StateF32 Cr3bpFromSi(StateF32 state, float a, float n)
    {
        NStateF32 n_state = ToNative(state);
        NStateF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_cr3bp_from_si_f32(&n_state, a, n, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: cr3bp acceleration.</summary>
    public static Vector Cr3bpAcceleration(ReadOnlySpan<double> r, ReadOnlySpan<double> v, double m)
    {
        if (r.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r));
        }

        if (v.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(v));
        }

        NVector rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r = r)
        {
            fixed (double* p_v = v)
            {
                int rmStatus = Native.rm_orbit_cr3bp_acceleration(p_r, p_v, m, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: cr3bp acceleration.</summary>
    public static VectorF32 Cr3bpAcceleration(ReadOnlySpan<float> r, ReadOnlySpan<float> v, float m)
    {
        if (r.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r));
        }

        if (v.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(v));
        }

        NVectorF32 rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r = r)
        {
            fixed (float* p_v = v)
            {
                int rmStatus = Native.rm_orbit_cr3bp_acceleration_f32(p_r, p_v, m, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: jacobi constant.</summary>
    public static double JacobiConstant(ReadOnlySpan<double> r, ReadOnlySpan<double> v, double m)
    {
        if (r.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r));
        }

        if (v.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(v));
        }

        double rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (double* p_r = r)
        {
            fixed (double* p_v = v)
            {
                int rmStatus = Native.rm_orbit_jacobi_constant(p_r, p_v, m, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: jacobi constant.</summary>
    public static float JacobiConstant(ReadOnlySpan<float> r, ReadOnlySpan<float> v, float m)
    {
        if (r.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(r));
        }

        if (v.Length != 3)
        {
            throw new ArgumentException("The slice must have 3 numbers.", nameof(v));
        }

        float rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (float* p_r = r)
        {
            fixed (float* p_v = v)
            {
                int rmStatus = Native.rm_orbit_jacobi_constant_f32(p_r, p_v, m, &rmOut, &rmDetail);
                if (rmStatus != 0)
                {
                    throw OrbitException.Create(rmStatus, rmDetail);
                }
            }
        }

        return rmOut;
    }

    /// <summary>Calls the orbit library function: lagrange points.</summary>
    public static Lagrange LagrangePoints(double m)
    {
        NLagrange rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_lagrange_points(m, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: lagrange points.</summary>
    public static LagrangeF32 LagrangePoints(float m)
    {
        NLagrangeF32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_lagrange_points_f32(m, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: state transition matrix.</summary>
    public static Matrix6 StateTransitionMatrix(State state, double dt, double mu)
    {
        NState n_state = ToNative(state);
        NMatrix6 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_state_transition_matrix(&n_state, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: state transition matrix.</summary>
    public static Matrix6F32 StateTransitionMatrix(StateF32 state, float dt, float mu)
    {
        NStateF32 n_state = ToNative(state);
        NMatrix6F32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_state_transition_matrix_f32(&n_state, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: propagate covariance.</summary>
    public static Matrix6 PropagateCovariance(State state, Matrix6 cov, double dt, double mu)
    {
        if (cov.Values is null || cov.Values.Length != 36)
        {
            throw new ArgumentException("The matrix must have 36 numbers.", nameof(cov));
        }

        NState n_state = ToNative(state);
        NMatrix6 n_cov = ToNative(cov);
        NMatrix6 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate_covariance(&n_state, &n_cov, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: propagate covariance.</summary>
    public static Matrix6F32 PropagateCovariance(StateF32 state, Matrix6F32 cov, float dt, float mu)
    {
        if (cov.Values is null || cov.Values.Length != 36)
        {
            throw new ArgumentException("The matrix must have 36 numbers.", nameof(cov));
        }

        NStateF32 n_state = ToNative(state);
        NMatrix6F32 n_cov = ToNative(cov);
        NMatrix6F32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate_covariance_f32(&n_state, &n_cov, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: propagate covariance with noise.</summary>
    public static Matrix6 PropagateCovarianceWithNoise(State state, Matrix6 cov, Matrix6 noise, double dt, double mu)
    {
        if (cov.Values is null || cov.Values.Length != 36)
        {
            throw new ArgumentException("The matrix must have 36 numbers.", nameof(cov));
        }

        if (noise.Values is null || noise.Values.Length != 36)
        {
            throw new ArgumentException("The matrix must have 36 numbers.", nameof(noise));
        }

        NState n_state = ToNative(state);
        NMatrix6 n_cov = ToNative(cov);
        NMatrix6 n_noise = ToNative(noise);
        NMatrix6 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate_covariance_with_noise(&n_state, &n_cov, &n_noise, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    /// <summary>Calls the orbit library function: propagate covariance with noise.</summary>
    public static Matrix6F32 PropagateCovarianceWithNoise(StateF32 state, Matrix6F32 cov, Matrix6F32 noise, float dt, float mu)
    {
        if (cov.Values is null || cov.Values.Length != 36)
        {
            throw new ArgumentException("The matrix must have 36 numbers.", nameof(cov));
        }

        if (noise.Values is null || noise.Values.Length != 36)
        {
            throw new ArgumentException("The matrix must have 36 numbers.", nameof(noise));
        }

        NStateF32 n_state = ToNative(state);
        NMatrix6F32 n_cov = ToNative(cov);
        NMatrix6F32 n_noise = ToNative(noise);
        NMatrix6F32 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_propagate_covariance_with_noise_f32(&n_state, &n_cov, &n_noise, dt, mu, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return FromNative(rmOut);
    }

    private static NState ToNative(State p)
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

    private static State FromNative(NState n) =>
        new(new(n.r[0], n.r[1], n.r[2]), new(n.v[0], n.v[1], n.v[2]));

    private static Vector FromNative(NVector n) => new(n.v[0], n.v[1], n.v[2]);

    private static NMatrix6 ToNative(Matrix6 p)
    {
        NMatrix6 n = default;
        for (int i = 0; i < 36; i++)
        {
            n.m[i] = p.Values[i];
        }

        return n;
    }

    private static Matrix6 FromNative(NMatrix6 n)
    {
        double[] values = new double[36];
        for (int i = 0; i < 36; i++)
        {
            values[i] = n.m[i];
        }

        return new Matrix6(values);
    }

    private static Lagrange FromNative(NLagrange n) => new(
        new(n.l1[0], n.l1[1], n.l1[2]),
        new(n.l2[0], n.l2[1], n.l2[2]),
        new(n.l3[0], n.l3[1], n.l3[2]),
        new(n.l4[0], n.l4[1], n.l4[2]),
        new(n.l5[0], n.l5[1], n.l5[2]));

    private static NStateF32 ToNative(StateF32 p)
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

    private static StateF32 FromNative(NStateF32 n) =>
        new(new(n.r[0], n.r[1], n.r[2]), new(n.v[0], n.v[1], n.v[2]));

    private static VectorF32 FromNative(NVectorF32 n) => new(n.v[0], n.v[1], n.v[2]);

    private static NMatrix6F32 ToNative(Matrix6F32 p)
    {
        NMatrix6F32 n = default;
        for (int i = 0; i < 36; i++)
        {
            n.m[i] = p.Values[i];
        }

        return n;
    }

    private static Matrix6F32 FromNative(NMatrix6F32 n)
    {
        float[] values = new float[36];
        for (int i = 0; i < 36; i++)
        {
            values[i] = n.m[i];
        }

        return new Matrix6F32(values);
    }

    private static LagrangeF32 FromNative(NLagrangeF32 n) => new(
        new(n.l1[0], n.l1[1], n.l1[2]),
        new(n.l2[0], n.l2[1], n.l2[2]),
        new(n.l3[0], n.l3[1], n.l3[2]),
        new(n.l4[0], n.l4[1], n.l4[2]),
        new(n.l5[0], n.l5[1], n.l5[2]));
}
