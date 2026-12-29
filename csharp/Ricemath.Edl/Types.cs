namespace Ricemath.Edl;

/// <summary>A measured number: a value and its standard deviation.</summary>
public readonly record struct Measured(double Value, double StdDev = 0)
{
    /// <summary>A plain number has a standard deviation of zero.</summary>
    public static implicit operator Measured(double value) => new(value);
}

/// <summary>A warning of an uncertain result: its kind and the name of the input.</summary>
public readonly record struct Warning(string Kind, string Input);

/// <summary>An uncertain result: value, standard deviation and an optional warning.</summary>
public readonly record struct Uncertain(double Value, double StdDev, Warning? Warning = null);

/// <summary>Limits of the caller for the deployment: a Mach range and a dynamic pressure range in Pa.</summary>
public readonly record struct DeploymentLimits(double MachMin, double MachMax, double DynamicPressureMinPa, double DynamicPressureMaxPa);

/// <summary>The answer of the deployment check: true for each limit that is passed.</summary>
public readonly record struct LimitCheck(bool MachMin, bool MachMax, bool DynamicPressureMin, bool DynamicPressureMax, bool All);

/// <summary>The drift over layers: east and north in m, the descent time in s.</summary>
public readonly record struct WindDrift(double EastM, double NorthM, double TimeS);

/// <summary>The landing ellipse: half axes in m, angle in rad and the share inside.</summary>
public readonly record struct LandingEllipse(double MajorM, double MinorM, double AngleRad, double ShareInside);

/// <summary>One line of the description of the settings.</summary>
public readonly record struct SettingRow(string Key, double? Value, double? StdDev, string Unit, string Citation, string Origin, string? Set);

/// <summary>An error of the library, with the kind, the argument and the reason.</summary>
public sealed class EdlException : Exception
{
    /// <summary>Make an error.</summary>
    public EdlException(string kind, string argument, string reason, int line = 0, string? file = null, int index = -1)
        : base(Text(kind, argument, reason, line, file))
    {
        Kind = kind;
        Argument = argument;
        Reason = reason;
        Line = line;
        File = file;
        Index = index;
    }

    /// <summary>The kind, for example OutOfRange or UnknownKey.</summary>
    public string Kind { get; }

    /// <summary>The name of the argument or the key.</summary>
    public string Argument { get; }

    /// <summary>The reason in words.</summary>
    public string Reason { get; }

    /// <summary>The line of a config text, or 0.</summary>
    public int Line { get; }

    /// <summary>The file of a config text, or null.</summary>
    public string? File { get; }

    /// <summary>The row of an array call that failed, or -1.</summary>
    public int Index { get; }

    private static string Text(string kind, string argument, string reason, int line, string? file)
    {
        var where = file is not null ? (line > 0 ? $"{file}:{line}: " : $"{file}: ") : (line > 0 ? $"line {line}: " : "");
        var arg = argument.Length > 0 ? $" (argument {argument})" : "";
        return $"{where}{kind}: {reason}{arg}";
    }
}
