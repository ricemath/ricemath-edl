package edl

import "math"

const twoPi = 2 * math.Pi

// plasmaConsts holds the constants that the plasma functions read.
type plasmaConsts struct {
	eps0, me, qe, k, h, c0 float64
	// sd are the standard deviations of the six numbers, in the same order.
	sd [nSet]float64
}

func plasmaSettings(s *Settings) (plasmaConsts, error) {
	if s == nil {
		d := DefaultSettings()
		s = &d
	}
	c := s.Constants
	all := []struct {
		name string
		m    Measured
	}{
		{"vacuum_permittivity", s.VacuumPermittivity},
		{"constants.electron_mass", c.must("electron_mass")},
		{"constants.elementary_charge", c.must("elementary_charge")},
		{"constants.boltzmann_constant", c.must("boltzmann_constant")},
		{"constants.planck_constant", c.must("planck_constant")},
		{"constants.speed_of_light", c.must("speed_of_light")},
	}
	var v [nSet]float64
	var sd [nSet]float64
	for i, a := range all {
		if !positive.contains(a.m.Value) || !isFinite(a.m.StdDev) || a.m.StdDev < 0 {
			return plasmaConsts{}, &Error{Kind: KindBadSetting, Argument: a.name}
		}
		v[i] = a.m.Value
		sd[i] = a.m.StdDev
	}
	return plasmaConsts{eps0: v[0], me: v[1], qe: v[2], k: v[3], h: v[4], c0: v[5], sd: sd}, nil
}

func saha(c plasmaConsts, temp, p, chiEv, g float64) (float64, error) {
	for _, a := range []struct {
		v    float64
		name string
	}{{temp, "temperature"}, {p, "pressure"}, {chiEv, "ionization_energy_ev"}, {g, "partition_ratio"}} {
		if err := check(a.v, positive, a.name); err != nil {
			return 0, err
		}
	}
	kt := c.k * temp
	chi := chiEv * c.qe
	t := math.Log(2*g) + 1.5*math.Log(twoPi*c.me*kt/(c.h*c.h)) - chi/kt + math.Log(kt/p)
	t, err := finite(t, "temperature")
	if err != nil {
		return 0, err
	}
	if t < 0 {
		e := math.Exp(t)
		return math.Exp(0.5*t) / math.Sqrt(1+e), nil
	}
	return 1 / math.Sqrt(1+math.Exp(-t)), nil
}

// IonizationFraction gives the fraction of ionized atoms (Saha equation, one ionization) with the
// default settings. Inputs: temperature in K, pressure in Pa, ionization energy in eV, partition ratio.
func IonizationFraction(temperature, pressure, ionizationEnergyEv, partitionRatio float64) (float64, error) {
	return IonizationFractionWith(nil, temperature, pressure, ionizationEnergyEv, partitionRatio)
}

// IonizationFractionWith is IonizationFraction with the settings of the caller (nil gives the defaults).
func IonizationFractionWith(s *Settings, temperature, pressure, ionizationEnergyEv, partitionRatio float64) (float64, error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, err
	}
	return saha(c, temperature, pressure, ionizationEnergyEv, partitionRatio)
}

// ElectronDensity gives the electron density in 1/m^3 with the default settings.
func ElectronDensity(temperature, pressure, ionizationEnergyEv, partitionRatio float64) (float64, error) {
	return ElectronDensityWith(nil, temperature, pressure, ionizationEnergyEv, partitionRatio)
}

// ElectronDensityWith is ElectronDensity with the settings of the caller (nil gives the defaults).
func ElectronDensityWith(s *Settings, temperature, pressure, ionizationEnergyEv, partitionRatio float64) (float64, error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, err
	}
	// The same core as ElectronDensityPropagate, so that both forms give the same bits.
	n, _, _, err := densCore(c, []float64{temperature, pressure, ionizationEnergyEv, partitionRatio})
	return n, err
}

// PlasmaFrequency gives the plasma frequency in Hz for an electron density in 1/m^3.
func PlasmaFrequency(electronDensity float64) (float64, error) {
	return PlasmaFrequencyWith(nil, electronDensity)
}

// PlasmaFrequencyWith is PlasmaFrequency with the settings of the caller (nil gives the defaults).
func PlasmaFrequencyWith(s *Settings, electronDensity float64) (float64, error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, err
	}
	if err := check(electronDensity, nonNegative, "electron_density"); err != nil {
		return 0, err
	}
	return finite(math.Sqrt(electronDensity*c.qe*c.qe/(c.eps0*c.me))/twoPi, "electron_density")
}

// CriticalElectronDensity gives the electron density in 1/m^3 where the plasma frequency equals the given frequency in Hz.
func CriticalElectronDensity(frequency float64) (float64, error) {
	return CriticalElectronDensityWith(nil, frequency)
}

// CriticalElectronDensityWith is CriticalElectronDensity with the settings of the caller (nil gives the defaults).
func CriticalElectronDensityWith(s *Settings, frequency float64) (float64, error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, err
	}
	if err := check(frequency, positive, "frequency"); err != nil {
		return 0, err
	}
	w := twoPi * frequency
	return finite(c.eps0*c.me*w*w/(c.qe*c.qe), "frequency")
}

// DebyeLength gives the Debye length in m for a temperature in K and an electron density in 1/m^3.
func DebyeLength(temperature, electronDensity float64) (float64, error) {
	return DebyeLengthWith(nil, temperature, electronDensity)
}

// DebyeLengthWith is DebyeLength with the settings of the caller (nil gives the defaults).
func DebyeLengthWith(s *Settings, temperature, electronDensity float64) (float64, error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, err
	}
	if err := check(temperature, positive, "temperature"); err != nil {
		return 0, err
	}
	if err := check(electronDensity, positive, "electron_density"); err != nil {
		return 0, err
	}
	return finite(math.Sqrt(c.eps0*c.k*temperature/(electronDensity*c.qe*c.qe)), "electron_density")
}

