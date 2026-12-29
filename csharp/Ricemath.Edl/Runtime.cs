using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace Ricemath.Edl;

/// <summary>Helpers of the generated functions. No physics and no number of a paper is here.</summary>
internal static unsafe class Runtime
{
    private static readonly Dictionary<int, string> Kinds = new()
    {
        [1] = "NullPointer",
        [2] = "Internal",
        [3] = "BadArgument",
        [4] = "LengthMismatch",
        [10] = "OutOfRange",
        [11] = "NotFinite",
        [12] = "BadSetting",
        [20] = "BadStdDev",
        [21] = "BadCorrelation",
        [22] = "Unavailable",
        [30] = "UnknownKey",
        [31] = "UnknownSet",
        [32] = "BadNumber",
        [33] = "OutOfRange",
        [34] = "NegativeStdDev",
        [35] = "BadSyntax",
        [36] = "TooDeep",
        [37] = "DuplicateKey",
        [38] = "DuplicateSection",
        [39] = "NotSupported",
    };

#pragma warning disable CA2255
    [ModuleInitializer]
#pragma warning restore CA2255
    internal static void Init() => NativeLibrary.SetDllImportResolver(typeof(Runtime).Assembly, Resolve);

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        var file = OperatingSystem.IsWindows() ? "ricemath_edl_capi.dll"
            : OperatingSystem.IsMacOS() ? "libricemath_edl_capi.dylib" : "libricemath_edl_capi.so";
        var candidates = new List<string>();
        var env = Environment.GetEnvironmentVariable("RMEDL_CSHARP_LIB");
        if (!string.IsNullOrEmpty(env))
        {
            candidates.Add(env);
        }

        candidates.Add(Path.Combine(AppContext.BaseDirectory, file));
        for (var dir = new DirectoryInfo(AppContext.BaseDirectory); dir is not null; dir = dir.Parent)
        {
            candidates.Add(Path.Combine(dir.FullName, "target", "release", file));
            candidates.Add(Path.Combine(dir.FullName, "target", "debug", file));
        }

        foreach (var c in candidates)
        {
            if (File.Exists(c) && NativeLibrary.TryLoad(c, out var handle))
            {
                return handle;
            }
        }

        return 0;
    }

    internal static string Text(byte* p, nuint len) => p == null || len == 0 ? "" : Encoding.UTF8.GetString(p, (int)len);

    internal static byte[] Key(string key, out int length)
    {
        var raw = Encoding.UTF8.GetBytes(key);
        length = raw.Length;
        return raw.Length == 0 ? new byte[1] : raw;
    }

    internal static Settings Resolve(Settings? settings) => settings ?? Settings.Default;

    internal static void Check(int status, RmDetailT detail, string? key = null, int index = -1, byte[]? text = null, string? file = null)
    {
        if (status == 0)
        {
            return;
        }

        throw Make(status, detail, key, index, text, file);
    }

    internal static EdlException Make(int status, RmDetailT detail, string? key, int index = -1, byte[]? text = null, string? file = null)
    {
        var arg = Text(detail.Argument, detail.ArgumentLen);
        if (text is not null && detail.Line > 0 && detail.End > detail.Start && detail.End <= text.Length)
        {
            arg = Encoding.UTF8.GetString(text, (int)detail.Start, (int)(detail.End - detail.Start));
        }

        var kind = Kinds.TryGetValue(status, out var k) ? k : $"Status{status}";
        var row = status is 10 or 11 ? index : -1;
        return new EdlException(kind, arg.Length > 0 ? arg : key ?? "", Text(detail.Reason, detail.ReasonLen), (int)detail.Line, file, row);
    }

    internal static double[] Flat(double[,] matrix, int n)
    {
        if (matrix.GetLength(0) != n || matrix.GetLength(1) != n)
        {
            throw new EdlException("BadCorrelation", "correlation", $"the matrix must be {n} by {n}");
        }

        var flat = new double[n * n];
        for (var i = 0; i < n; i++)
        {
            for (var j = 0; j < n; j++)
            {
                flat[(i * n) + j] = matrix[i, j];
            }
        }

        return flat;
    }

    internal static Uncertain ToUncertain(RmUncertainT r)
    {
        Warning? warning = null;
        if (r.WarningKind != 0)
        {
            var kind = r.WarningKind switch { 1 => "NearLimit", 2 => "OutsideCalibration", _ => r.WarningKind.ToString() };
            warning = new Warning(kind, Text(r.WarningInput, r.WarningInputLen));
        }

        return new Uncertain(r.Value, r.StdDev, warning);
    }

    internal static int SameLength(params double[][] columns)
    {
        var n = columns[0].Length;
        if (columns.Any(c => c.Length != n))
        {
            throw new EdlException("LengthMismatch", "", "the columns must have the same length");
        }

        return n;
    }
}
