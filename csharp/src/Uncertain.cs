using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.Orbit;

/// <summary>A measured number: a nominal value and a standard deviation in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation; 0 is an exact input. For a temperature it is a difference.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input: the standard deviation is 0.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Checks the standard deviation.</summary>
    /// <param name="name">The name of the input, for the message.</param>
    /// <exception cref="OrbitException">The standard deviation is negative, infinite or NaN.</exception>
    public void Check(string name = "std_dev")
    {
        if (double.IsNaN(StdDev) || double.IsInfinity(StdDev) || StdDev < 0.0)
        {
            throw OrbitException.Make(ErrorKind.InvalidInput, "std_dev", "the standard deviation of " + name + " must be finite and not negative");
        }
    }
}

/// <summary>One output of an uncertain call: value, standard deviation, gradient and warnings.</summary>
public sealed class UncertainResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string? reason;

    internal UncertainResult(string output, double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        Output = output;
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        Warnings = warnings;
        this.reason = reason;
    }

    /// <summary>The name of the output.</summary>
    public string Output { get; }

    /// <summary>The warnings, empty when there is none. A near_limit warning names the input.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Tells whether the output has a value.</summary>
    public bool IsAvailable => reason == null;

    /// <summary>The nominal value; it has the bits of the plain result.</summary>
    /// <exception cref="OrbitException">The output is unavailable.</exception>
    public double Value
    {
        get
        {
            Need();
            return value;
        }
    }

    /// <summary>The standard deviation of the output.</summary>
    /// <exception cref="OrbitException">The output is unavailable.</exception>
    public double StdDev
    {
        get
        {
            Need();
            return stdDev;
        }
    }

    /// <summary>The partial derivatives, one for each input in the order of the plain call; a copy.</summary>
    /// <exception cref="OrbitException">The output is unavailable.</exception>
    public double[] Gradient
    {
        get
        {
            Need();
            return (double[])gradient.Clone();
        }
    }

    /// <inheritdoc />
    public override string ToString()
    {
        if (reason != null)
        {
            return Output + ": unavailable (" + reason + ")";
        }

        string text = string.Create(CultureInfo.InvariantCulture, $"{Output}: {value:R} +- {stdDev:R}");
        return Warnings.Count == 0 ? text : text + " [" + string.Join(", ", Warnings) + "]";
    }

    private void Need()
    {
        if (reason != null)
        {
            throw OrbitException.Make(ErrorKind.UnavailableOutput, Output, reason);
        }
    }
}

internal static unsafe class Uncertain
{
    private const string Unavailable = "the step across a nearby seam is too large for this output";
    private const int NoteNearLimit = 1;
    private const int NoteUnavailable = 2;

    internal static UncertainResult[] Run(string symbol, string[] inputs, string[] outputs, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> corr, long revs)
    {
        int n = inputs.Length;
        int m = outputs.Length;
        if (values.Length != n)
        {
            throw OrbitException.Make(ErrorKind.InvalidInput, "values", "the span must have " + n + " numbers");
        }

        if (stdDevs.Length != n)
        {
            throw OrbitException.Make(ErrorKind.InvalidInput, "std_devs", "the span must have " + n + " numbers");
        }

        if (corr.Length != 0 && corr.Length != n * n)
        {
            throw OrbitException.Make(ErrorKind.InvalidInput, "correlation", "the matrix must have " + (n * n) + " numbers");
        }

        for (int i = 0; i < n; i++)
        {
            new Measured(values[i], stdDevs[i]).Check(inputs[i]);
        }

        // The first call loads the library through the resolver of the assembly.
        _ = Native.rm_orbit_version();
        nint handle = NativeLibrary.Load("ricemath_orbit_capi", typeof(Native).Assembly, null);
        nint address = NativeLibrary.GetExport(handle, symbol);
        double[] ov = new double[m];
        double[] os = new double[m];
        int[] on = new int[m];
        double[] og = new double[m * n];
        ErrorDetail detail = default;
        int status;
        fixed (double* v = values)
        fixed (double* s = stdDevs)
        fixed (double* c = corr)
        fixed (double* pv = ov)
        fixed (double* ps = os)
        fixed (int* pn = on)
        fixed (double* pg = og)
        {
            double* cc = corr.Length == 0 ? null : c;
            status = revs < 0
                ? ((delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int>)address)(v, s, cc, pv, ps, pn, pg, &detail)
                : ((delegate* unmanaged[Cdecl]<double*, double*, double*, uint, double*, double*, int*, double*, ErrorDetail*, int>)address)(v, s, cc, (uint)revs, pv, ps, pn, pg, &detail);
        }

        if (status != 0)
        {
            throw OrbitException.Create(status, detail);
        }

        UncertainResult[] result = new UncertainResult[m];
        for (int k = 0; k < m; k++)
        {
            int note = on[k];
            int kind = note < 0 ? -1 : note % 256;
            int at = note < 0 ? -1 : (note / 256) - 1;
            if (kind == NoteUnavailable)
            {
                result[k] = new UncertainResult(outputs[k], double.NaN, double.NaN, Array.Empty<double>(), Array.Empty<string>(), Unavailable);
                continue;
            }

            string[] warnings = kind == NoteNearLimit
                ? new[] { "near_limit: " + (at >= 0 && at < n ? inputs[at] : string.Empty) }
                : Array.Empty<string>();
            result[k] = new UncertainResult(outputs[k], ov[k], os[k], og[(k * n)..((k + 1) * n)], warnings, null);
        }

        return result;
    }
}
