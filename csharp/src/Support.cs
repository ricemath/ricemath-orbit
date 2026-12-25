using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Orbit;

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    /// <summary>The input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>No finite value exists.</summary>
    NoValue = 2,

    /// <summary>An iteration did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A required pointer was null.</summary>
    NullPointer = 4,

    /// <summary>A core call panicked.</summary>
    Panic = 5,

    /// <summary>An unknown error.</summary>
    UnknownError = 6,

    /// <summary>An output of an uncertain call has no value; the reason says why.</summary>
    UnavailableOutput = 7,
}

/// <summary>The direction of a transfer.</summary>
public enum Direction
{
    /// <summary>In the direction of the motion of the central body spin.</summary>
    Prograde = 0,

    /// <summary>Against it.</summary>
    Retrograde = 1,
}

/// <summary>The gravity constants of the SGP4 model.</summary>
public enum Gravity
{
    /// <summary>WGS-72, the default of the published test cases.</summary>
    Wgs72 = 0,

    /// <summary>WGS-84.</summary>
    Wgs84 = 1,
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NSgp4
{
    public fixed ulong words[64];
}

/// <summary>An error that the C library reported.</summary>
public sealed class OrbitException : Exception
{
    private OrbitException(string message, ErrorKind kind, int? argument, string field, string reason)
        : base(message)
    {
        Kind = kind;
        Argument = argument;
        Field = field;
        Reason = reason;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument at fault, or null.</summary>
    public int? Argument { get; }

    /// <summary>The name of the field at fault, or an empty string.</summary>
    public string Field { get; }

    /// <summary>A short reason, or an empty string.</summary>
    public string Reason { get; }

    /// <summary>The expected count, when the library gave one.</summary>
    public ulong? Expected { get; private init; }

    /// <summary>The found count, when the library gave one.</summary>
    public ulong? Found { get; private init; }

    /// <summary>The index at fault, when the library gave one.</summary>
    public ulong? Index { get; private init; }

    /// <summary>The expected value, when the library gave one.</summary>
    public double? ExpectedValue { get; private init; }

    /// <summary>The found value, when the library gave one.</summary>
    public double? FoundValue { get; private init; }

    internal static OrbitException Make(ErrorKind kind, string field, string reason) =>
        new(kind.ToString() + " (" + field + "): " + reason, kind, null, field, reason);

    internal static unsafe OrbitException Create(int status, in ErrorDetail detail)
    {
        ErrorKind kind = (ErrorKind)Native.rm_orbit_error_kind(status);
        string name = Marshal.PtrToStringUTF8((nint)Native.rm_orbit_error_kind_name(status)) ?? "unknown_error";
        int? argument = status >= 256 ? (status >> 8) - 1 : null;
        string field;
        string reason;
        fixed (ErrorDetail* d = &detail)
        {
            field = Conv.ReadAscii(d->Field, 32);
            reason = Conv.ReadAscii(d->Reason, 128);
        }

        string message = name + (field.Length > 0 ? " (" + field + ")" : string.Empty)
            + (reason.Length > 0 ? ": " + reason : string.Empty);
        return new OrbitException(message, kind, argument, field, reason)
        {
            Expected = (detail.Set & 1) != 0 ? detail.Expected : null,
            Found = (detail.Set & 2) != 0 ? detail.Found : null,
            Index = (detail.Set & 4) != 0 ? detail.Index : null,
            ExpectedValue = (detail.Set & 8) != 0 ? detail.ExpectedValue : null,
            FoundValue = (detail.Set & 16) != 0 ? detail.FoundValue : null,
        };
    }
}

/// <summary>An SGP4 model made from a TLE.</summary>
public sealed class Sgp4Model
{
    internal Sgp4Model(ulong[] words)
    {
        Words = words;
    }

    internal ulong[] Words { get; }
}

/// <summary>Finds the C library.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_ORBIT_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_orbit_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_orbit_capi.dylib"
        : "libricemath_orbit_capi.so";

    internal static void Init()
    {
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
    }

    private static nint cached;

