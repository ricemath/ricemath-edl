# fixture row name -> function, calibration key, part of a complex result
ROWS <- list(
  convective_mars = list("convective_heat_flux", "sutton_graves_mars", NULL),
  convective_air = list("convective_heat_flux", "tr_r376_air", NULL),
  convective_enthalpy_air = list("convective_heat_flux_enthalpy", "tr_r376_air", NULL),
  fay_riddell = list("fay_riddell_heat_flux", NULL, NULL),
  venus_low = list("radiative_heat_flux_venus", NULL, NULL),
  venus_high = list("radiative_heat_flux_venus", NULL, NULL),
  plasma_refractive_index_re = list("plasma_refractive_index", NULL, "re"),
  plasma_refractive_index_im = list("plasma_refractive_index", NULL, "im")
)

reference_rows <- function() {
  files <- sort(list.files(file.path(repo_root(), "tests", "data"), pattern = "\\.tsv$", full.names = TRUE))
  out <- list()
  for (f in files) {
    for (cols in read_tsv_rows(f)) {
      if (length(cols) < 3L || grepl("^(setting_|check_|drift_cov)", cols[[1L]])) next
      out[[length(out) + 1L]] <- list(name = cols[[1L]],
                                      x = as.numeric(strsplit(cols[[2L]], ",", fixed = TRUE)[[1L]]),
                                      value = as.numeric(cols[[3L]]))
    }
  }
  out
}

run <- function(fn, x, key = NULL, std_dev = NULL) {
  args <- as.list(x)
  if (!is.null(key)) args$calibration <- key
  if (!is.null(std_dev)) args$std_dev <- std_dev
  do.call(fn, args)
}

test_that("the reference files replay within 1e-12", {
  count <- 0L
  for (row in reference_rows()) {
    spec <- ROWS[[row$name]]
    if (is.null(spec)) spec <- list(row$name, NULL, NULL)
    if (!exists(spec[[1L]], envir = asNamespace("ricemathedl"), inherits = FALSE)) next
    got <- run(spec[[1L]], row$x, spec[[2L]])
    if (!is.null(spec[[3L]])) got <- if (spec[[3L]] == "re") Re(got) else Im(got)
    expect_true(abs(got - row$value) <= abs(row$value) * 1e-12 + 1e-300, info = row$name)
    count <- count + 1L
  }
  expect_gt(count, 30L)
})

test_that("an exact input gives the bits of the C call of the uncertain form", {
  count <- 0L
  for (row in reference_rows()) {
    spec <- ROWS[[row$name]]
    if (is.null(spec)) spec <- list(row$name, NULL, NULL)
    if (!is.null(spec[[3L]]) || !exists(spec[[1L]], envir = asNamespace("ricemathedl"), inherits = FALSE)) next
    plain <- run(spec[[1L]], row$x, spec[[2L]])
    u <- run(spec[[1L]], row$x, spec[[2L]], std_dev = rep(0, length(row$x)))
    expect_s3_class(u, "ricemath_uncertain")
    expect_true(same_bits(plain, u$value), info = row$name)
    expect_true(all(u$std_dev >= 0), info = row$name)
    count <- count + 1L
  }
  expect_gt(count, 25L)
})

test_that("a function takes vectors and recycles length 1", {
  x <- c(6000, 7000, 8000)
  got <- debye_length(x, 1e18)
  expect_length(got, 3L)
  for (i in 1:3) expect_true(same_bits(got[[i]], debye_length(x[[i]], 1e18)))
  expect_length(debye_length(numeric(), 1e18), 0L)
  err <- tryCatch(debye_length(c(1, 2, 3), c(1, 2)), error = function(e) e)
  expect_s3_class(err, "ricemath_edl_error")
})

test_that("std_dev gives an uncertain result with value, std_dev and warning", {
  r <- canopy_diameter(40, 0.8, std_dev = list(drag_area = 1, drag_coefficient = 0.02))
  expect_s3_class(r, "ricemath_uncertain")
  expect_gt(r$std_dev, 0)
  expect_equal(r$warning, "")
  expect_equal(r$value, canopy_diameter(40, 0.8))
  r2 <- canopy_diameter(40, 0.8, std_dev = c(1, 0.02))
  expect_equal(r2$std_dev, r$std_dev)
  z <- plasma_refractive_index(1e17, 1e10, 1e9)
  expect_type(z, "complex")
  p <- plasma_refractive_index(1e17, 1e10, 1e9, std_dev = c(electron_density = 1e15))
  expect_equal(p$re$value, Re(z))
  expect_equal(p$im$value, Im(z))
})

test_that("the settings argument and the calibration key change the result", {
  s <- settings_set(settings(builtin = TRUE), "vacuum_permittivity", 9e-12)
  expect_false(identical(debye_length(6000, 1e18, settings = s), debye_length(6000, 1e18)))
  a <- convective_heat_flux(1e-4, 5e3, 1, calibration = "sutton_graves_mars")
  b <- convective_heat_flux(1e-4, 5e3, 1, calibration = "tr_r376_air")
  expect_false(identical(a, b))
  err <- tryCatch(convective_heat_flux(1e-4, 5e3, 1, calibration = "no_such_set"), error = function(e) e)
  expect_s3_class(err, "ricemath_edl_error")
  expect_equal(err$kind, "UnknownSet")
})

test_that("one invalid input for each function gives a ricemath_edl_error", {
  keyed <- c(convective_heat_flux = "tr_r376_air", convective_heat_flux_enthalpy = "tr_r376_air")
  fns <- ls(asNamespace("ricemathedl"), pattern = "^[a-z]")
  fns <- fns[vapply(fns, function(n) {
    f <- get(n, asNamespace("ricemathedl")); is.function(f) && "std_dev" %in% names(formals(f))
  }, logical(1))]
  expect_gte(length(fns), 31L)
  for (name in fns) {
    f <- get(name, asNamespace("ricemathedl"))
    n <- length(setdiff(names(formals(f)), c("std_dev", "calibration", "settings", "correlation")))
    key <- if (name %in% names(keyed)) keyed[[name]] else NULL
    x <- c(NaN, rep(1, n - 1L))
    err <- tryCatch(run(f, x, key), error = function(e) e)
    expect_s3_class(err, "ricemath_edl_error")
    expect_true(all(c("kind", "argument", "reason") %in% names(err)), info = name)
    err <- tryCatch(run(f, x, key, std_dev = rep(0, n)), error = function(e) e)
    expect_s3_class(err, "ricemath_edl_error")
  }
  err <- tryCatch(canopy_diameter(40, 0.8, std_dev = c(-1, 0)), error = function(e) e)
  expect_s3_class(err, "ricemath_edl_error")
})
