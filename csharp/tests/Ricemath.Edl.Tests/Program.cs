using System.Globalization;
using System.Numerics;
using System.Reflection;
using System.Text.RegularExpressions;
using Ricemath.Edl;

namespace Ricemath.Edl.Tests;

/// <summary>The test program: replay, coverage of the header, errors, settings cases, four threads, the page example.</summary>
public static class Program
{
    private static readonly string Root = FindRoot();
    private static int failures;
    private static int checks;

    // fixture row name -> (function, calibration key, part of a complex result)
    private static readonly Dictionary<string, (string Fn, string? Key, string? Part)> Rows = new()
    {
        ["convective_mars"] = ("convective_heat_flux", "sutton_graves_mars", null),
        ["convective_air"] = ("convective_heat_flux", "tr_r376_air", null),
        ["convective_enthalpy_air"] = ("convective_heat_flux_enthalpy", "tr_r376_air", null),
        ["fay_riddell"] = ("fay_riddell_heat_flux", null, null),
        ["venus_low"] = ("radiative_heat_flux_venus", null, null),
        ["venus_high"] = ("radiative_heat_flux_venus", null, null),
        ["plasma_refractive_index_re"] = ("plasma_refractive_index", null, "re"),
        ["plasma_refractive_index_im"] = ("plasma_refractive_index", null, "im"),
    };

    public static int Main()
    {
        var sections = new (string, Action)[]
        {
            ("replay of the reference data", Replay),
            ("coverage of the header", Coverage),
            ("one invalid input for each function", Invalid),
            ("uncertain forms", Uncertain),
            ("array forms and the other functions", ArraysAndExtras),
            ("settings cases", SettingsCases),
            ("settings calls", SettingsCalls),
            ("four threads", Threads),
            ("page example", PageExample),
        };
        foreach (var (name, run) in sections)
        {
            var before = failures;
            try
            {
                run();
            }
            catch (Exception e)
            {
                Fail($"{name}: exception {e}");
            }

            Console.WriteLine($"{(failures == before ? "ok  " : "FAIL")} {name}");
        }

        Console.WriteLine($"{checks} checks, {failures} failures");
        return failures == 0 ? 0 : 1;
    }

    private static string FindRoot()
    {
        for (var d = new DirectoryInfo(AppContext.BaseDirectory); d is not null; d = d.Parent)
        {
            if (File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_edl.h")))
            {
                return d.FullName;
            }
        }

        throw new InvalidOperationException("the repository root is not found");
    }

    private static void Check(bool ok, string what)
    {
        checks++;
        if (!ok)
        {
            Fail(what);
        }
    }

    private static void Fail(string what)
    {
        failures++;
        Console.WriteLine("  fail: " + what);
    }

    private static string Pascal(string s) => string.Concat(s.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));

    private static double Num(string s) => double.Parse(s, CultureInfo.InvariantCulture);

    private static MethodInfo? PlainMethod(string snake) => typeof(Edl).GetMethods()
        .FirstOrDefault(m => m.Name == Pascal(snake) && m.GetParameters()[0].ParameterType == typeof(double) && m.GetParameters()[0].Name != "layerHeightsM");

    private static object? Invoke(MethodInfo m, double[] x, string? key)
    {
        var ps = m.GetParameters();
        var args = new object?[ps.Length];
        for (var i = 0; i < ps.Length; i++)
        {
            args[i] = i < x.Length ? x[i] : ps[i].ParameterType == typeof(string) || ps[i].ParameterType == typeof(string) ? key : null;
        }

        try
        {
            return m.Invoke(null, args);
        }
        catch (TargetInvocationException e) when (e.InnerException is not null)
        {
            throw e.InnerException;
        }
    }

