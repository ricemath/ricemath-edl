# Record calls keep the field names and SI units of the C interface.
.record_numbers <- function(x, count = NULL) {
  if (!is.numeric(x) || (!is.null(count) && length(x) != count)) {
    stop(ricemath_edl_error("BadArgument", "", "numeric input of the required length is needed"))
  }
  as.double(x)
}

.record_call <- function(name, args, settings = NULL) {
  ptr <- if (is.null(settings)) NULL else .check_settings(settings)$ptr
  .edl_check(.Call(C_edl_record, name, ptr, args))
}

mixture_coefficient <- function(keys, mass_fractions) {
  if (!is.character(keys) || anyNA(keys) || length(keys) != length(mass_fractions)) {
    stop(ricemath_edl_error("BadArgument", "keys", "one species key per mass fraction is needed"))
  }
  .record_call("mixture_coefficient", list(keys, .record_numbers(mass_fractions)))
}

within_deployment_limits <- function(mach, dynamic_pressure, limits) {
  .record_call("within_deployment_limits", list(.record_numbers(mach, 1L),
    .record_numbers(dynamic_pressure, 1L), .record_numbers(limits, 4L)))
}

wind_drift <- function(layer_heights, descent_rates, wind_east, wind_north) {
  args <- lapply(list(layer_heights, descent_rates, wind_east, wind_north), .record_numbers)
  if (length(unique(lengths(args))) != 1L) {
    stop(ricemath_edl_error("LengthMismatch", "", "layer arrays must have equal lengths"))
  }
  .record_call("wind_drift", args)
}

landing_ellipse <- function(covariance, k) {
  if (!is.matrix(covariance) || !identical(dim(covariance), c(2L, 2L))) {
    stop(ricemath_edl_error("BadArgument", "covariance", "a two by two matrix is needed"))
  }
  .record_call("landing_ellipse", list(.record_numbers(t(covariance), 4L), .record_numbers(k, 1L)))
}

is_blacked_out <- function(electron_density, frequency, settings = NULL) {
  s <- if (is.null(settings)) .state$default else .check_settings(settings)
  args <- lapply(list(electron_density, frequency), .record_numbers)
  lens <- lengths(args)
  n <- if (any(lens == 0L)) 0L else max(lens)
  if (any(lens != 0L & lens != 1L & lens != n)) {
    stop(ricemath_edl_error("LengthMismatch", "", "give equal lengths or length one"))
  }
  vapply(seq_len(n), function(i) .record_call("is_blacked_out",
    lapply(args, function(x) x[[if (length(x) == 1L) 1L else i]]), s), logical(1))
}

settings_validate <- function(settings = NULL) {
  s <- if (is.null(settings)) .state$default else .check_settings(settings)
  invisible(.record_call("settings_validate", list(), s))
}