func refractiveIndex(c plasmaConsts, n, f, nu float64) (re, im float64, err error) {
	if err = check(n, nonNegative, "electron_density"); err != nil {
		return
	}
	if err = check(f, positive, "frequency"); err != nil {
		return
	}
	if err = check(nu, nonNegative, "collision_frequency"); err != nil {
		return
	}
	q := c.qe * c.qe / (c.eps0 * c.me)
	w := twoPi * f
	qn := q * n / (w*w + nu*nu)
	a := 1 - qn
	b := -(nu / w) * qn
	if _, err = finite(a, "electron_density"); err != nil {
		return
	}
	if _, err = finite(b, "electron_density"); err != nil {
		return
	}
	m := math.Hypot(a, b)
	switch {
	case m == 0:
		re, im = 0, 0
	case a >= 0:
		re = math.Sqrt(0.5 * (m + a))
		im = b / (2 * re)
	default:
		i := math.Sqrt(0.5 * (m - a))
		re = math.Abs(b) / (2 * i)
		im = math.Copysign(i, b)
	}
	return re, im + 0, nil
}

// PlasmaRefractiveIndex gives the complex refractive index (real and imaginary part) of a plasma.
// Inputs: electron density in 1/m^3, wave frequency in Hz, collision frequency in 1/s.
func PlasmaRefractiveIndex(electronDensity, frequency, collisionFrequency float64) (re, im float64, err error) {
	return PlasmaRefractiveIndexWith(nil, electronDensity, frequency, collisionFrequency)
}

// PlasmaRefractiveIndexWith is PlasmaRefractiveIndex with the settings of the caller (nil gives the defaults).
func PlasmaRefractiveIndexWith(s *Settings, electronDensity, frequency, collisionFrequency float64) (re, im float64, err error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, 0, err
	}
	return refractiveIndex(c, electronDensity, frequency, collisionFrequency)
}

const dbPerNeper = 20 * math.Log10E

func attenuation(c plasmaConsts, n, f, nu float64) (float64, error) {
	_, im, err := refractiveIndex(c, n, f, nu)
	if err != nil {
		return 0, err
	}
	k := dbPerNeper * twoPi * f / c.c0
	return finite(-k*im, "electron_density")
}

// PlasmaAttenuationDbPerM gives the attenuation of a wave in a plasma in dB per metre.
func PlasmaAttenuationDbPerM(electronDensity, frequency, collisionFrequency float64) (float64, error) {
	return PlasmaAttenuationDbPerMWith(nil, electronDensity, frequency, collisionFrequency)
}

// PlasmaAttenuationDbPerMWith is PlasmaAttenuationDbPerM with the settings of the caller (nil gives the defaults).
func PlasmaAttenuationDbPerMWith(s *Settings, electronDensity, frequency, collisionFrequency float64) (float64, error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, err
	}
	return attenuation(c, electronDensity, frequency, collisionFrequency)
}

// LayerAttenuationDb gives the attenuation of a plasma layer in dB for a thickness in m.
func LayerAttenuationDb(electronDensity, frequency, collisionFrequency, thickness float64) (float64, error) {
	return LayerAttenuationDbWith(nil, electronDensity, frequency, collisionFrequency, thickness)
}

// LayerAttenuationDbWith is LayerAttenuationDb with the settings of the caller (nil gives the defaults).
func LayerAttenuationDbWith(s *Settings, electronDensity, frequency, collisionFrequency, thickness float64) (float64, error) {
	c, err := plasmaSettings(s)
	if err != nil {
		return 0, err
	}
	if err := check(thickness, nonNegative, "thickness"); err != nil {
		return 0, err
	}
	att, err := attenuation(c, electronDensity, frequency, collisionFrequency)
	if err != nil {
		return 0, err
	}
	return finite(att*thickness, "thickness")
}

// IsBlackedOut tells whether a radio frequency in Hz is below the plasma frequency.
func IsBlackedOut(electronDensity, frequency float64) (bool, error) {
	return IsBlackedOutWith(nil, electronDensity, frequency)
}

// IsBlackedOutWith is IsBlackedOut with the settings of the caller (nil gives the defaults).
func IsBlackedOutWith(s *Settings, electronDensity, frequency float64) (bool, error) {
	if err := check(frequency, positive, "frequency"); err != nil {
		return false, err
	}
	fp, err := PlasmaFrequencyWith(s, electronDensity)
	if err != nil {
		return false, err
	}
	return frequency < fp, nil
}

// PlasmaFrequencyBatch writes one PlasmaFrequency result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
// A nil settings argument selects the defaults.
func PlasmaFrequencyBatch(s *Settings, electronDensity []float64, out []float64) error {
	return runBatch(out, []batchInput{{"electron_density", electronDensity}}, func(i int) (float64, error) {
		return PlasmaFrequencyWith(s, electronDensity[i])
	})
}

// PlasmaAttenuationDbPerMBatch writes one PlasmaAttenuationDbPerM result per element into out.
// Inputs must have the length of out; invalid elements become NaN and the first error is returned.
// Use disjoint slices or identical input and output slices; shifted overlaps are not supported.
// A nil settings argument selects the defaults.
func PlasmaAttenuationDbPerMBatch(s *Settings, electronDensity, frequency, collisionFrequency []float64, out []float64) error {
	return runBatch(out, []batchInput{{"electron_density", electronDensity}, {"frequency", frequency}, {"collision_frequency", collisionFrequency}}, func(i int) (float64, error) {
		return PlasmaAttenuationDbPerMWith(s, electronDensity[i], frequency[i], collisionFrequency[i])
	})
}
