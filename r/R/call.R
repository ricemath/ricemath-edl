# The call of a function: arguments, standard deviations and the result forms.

.edl_sds <- function(std_dev, argnames) {
  if (is.null(std_dev)) return(NULL)
  n <- length(argnames)
  if (is.list(std_dev) || !is.null(names(std_dev))) {
    bad <- setdiff(names(std_dev), argnames)
    if (length(bad) > 0L || is.null(names(std_dev))) {
      stop(ricemath_edl_error("BadArgument", "std_dev", "names must be names of the arguments"))
    }
    sds <- lapply(argnames, function(a) if (a %in% names(std_dev)) std_dev[[a]] else 0)
  } else if (length(std_dev) == n) {
    sds <- as.list(std_dev)
  } else {
    stop(ricemath_edl_error("BadArgument", "std_dev",
                            "give a named list or one number for each argument"))
  }
  lapply(sds, function(s) as.double(s))
}

.edl_uncertain <- function(value, sd, kind, input) {
  kinds <- c("NearLimit", "OutsideCalibration")
  warning <- ifelse(kind == 0L, "", paste0(kinds[pmax(kind, 1L)], ": ", input))
  structure(list(value = value, std_dev = sd, warning = warning), class = "ricemath_uncertain")
}

.edl_call <- function(name, args, std_dev, settings, calibration, uses_settings, correlation = NULL) {
  argnames <- names(args)
  vals <- lapply(args, function(a) {
    if (!is.numeric(a) && !is.logical(a)) {
      stop(ricemath_edl_error("BadArgument", "", "an argument must be numeric"), call. = FALSE)
    }
    as.double(a)
  })
  sds <- .edl_sds(std_dev, argnames)
  lens <- c(lengths(vals), lengths(sds))
  n <- if (any(lens == 0L)) 0L else max(lens)
  if (any(lens != 0L & lens != 1L & lens != n)) {
    stop(ricemath_edl_error("LengthMismatch", "", "the arguments must have equal length or length 1"))
  }
  ptr <- NULL
  if (uses_settings) {
    s <- if (is.null(settings)) .state$default else settings
    if (!inherits(s, "ricemath_edl_settings")) {
      stop(ricemath_edl_error("BadArgument", "settings", "not a settings object"))
    }
    ptr <- s$ptr
  }
  if (!is.null(calibration) && (!is.character(calibration) || length(calibration) != 1L)) {
    stop(ricemath_edl_error("BadArgument", "calibration", "a single text is needed"))
  }
  if (!is.null(correlation)) {
    if (is.null(sds) || !is.matrix(correlation) ||
        !is.numeric(correlation) || !identical(dim(correlation), rep(length(args), 2L))) {
      stop(ricemath_edl_error("BadArgument", "correlation", "give an input correlation matrix and std_dev"))
    }
    correlation <- as.double(t(correlation))
  }
  res <- .edl_check(.Call(C_edl_call, name, ptr, calibration, vals, sds, correlation), call = sys.call(-2))
  out <- if (is.null(sds)) res$value else
    lapply(seq_along(res$value), function(i)
      .edl_uncertain(res$value[[i]], res$std_dev[[i]], res$warning_kind[[i]], res$warning_input[[i]]))
  if (!is.null(correlation)) {
    out <- lapply(seq_along(out), function(i) {
      out[[i]]$gradient <- res$gradient[[i]]
      out[[i]]
    })
  }
  if (length(out) == 1L) return(out[[1L]])
  if (is.null(sds)) return(complex(real = out[[1L]], imaginary = out[[2L]]))
  names(out) <- c("re", "im")
  out
}

#' @export
format.ricemath_uncertain <- function(x, ...) {
  paste0(format(x$value, ...), " +- ", format(x$std_dev, ...))
}

#' @export
print.ricemath_uncertain <- function(x, ...) {
  print(noquote(format(x, ...)))
  w <- x$warning[nzchar(x$warning)]
  if (length(w) > 0L) cat("warning:", unique(w), sep = "\n  ")
  invisible(x)
}

#' @export
as.data.frame.ricemath_uncertain <- function(x, ...) {
  data.frame(value = x$value, std_dev = x$std_dev, warning = x$warning, ...)
}