    internal static nint Handle()
    {
        if (cached == 0)
        {
            cached = Resolve("ricemath_orbit_capi", typeof(Loader).Assembly, null);
        }

        return cached;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != "ricemath_orbit_capi")
        {
            return 0;
        }

        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out nint handle))
        {
            return handle;
        }

        string rid = RuntimeInformation.RuntimeIdentifier;
        string[] folders =
        {
            Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native"),
            AppContext.BaseDirectory,
        };
        foreach (string folder in folders)
        {
            if (NativeLibrary.TryLoad(Path.Combine(folder, FileName), out handle))
            {
                return handle;
            }
        }

        if (NativeLibrary.TryLoad(name, assembly, path, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            "The C library was not found. Set the environment variable " + Variable
            + " to the full path of the file " + FileName + ", or put that file next to the program.");
    }
}

public static unsafe partial class Orbit
{
    /// <summary>The version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version() =>
        Marshal.PtrToStringUTF8((nint)Native.rm_orbit_version()) ?? string.Empty;

    /// <summary>The checksum digit of one line of a TLE.</summary>
    /// <param name="line">The line of text.</param>
    /// <returns>The digit, 0 to 9.</returns>
    public static byte TleChecksum(string line)
    {
        byte[] bytes = Encoding.Latin1.GetBytes(line);
        byte rmOut = 0;
        ErrorDetail rmDetail = default;
        fixed (byte* p = bytes)
        {
            int rmStatus = Native.rm_orbit_tle_checksum(p, (ulong)bytes.Length, &rmOut, &rmDetail);
            if (rmStatus != 0)
            {
                throw OrbitException.Create(rmStatus, rmDetail);
            }
        }

        return rmOut;
    }

    /// <summary>Reads the two lines of a TLE.</summary>
    /// <param name="line1">The first line.</param>
    /// <param name="line2">The second line.</param>
    /// <returns>The elements of the TLE; angles in degrees.</returns>
    public static Tle ParseTle(string line1, string line2)
    {
        byte[] b1 = Encoding.Latin1.GetBytes(line1);
        byte[] b2 = Encoding.Latin1.GetBytes(line2);
        NTle rmOut = default;
        ErrorDetail rmDetail = default;
        fixed (byte* p1 = b1)
        fixed (byte* p2 = b2)
        {
            int rmStatus = Native.rm_orbit_parse_tle(p1, (ulong)b1.Length, p2, (ulong)b2.Length, &rmOut, &rmDetail);
            if (rmStatus != 0)
            {
                throw OrbitException.Create(rmStatus, rmDetail);
            }
        }

        return Conv.From(rmOut);
    }

    /// <summary>Makes an SGP4 model from a TLE.</summary>
    /// <param name="tle">The elements.</param>
    /// <param name="gravity">The gravity constants.</param>
    /// <returns>The model.</returns>
    public static Sgp4Model Sgp4Init(Tle tle, Gravity gravity)
    {
        NTle input = Conv.To(tle);
        NSgp4 rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_sgp4_init(&input, (int)gravity, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        ulong[] words = new ulong[64];
        for (int i = 0; i < 64; i++)
        {
            words[i] = rmOut.words[i];
        }

        return new Sgp4Model(words);
    }

    /// <summary>Moves an SGP4 model in time.</summary>
    /// <param name="model">The model.</param>
    /// <param name="minutes">The time since the epoch, in minutes.</param>
    /// <returns>The position in km and the velocity in km/s.</returns>
    public static State Sgp4Propagate(Sgp4Model model, double minutes)
    {
        ArgumentNullException.ThrowIfNull(model);
        NSgp4 input = default;
        for (int i = 0; i < 64; i++)
        {
            input.words[i] = model.Words[i];
        }

        NState rmOut = default;
        ErrorDetail rmDetail = default;
        int rmStatus = Native.rm_orbit_sgp4_propagate(&input, minutes, &rmOut, &rmDetail);
        if (rmStatus != 0)
        {
            throw OrbitException.Create(rmStatus, rmDetail);
        }

        return Conv.From(rmOut);
    }
}

internal static unsafe partial class Native
{
    static Native()
    {
        Loader.Init();
    }
}
