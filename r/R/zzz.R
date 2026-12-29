.state <- new.env(parent = emptyenv())

# The default settings of the package: defaults, then the file of RICEMATH_CONFIG, then the
# variables RICEMATH_EDL_*, in this order. No other file is read.
.onLoad <- function(libname, pkgname) {
  .state$default <- .initial_settings(Sys.getenv())
}
