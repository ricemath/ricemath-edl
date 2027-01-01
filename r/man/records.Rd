\name{ricemath_edl_records}
\alias{mixture_coefficient}
\alias{within_deployment_limits}
\alias{wind_drift}
\alias{landing_ellipse}
\alias{is_blacked_out}
\alias{settings_validate}
\title{Records, flags and settings validation}
\description{Calls to the C interface that take records or return named fields. Units are SI.}
\usage{
mixture_coefficient(keys, mass_fractions)
within_deployment_limits(mach, dynamic_pressure, limits)
wind_drift(layer_heights, descent_rates, wind_east, wind_north)
landing_ellipse(covariance, k)
is_blacked_out(electron_density, frequency, settings = NULL)
settings_validate(settings = NULL)
}
\arguments{
\item{keys}{Species calibration set keys, one per mass fraction.}
\item{mass_fractions}{Numeric vector of mass fractions.}
\item{mach}{Mach number.}
\item{dynamic_pressure}{Dynamic pressure in Pa.}
\item{limits}{Four numeric limits: minimum Mach, maximum Mach, minimum pressure, maximum pressure.}
\item{layer_heights}{Layer heights in m.}
\item{descent_rates}{Descent speeds in m/s, one per layer.}
\item{wind_east, wind_north}{Wind components in m/s, one per layer.}
\item{covariance}{Two by two position covariance matrix in m squared.}
\item{k}{Positive ellipse scale.}
\item{electron_density}{Electron density in inverse cubic metres.}
\item{frequency}{Radio frequency in Hz.}
\item{settings}{Settings object, or NULL for the package defaults.}
}
\value{Mixture: value and standard deviation. Deployment: logical fields for each limit and all.
Wind: east_m, north_m and time_s. Ellipse: major_m, minor_m, angle_rad and share_inside.
Blackout: logical vector, with length-one recycling. Settings validation: invisible TRUE.
Invalid inputs raise a ricemath_edl_error.}
