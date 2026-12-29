using System.Text;

namespace Ricemath.Edl;

/// <summary>The functions with list or struct arguments.</summary>
public static unsafe partial class Edl
{
    /// <summary>The coefficient of a gas mixture from the keys of calibration sets and the mass fractions.</summary>
    public static Measured MixtureCoefficient(string[] keys, double[] massFractions)
    {
        var raw = keys.Select(k => Runtime.Key(k, out _)).ToArray();
        var lens = keys.Select(k => (nuint)Encoding.UTF8.GetByteCount(k)).ToArray();
        var ptrs = new byte*[keys.Length];
        var handles = raw.Select(r => System.Runtime.InteropServices.GCHandle.Alloc(r, System.Runtime.InteropServices.GCHandleType.Pinned)).ToArray();
        try
        {
            for (var i = 0; i < ptrs.Length; i++)
            {
                ptrs[i] = (byte*)handles[i].AddrOfPinnedObject();
            }

            var det = default(RmDetailT);
            RmMeasuredT r;
            int st;
            fixed (byte** kp = ptrs.Length == 0 ? new byte*[1] : ptrs)
            fixed (nuint* lp = lens.Length == 0 ? new nuint[1] : lens)
            fixed (double* fp = massFractions.Length == 0 ? new double[1] : massFractions)
            {
                st = Native.HeatingMixtureCoefficient(kp, lp, fp, (nuint)Math.Min(keys.Length, massFractions.Length), &r, &det);
            }

            Runtime.Check(st, det);
            return new Measured(r.Value, r.StdDev);
        }
        finally
        {
            foreach (var h in handles)
            {
                h.Free();
            }
        }
    }

    /// <summary>Check a Mach number and a dynamic pressure against the limits of the caller.</summary>
    public static LimitCheck WithinDeploymentLimits(double mach, double dynamicPressurePa, DeploymentLimits limits)
    {
        var lim = new RmDeploymentLimitsT
        {
            MachMin = limits.MachMin,
            MachMax = limits.MachMax,
            DynamicPressureMinPa = limits.DynamicPressureMinPa,
            DynamicPressureMaxPa = limits.DynamicPressureMaxPa,
        };
        var det = default(RmDetailT);
        RmLimitCheckT r;
        Runtime.Check(Native.ParachuteWithinDeploymentLimits(mach, dynamicPressurePa, &lim, &r, &det), det);
        return new LimitCheck(r.MachMin != 0, r.MachMax != 0, r.DynamicPressureMin != 0, r.DynamicPressureMax != 0, r.All != 0);
    }

    /// <summary>The drift of a descent through layers of wind.</summary>
    public static WindDrift WindDrift(double[] layerHeightsM, double[] descentRatesMPerS, double[] windEastMPerS, double[] windNorthMPerS)
    {
        var n = Runtime.SameLength(layerHeightsM, descentRatesMPerS, windEastMPerS, windNorthMPerS);
        var det = default(RmDetailT);
        RmWindDriftT r;
        int st;
        fixed (double* h = n == 0 ? new double[1] : layerHeightsM)
        fixed (double* d = n == 0 ? new double[1] : descentRatesMPerS)
        fixed (double* e = n == 0 ? new double[1] : windEastMPerS)
        fixed (double* w = n == 0 ? new double[1] : windNorthMPerS)
        {
            st = Native.ParachuteWindDrift(h, d, e, w, (nuint)n, &r, &det);
        }

        Runtime.Check(st, det);
        return new WindDrift(r.EastM, r.NorthM, r.TimeS);
    }

    /// <summary>The ellipse of k standard deviations of a 2 by 2 covariance in m^2.</summary>
    public static LandingEllipse LandingEllipse(double[,] covarianceM2, double k)
    {
        if (covarianceM2.GetLength(0) != 2 || covarianceM2.GetLength(1) != 2)
        {
            throw new EdlException("BadArgument", "covariance_m2", "the matrix must be 2 by 2");
        }

        var c = new[] { covarianceM2[0, 0], covarianceM2[0, 1], covarianceM2[1, 0], covarianceM2[1, 1] };
        var det = default(RmDetailT);
        RmLandingEllipseT r;
        int st;
        fixed (double* cp = c)
        {
            st = Native.ParachuteLandingEllipse(cp, k, &r, &det);
        }

        Runtime.Check(st, det);
        return new LandingEllipse(r.MajorM, r.MinorM, r.AngleRad, r.ShareInside);
    }

    /// <summary>True when the plasma blocks a radio signal of the given frequency in Hz.</summary>
    public static bool IsBlackedOut(double electronDensityPerM3, double frequencyHz, Settings? settings = null)
    {
        var keep = Runtime.Resolve(settings);
        var det = default(RmDetailT);
        int flag;
        Runtime.Check(Native.PlasmaIsBlackedOutWith(keep.Ptr, electronDensityPerM3, frequencyHz, &flag, &det), det);
        GC.KeepAlive(keep);
        return flag != 0;
    }
}
