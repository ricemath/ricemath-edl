using System.Collections;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;

namespace Ricemath.Edl;

/// <summary>The settings of the library. The C library keeps the block and parses all text.</summary>
public sealed unsafe class Settings : IDisposable
{
    private static Settings? current;
    private readonly Dictionary<string, string> origin = new();
    private byte* block;

    /// <summary>The default settings.</summary>
    public Settings()
    {
        var size = Native.SettingsSize();
        block = (byte*)NativeMemory.AlignedAlloc(size, Native.SettingsAlign());
        var det = default(RmDetailT);
        Runtime.Check(Native.SettingsDefault(block, &det), det);
    }

    /// <summary>Free the block when the object is not used.</summary>
    ~Settings() => Free();

    /// <summary>The settings of the package: at first the file of RICEMATH_CONFIG, then the variables RICEMATH_EDL_*.</summary>
    public static Settings Default
    {
        get => current ??= Initial();
        set => current = value ?? throw new ArgumentNullException(nameof(value));
    }

    internal byte* Ptr => block != null ? block : throw new ObjectDisposedException(nameof(Settings));

    /// <summary>Read a file in the YAML form of spec/settings.md into new settings.</summary>
    public static Settings FromFile(string path) => new Settings().ApplyFile(path);

    /// <summary>Read the variables RICEMATH_EDL_* of the environment (or of the given dictionary) into new settings.</summary>
    public static Settings FromEnv(IDictionary<string, string>? environ = null) => new Settings().ApplyEnv(environ);

    /// <summary>Read a .env file into new settings. The environment does not change.</summary>
    public static Settings LoadEnvFile(string path)
    {
        var result = new Settings();
        result.ApplyEnvText(File.ReadAllBytes(path), path);
        return result;
    }

    /// <summary>A copy that does not share the block.</summary>
    public Settings Copy()
    {
        var other = new Settings();
        Buffer.MemoryCopy(Ptr, other.Ptr, (long)Native.SettingsSize(), (long)Native.SettingsSize());
        foreach (var (k, v) in origin)
        {
            other.origin[k] = v;
        }

        return other;
    }

    /// <summary>Apply YAML text. Returns the count of values that it set.</summary>
    public int ApplyYaml(string text, string? file = null) => Apply(text, file, "file " + (file ?? "text"), 0);

    /// <summary>Apply the lines NAME=value of a .env text.</summary>
    public int ApplyEnvText(string text, string? file = null) => ApplyEnvText(Encoding.UTF8.GetBytes(text), file);

    /// <summary>Apply a YAML file.</summary>
    public Settings ApplyFile(string path)
    {
        Apply(File.ReadAllText(path), path, "file " + path, 0);
        return this;
    }

    /// <summary>Apply the variables RICEMATH_EDL_* of the environment, or of the given dictionary.</summary>
    public Settings ApplyEnv(IDictionary<string, string>? environ = null)
    {
        var pairs = new SortedDictionary<string, string>(StringComparer.Ordinal);
        if (environ is null)
        {
            foreach (DictionaryEntry e in Environment.GetEnvironmentVariables())
            {
                pairs[(string)e.Key] = (string?)e.Value ?? "";
            }
        }
        else
        {
            foreach (var (k, v) in environ)
            {
                pairs[k] = v;
            }
        }

        foreach (var (name, value) in pairs)
        {
            var before = Snapshot();
            var nameBytes = Encoding.UTF8.GetBytes(name);
            var valueBytes = Encoding.UTF8.GetBytes(value);
            var nb = nameBytes.Length == 0 ? new byte[1] : nameBytes;
            var vb = valueBytes.Length == 0 ? new byte[1] : valueBytes;
            int applied;
            var det = default(RmDetailT);
            int st;
            fixed (byte* np = nb)
            fixed (byte* vp = vb)
            {
                st = Native.SettingsApplyEnvVar(Ptr, np, (nuint)nameBytes.Length, vp, (nuint)valueBytes.Length, &applied, &det);
            }

            Runtime.Check(st, det, name);
            if (applied != 0)
            {
                Note(before, "environment variable " + name);
            }
        }

        return this;
    }

    /// <summary>Read a number by key, with its standard deviation.</summary>
    public Measured Get(string key)
    {
        var kb = Runtime.Key(key, out var kl);
        var det = default(RmDetailT);
        RmMeasuredT r;
        int st;
        fixed (byte* kp = kb)
        {
            st = Native.SettingsGet(Ptr, kp, (nuint)kl, &r, &det);
        }

        Runtime.Check(st, det, key);
        return new Measured(r.Value, r.StdDev);
    }

    /// <summary>Set a number by key. For a key that ends in _sd the value is the standard deviation.</summary>
    public void Set(string key, double value, double stdDev = 0)
    {
        var kb = Runtime.Key(key, out var kl);
        var det = default(RmDetailT);
        int st;
        fixed (byte* kp = kb)
        {
            st = Native.SettingsSet(Ptr, kp, (nuint)kl, value, stdDev, &det);
        }

        Runtime.Check(st, det, key);
        origin[key] = "program";
    }

    /// <summary>Set a number to the exact fraction num/den.</summary>
    public void SetFraction(string key, long numerator, long denominator)
    {
        var kb = Runtime.Key(key, out var kl);
        var det = default(RmDetailT);
        int st;
        fixed (byte* kp = kb)
        {
            st = Native.SettingsSetFraction(Ptr, kp, (nuint)kl, numerator, denominator, &det);
        }

        Runtime.Check(st, det, key);
        origin[key] = "program";
    }

