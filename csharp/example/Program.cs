using Ricemath.Edl;

var rate = Edl.DescentRate(100, 9.80665, 1.225, 40);
Console.WriteLine($"descent rate {rate:F4} m/s");
var u = Edl.DescentRate(new Measured(100, 1), 9.80665, 1.225, 40);
Console.WriteLine($"with uncertainty {u.Value:F4} +- {u.StdDev:F4} m/s");
using var settings = new Settings();
settings.Set("standard_gravity", 9.81, 0.01);
var g = settings.Get("standard_gravity");
Console.WriteLine($"standard_gravity {g.Value} +- {g.StdDev}");
try
{
    Edl.DescentRate(-1, 9.80665, 1.225, 40);
}
catch (EdlException e)
{
    Console.WriteLine($"error {e.Kind}: {e.Argument}");
}