    private static void Replay()
    {
        var count = 0;
        foreach (var file in Directory.GetFiles(Path.Combine(Root, "tests", "data"), "*.tsv").OrderBy(f => f, StringComparer.Ordinal))
        {
            foreach (var line in File.ReadAllLines(file))
            {
                var cols = line.Split('\t');
                if (line.StartsWith('#') || cols.Length < 3 || cols[0].StartsWith("setting_") || cols[0].StartsWith("check_") || cols[0] == "drift_cov")
                {
                    continue;
                }

                var (fn, key, part) = Rows.TryGetValue(cols[0], out var r) ? r : (cols[0], null, null);
                var m = PlainMethod(fn);
                if (m is null)
                {
                    continue;
                }

                var x = cols[1].Split(',').Select(Num).ToArray();
                var want = Num(cols[2]);
                var raw = Invoke(m, x, key);
                var got = raw is Complex c ? (part == "im" ? c.Imaginary : c.Real) : (double)raw!;
                Check(Math.Abs(got - want) <= Math.Abs(want) * 1e-12 + 1e-300, $"{cols[0]}({cols[1]}) = {got}, want {want}");
                var u = m.GetParameters().Length;
                count++;
            }
        }

        Check(count > 30, $"replayed {count} rows");
    }

    private static List<string> HeaderSymbols()
    {
        var text = File.ReadAllText(Path.Combine(Root, "capi", "include", "ricemath_edl.h"));
        return Regex.Matches(text, @"^(?:int32_t|size_t) (rm_edl_\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
    }

    private static void Coverage()
    {
        var symbols = HeaderSymbols();
        Check(symbols.Count > 0, "the header has no function");
        var native = typeof(Edl).Assembly.GetType("Ricemath.Edl.Native")!;
        var listed = ((string[])native.GetField("Symbols", BindingFlags.NonPublic | BindingFlags.Static)!.GetValue(null)!).ToHashSet();
        foreach (var s in symbols)
        {
            Check(listed.Contains(s), $"Native has no import for {s}");
        }

        var modules = symbols.Select(s => s.Split('_')[2]).Where(m => m != "settings").Distinct().ToList();
        Check(modules.Count > 0, "no module in the header");
        var methods = typeof(Edl).GetMethods().Where(m => m.IsStatic).ToList();
        var seen = 0;
        foreach (var s in symbols)
        {
            var parts = s.Split('_');
            if (parts[2] == "settings")
            {
                continue;
            }

            var rest = string.Join('_', parts.Skip(3));
            var kind = "plain";
            foreach (var suffix in new[] { "_u", "_propagate", "_batch", "_with" })
            {
                if (rest.EndsWith(suffix))
                {
                    kind = suffix;
                    rest = rest[..^suffix.Length];
                    break;
                }
            }

            var name = Pascal(rest) + (kind == "_batch" ? "Batch" : "");
            var found = methods.Where(m => m.Name == name).ToList();
            Check(found.Count > 0, $"Edl has no method {name} for {s}");
            if (kind == "_u")
            {
                Check(found.Any(m => m.GetParameters().Length > 0 && m.GetParameters()[0].ParameterType == typeof(Measured)), $"{name}: no form with Measured");
            }

            if (kind == "_propagate")
            {
                Check(found.Any(m => m.GetParameters().Any(p => p.ParameterType == typeof(double[,]))), $"{name}: no correlation argument");
            }

            seen++;
        }

        Check(seen > 0, "no function of a module was read");
        foreach (var n in (string[])typeof(Edl).GetField("GeneratedNames")!.GetValue(null)!)
        {
            Check(methods.Any(m => m.Name == n), $"generated name {n} has no method");
        }
    }

    private static void Invalid()
    {
        var n = 0;
        foreach (var m in typeof(Edl).GetMethods().Where(m => m.IsStatic && m.GetParameters().Length > 0 && m.GetParameters()[0].ParameterType == typeof(double)))
        {
            var count = m.GetParameters().TakeWhile(p => p.ParameterType == typeof(double)).Count();
            if (count == 0 || m.Name.EndsWith("Batch"))
            {
                continue;
            }

            var x = Enumerable.Repeat(1.0, count).ToArray();
            x[0] = double.NaN;
            Check(Throws(() => Invoke(m, x, "tr_r376_air")), $"{m.Name}: NaN gives no error");
            n++;
        }

        foreach (var m in typeof(Edl).GetMethods().Where(m => m.IsStatic && m.GetParameters().Length > 0 && m.GetParameters()[0].ParameterType == typeof(Measured)))
        {
            var ps = m.GetParameters();
            var args = new object?[ps.Length];
            for (var i = 0; i < ps.Length; i++)
            {
                args[i] = ps[i].ParameterType == typeof(Measured) ? new Measured(i == 0 ? double.NaN : 1.0, 0) : ps[i].ParameterType == typeof(string) ? "tr_r376_air" : null;
            }

            Check(Throws(() =>
            {
                try
                {
                    m.Invoke(null, args);
                }
                catch (TargetInvocationException e) when (e.InnerException is not null)
                {
                    throw e.InnerException;
                }
            }), $"{m.Name}: NaN with std dev gives no error");
        }

        Check(n > 20, $"{n} functions tested");
        var ex = Assert<EdlException>(() => Edl.DescentRate(-1, 9.80665, 1.225, 40));
        Check(ex.Kind == "OutOfRange" && ex.Argument.Length > 0 && ex.Reason.Length > 0, "error has kind, argument and reason");
        Check(Throws(() => Edl.ConvectiveHeatFlux(1e-4, 5e3, 1.0, "no_such_set")), "unknown calibration key");
        Check(Throws(() => Edl.MixtureCoefficient(new[] { "no_such_set" }, new[] { 1.0 })), "mixture with unknown key");
        Check(Throws(() => Edl.WithinDeploymentLimits(double.NaN, 1, new DeploymentLimits(0, 1, 0, 1))), "limits with NaN");
        Check(Throws(() => Edl.WindDrift(new[] { double.NaN }, new[] { 1.0 }, new[] { 1.0 }, new[] { 1.0 })), "drift with NaN");
        Check(Throws(() => Edl.LandingEllipse(new double[2, 2], double.NaN)), "ellipse with NaN");
    }

    private static bool Throws(Action a)
    {
        try
        {
            a();
            return false;
        }
        catch (EdlException)
        {
            return true;
        }
    }

    private static T Assert<T>(Action a)
        where T : Exception
    {
        try
        {
            a();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void Uncertain()
    {
        var plain = Edl.CanopyDiameter(40.0, 0.8);
        var u0 = Edl.CanopyDiameter(new Measured(40.0, 0), new Measured(0.8, 0));
        Check(BitConverter.DoubleToInt64Bits(plain) == BitConverter.DoubleToInt64Bits(u0.Value), "exact input gives the plain value");
        var args = (new Measured(40.0, 1.0), new Measured(0.8, 0.02));
        var a = Edl.CanopyDiameter(args.Item1, args.Item2, correlation: new double[,] { { 1, 0 }, { 0, 1 } });
        var b = Edl.CanopyDiameter(args.Item1, args.Item2, correlation: new double[,] { { 1, 0.9 }, { 0.9, 1 } });
        var c = Edl.CanopyDiameter(args.Item1, args.Item2);
        Check(c.StdDev > 0 && c.Warning is null, "std dev and no warning");
        Check(a.StdDev == c.StdDev && a.StdDev != b.StdDev, "correlation changes the std dev");
        Check(Throws(() => Edl.CanopyDiameter(args.Item1, args.Item2, correlation: new double[,] { { 1, 2 }, { 2, 1 } })), "bad correlation");
        Check(Throws(() => Edl.CanopyDiameter(args.Item1, args.Item2, correlation: new double[,] { { 1 } })), "wrong size of correlation");
        Check(Throws(() => Edl.CanopyDiameter(new Measured(40.0, -1.0), 0.8)), "negative std dev");
        var z = Edl.PlasmaRefractiveIndex(1e17, 1e10, 1e9);
        var (re, im) = Edl.PlasmaRefractiveIndex(new Measured(1e17, 1e15), 1e10, 1e9);
        Check(re.Value == z.Real && im.Value == z.Imaginary, "refractive index forms");
        var s = new Settings();
        s.Set("vacuum_permittivity", 9e-12);
        Check(Edl.DebyeLength(6000.0, 1e18, settings: s) != Edl.DebyeLength(6000.0, 1e18), "settings argument");
        Check(Edl.DebyeLength(6000.0, 1e18) == Edl.DebyeLength(6000.0, 1e18, settings: Settings.Default), "default settings");
        Check(Edl.ConvectiveHeatFlux(1e-4, 5e3, 1.0, "sutton_graves_mars") != Edl.ConvectiveHeatFlux(1e-4, 5e3, 1.0, "tr_r376_air"), "calibration key");
    }

    private static void ArraysAndExtras()
    {
        var rate = Edl.DescentRateBatch(new[] { 100.0, 80.0 }, new[] { 9.80665, 3.71 }, new[] { 1.225, 0.02 }, new[] { 40.0, 120.0 });
        Check(rate[0] == Edl.DescentRate(100, 9.80665, 1.225, 40) && rate[1] == Edl.DescentRate(80, 3.71, 0.02, 120), "batch equals single calls");
        var ex = Assert<EdlException>(() => Edl.DescentRateBatch(new[] { 100.0, -1.0 }, new[] { 9.8, 9.8 }, new[] { 1.0, 1.0 }, new[] { 1.0, 1.0 }));
        Check(ex.Index == 1, "bad row index");
        Check(Throws(() => Edl.DescentRateBatch(new[] { 1.0 }, new[] { 1.0, 2.0 }, new[] { 1.0 }, new[] { 1.0 })), "length mismatch");
        var check = Edl.WithinDeploymentLimits(1.5, 500, new DeploymentLimits(1, 2, 100, 1000));
        Check(check.All && check.MachMin, "inside the limits");
        Check(!Edl.WithinDeploymentLimits(3.0, 500, new DeploymentLimits(1, 2, 100, 1000)).All, "outside the limits");
        var drift = Edl.WindDrift(new[] { 1000.0, 1000.0 }, new[] { 5.0, 5.0 }, new[] { 10.0, 10.0 }, new[] { 0.0, 0.0 });
        Check(drift.TimeS == 400.0 && drift.EastM == 4000.0, "wind drift");
        var ell = Edl.LandingEllipse(new[,] { { 4.0, 0.0 }, { 0.0, 1.0 } }, 1.0);
        Check(Math.Abs(ell.MajorM - 2.0) < 1e-12 && Math.Abs(ell.MinorM - 1.0) < 1e-12, "landing ellipse axes");
        Check(Edl.IsBlackedOut(1e20, 1e9) && !Edl.IsBlackedOut(1e10, 1e9), "blackout");
        var mix = Edl.MixtureCoefficient(new[] { "tr_r376_co2", "tr_r376_n2" }, new[] { 0.3, 0.7 });
        Check(mix.Value > 0, "mixture coefficient");
    }

    private static void SettingsCases()
    {
        var count = 0;
        foreach (var line in File.ReadAllLines(Path.Combine(Root, "spec", "config_cases.tsv")))
        {
            if (line.Length == 0 || line.StartsWith('#'))
            {
                continue;
            }

            var cols = line.Split('\t');
            var text = cols[2].Replace("\\n", "\n").Replace("\\r", "\r").Replace("\\t", "\t");
            var s = new Settings();
            var before = s.Yaml();
            var words = cols[3].Split(' ');
            if (words[0] == "ok")
            {
                var applied = cols[1] == "yaml" ? s.ApplyYaml(text) : s.ApplyEnvText(text);
                Check(applied == int.Parse(words[1]), $"{cols[0]}: applied {applied}");
            }
            else
            {
                var e = Assert<EdlException>(() => _ = cols[1] == "yaml" ? s.ApplyYaml(text) : s.ApplyEnvText(text));
                Check(e.Kind == words[1] && e.Line == int.Parse(words[2]), $"{cols[0]}: {e.Kind} line {e.Line}");
                Check(s.Yaml() == before, $"{cols[0]}: settings changed after an error");
            }

            foreach (var check in (cols.Length > 4 ? cols[4] : "").Split(';', StringSplitOptions.RemoveEmptyEntries))
            {
                var kv = check.Split('=');
                var vs = kv[1].Split(' ');
                var got = s.Get(kv[0]);
                Check(got.Value == Num(vs[0]) && got.StdDev == Num(vs[1]), $"{cols[0]}: {kv[0]} = {got}");
            }

            count++;
        }

        Check(count > 40, $"{count} cases");
    }

    private static void SettingsCalls()
    {
        var s = new Settings();
        var c = s.Copy();
        Check(s.Fingerprint() == c.Fingerprint() && s.Yaml() == c.Yaml() && s.Equals(c), "copy equals");
        c.Set("standard_gravity", 9.81, 0.01);
        Check(c.Fingerprint() != s.Fingerprint() && s.Get("standard_gravity").Value != 9.81, "copy is independent");
        Check(c.Get("standard_gravity") == new Measured(9.81, 0.01), "get after set");
        s.SetNamed("constants", "codata2022_iau2015");
        Check(s.Yaml().Contains("codata2022_iau2015"), "named set");
        var e = Assert<EdlException>(() => s.Get("no_such_key"));
        Check(e.Kind == "UnknownKey", "unknown key");
        var env = Settings.FromEnv(new Dictionary<string, string> { ["RICEMATH_EDL_STANDARD_GRAVITY"] = "9.8", ["PATH"] = "x" });
        Check(env.Get("standard_gravity").Value == 9.8, "settings from variables");
        var unchanged = new Settings();
        var unchangedYaml = unchanged.Yaml();
        unchanged.ApplyEnv(new Dictionary<string, string> { ["COLORTERM"] = "", [""] = "" });
        Check(unchanged.Yaml() == unchangedYaml, "empty unrelated environment values are ignored");
        var emptyValue = Assert<EdlException>(() => new Settings().ApplyEnv(new Dictionary<string, string> { ["RICEMATH_EDL_STANDARD_GRAVITY"] = "" }));
        Check(emptyValue.Kind == "BadNumber", "empty library environment value reaches the config parser");
        var path = Path.Combine(Path.GetTempPath(), $"rm-edl-{Environment.ProcessId}.yml");
        File.WriteAllText(path, c.Yaml());
        var fromFile = Settings.FromFile(path);
        File.Delete(path);
        Check(fromFile.Get("standard_gravity") == new Measured(9.81, 0.01), "settings from a file");
        var d = c.Describe();
        Check(d.Contains("standard_gravity") && d.Contains("program") && d.Contains("citation:"), "describe");
        var old = Settings.Default;
        Settings.Default = c;
        Check(Edl.DescentRate(1, 1, 1, 1) > 0 && Settings.Default == c, "set the default");
        Settings.Default = old;
    }

    private static void Threads()
    {
        var want = Edl.DebyeLength(6000.0, 1e18);
        var bad = 0;
        var threads = Enumerable.Range(0, 4).Select(_ => new Thread(() =>
        {
            for (var i = 0; i < 2000; i++)
            {
                if (Edl.DebyeLength(6000.0, 1e18) != want || Edl.CanopyDiameter(new Measured(40, 1), 0.8).Value <= 0)
                {
                    Interlocked.Increment(ref bad);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check(bad == 0, $"{bad} wrong results in four threads");
    }

    private static void PageExample()
    {
        var page = File.ReadAllText(Path.Combine(Root, "csharp", "README.md"));
        Check(page.TrimEnd().EndsWith("<!-- user-page -->"), "page mark");
        foreach (var f in new[] { "Program.cs", "example.expected" })
        {
            Check(page.Contains(File.ReadAllText(Path.Combine(Root, "csharp", "example", f))), $"the page does not show {f}");
        }
    }
}