    /// <summary>Set a field that takes a named set, for example "constants" to "codata2022_iau2015".</summary>
    public void SetNamed(string key, string setKey)
    {
        var kb = Runtime.Key(key, out var kl);
        var sb = Runtime.Key(setKey, out var sl);
        var det = default(RmDetailT);
        int st;
        fixed (byte* kp = kb)
        fixed (byte* sp = sb)
        {
            st = Native.SettingsSetNamed(Ptr, kp, (nuint)kl, sp, (nuint)sl, &det);
        }

        Runtime.Check(st, det, key);
        origin[key] = "program";
    }

    /// <summary>The settings as YAML text.</summary>
    public string Yaml()
    {
        nuint needed;
        var det = default(RmDetailT);
        Runtime.Check(Native.SettingsYaml(Ptr, null, 0, &needed, &det), det);
        var buf = new byte[(int)needed + 1];
        fixed (byte* bp = buf)
        {
            Runtime.Check(Native.SettingsYaml(Ptr, bp, needed, &needed, &det), det);
        }

        return Encoding.UTF8.GetString(buf, 0, (int)needed);
    }

    /// <summary>A number that is the same for the same settings.</summary>
    public ulong Fingerprint()
    {
        ulong r;
        var det = default(RmDetailT);
        Runtime.Check(Native.SettingsFingerprint(Ptr, &r, &det), det);
        return r;
    }

    /// <summary>One row for each key: value, standard deviation, unit, citation and where the value came from.</summary>
    public IReadOnlyList<SettingRow> DescribeRows()
    {
        var rows = new List<SettingRow>();
        var yaml = Yaml();
        for (nuint i = 0; i < Native.SettingsInfoCount(); i++)
        {
            RmSettingInfoT info;
            var det = default(RmDetailT);
            if (Native.SettingsInfo(i, &info, &det) != 0)
            {
                continue;
            }

            var key = Runtime.Text(info.Key, info.KeyLen);
            var unit = Runtime.Text(info.Unit, info.UnitLen);
            var cite = Runtime.Text(info.Citation, info.CitationLen);
            var locator = Runtime.Text(info.Locator, info.LocatorLen);
            var citation = locator is "" or "-" ? cite : $"{cite}; locator: {locator}";
            var from = origin.TryGetValue(key, out var o) ? o : "default";
            try
            {
                var m = Get(key);
                rows.Add(new SettingRow(key, m.Value, m.StdDev, unit, citation, from, null));
            }
            catch (EdlException)
            {
                var name = Regex.Match(yaml, @"set: (\S+)").Groups[1].Value;
                rows.Add(new SettingRow(key, null, null, unit, citation, from, name));
            }
        }

        return rows;
    }

    /// <summary>The text of DescribeRows: two lines for each key.</summary>
    public string Describe()
    {
        var sb = new StringBuilder();
        foreach (var r in DescribeRows())
        {
            var value = r.Value is { } v ? v.ToString("R", System.Globalization.CultureInfo.InvariantCulture) : "set " + r.Set;
            var tail = r.StdDev is > 0 ? $" +- {r.StdDev.Value.ToString("R", System.Globalization.CultureInfo.InvariantCulture)}" : "";
            sb.Append($"{r.Key} = {value}{tail}  [{r.Unit}]  from {r.Origin}\n    citation: {r.Citation}\n");
        }

        return sb.ToString().TrimEnd('\n');
    }

    /// <inheritdoc />
    public override bool Equals(object? obj) => obj is Settings s && s.Yaml() == Yaml();

    /// <inheritdoc />
    public override int GetHashCode() => Fingerprint().GetHashCode();

    /// <summary>Free the block now.</summary>
    public void Dispose()
    {
        Free();
        GC.SuppressFinalize(this);
    }

    private static Settings Initial()
    {
        var result = new Settings();
        var path = Environment.GetEnvironmentVariable("RICEMATH_CONFIG");
        if (!string.IsNullOrEmpty(path))
        {
            result.ApplyFile(path);
        }

        return result.ApplyEnv();
    }

    private int ApplyEnvText(byte[] data, string? file)
    {
        var before = Snapshot();
        nuint applied;
        var det = default(RmDetailT);
        int st;
        fixed (byte* dp = data.Length == 0 ? new byte[1] : data)
        {
            st = Native.SettingsApplyEnvText(Ptr, dp, (nuint)data.Length, &applied, &det);
        }

        Runtime.Check(st, det, null, -1, data, file);
        Note(before, file ?? "env text");
        return (int)applied;
    }

    private int Apply(string text, string? file, string from, int unused)
    {
        _ = unused;
        var data = Encoding.UTF8.GetBytes(text);
        var before = Snapshot();
        nuint applied;
        var det = default(RmDetailT);
        int st;
        fixed (byte* dp = data.Length == 0 ? new byte[1] : data)
        {
            st = Native.SettingsApplyYaml(Ptr, dp, (nuint)data.Length, &applied, &det);
        }

        Runtime.Check(st, det, null, -1, data, file);
        Note(before, from);
        return (int)applied;
    }

    private Dictionary<string, string> Snapshot() => DescribeRows().ToDictionary(r => r.Key, r => $"{r.Value}/{r.StdDev}/{r.Set}");

    private void Note(Dictionary<string, string> before, string from)
    {
        foreach (var r in DescribeRows())
        {
            if (before.TryGetValue(r.Key, out var b) && b != $"{r.Value}/{r.StdDev}/{r.Set}")
            {
                origin[r.Key] = from;
            }
        }
    }

    private void Free()
    {
        if (block != null)
        {
            NativeMemory.AlignedFree(block);
            block = null;
        }
    }
}
