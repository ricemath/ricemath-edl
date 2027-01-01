# Given the oracle's C ABI cases, when R marshals them, then records and flags replay.
record_cases <- function() dget(file.path(repo_root(), "r/tests/fixtures/records.R"))
nums <- function(x) as.numeric(unlist(x))

test_that("record results replay the generated C ABI cases", {
  data <- record_cases()
  m <- data$mixture
  expect_equal(unname(unlist(mixture_coefficient(unlist(m$keys), nums(m$fractions)))), nums(m$values))
  w <- data$wind
  expect_equal(unname(unlist(do.call(wind_drift, lapply(w$inputs, nums)))), nums(w$values))
  e <- data$ellipse
  cov <- matrix(nums(e$covariance), 2L, byrow = TRUE)
  expect_equal(unname(unlist(landing_ellipse(cov, e$k))), nums(e$values))
  for (row in data$limits$checks) {
    got <- within_deployment_limits(row$inputs[[1L]], row$inputs[[2L]], nums(data$limits$values))
    expect_identical(unname(unlist(got)), as.logical(nums(row$flags)))
  }
  for (row in data$blackout) {
    expect_identical(do.call(is_blacked_out, row$inputs), as.logical(row$flag))
    args <- c(row$inputs, list(settings = settings(builtin = TRUE)))
    expect_identical(do.call(is_blacked_out, args), as.logical(row$flag))
  }
  expect_true(settings_validate(settings(builtin = TRUE)))
  expect_true(settings_validate())
})

test_that("record inputs reject invalid shapes and C domain errors", {
  data <- record_cases()
  bad <- data$invalid
  expect_error(mixture_coefficient(unlist(bad$unknown_keys), nums(bad$unit_fraction)), class = "ricemath_edl_error")
  expect_error(mixture_coefficient(NA_character_, nums(bad$unit_fraction)), class = "ricemath_edl_error")
  expect_error(landing_ellipse(matrix(nums(bad$bad_covariance), 2L), bad$scale), class = "ricemath_edl_error")
  expect_error(landing_ellipse(matrix(nums(bad$short_covariance), 1L), bad$scale), class = "ricemath_edl_error")
  expect_error(is_blacked_out(bad$negative_density, bad$frequency), class = "ricemath_edl_error")
  expect_error(within_deployment_limits(NaN, bad$pressure, nums(data$limits$values)), class = "ricemath_edl_error")
  args <- lapply(data$wind$inputs, nums)
  args[[1L]] <- args[[1L]][-1L]
  expect_error(do.call(wind_drift, args), class = "ricemath_edl_error")
  expect_error(settings_validate(list()), class = "ricemath_edl_error")
  expect_length(is_blacked_out(numeric(), bad$frequency), 0L)
})

test_that("the eight vector calls replay all generated batch cases", {
  rows <- record_cases()$batches
  expect_setequal(unique(vapply(rows, function(row) row$name, character(1))),
    c("ballistic_entry_speed", "convective_heat_flux", "canopy_diameter", "descent_rate",
      "drag_area_for_rate", "filling_time", "plasma_attenuation_db_per_m", "plasma_frequency"))
  for (row in rows) {
    args <- lapply(row$inputs, function(x) rep(x, 2L))
    if (length(row$options)) args <- c(args, row$options)
    expect_equal(do.call(row$name, args), rep(row$value, 2L), tolerance = 1e-12)
  }
})

test_that("propagation returns reference gradients and correlated input variance", {
  targets <- c("radiative_equilibrium_temperature", "opening_load_g", "critical_electron_density",
    "debye_length", "electron_density", "ionization_fraction", "layer_attenuation_db",
    "plasma_attenuation_db_per_m", "plasma_frequency", "plasma_refractive_index")
  checked <- character()
  for (file in c("heating.tsv", "parachute.tsv", "plasma.tsv")) {
    for (row in read_tsv_rows(file.path(repo_root(), "tests/data", file))) {
      name <- sub("_(re|im)$", "", row[[1L]])
      if (!name %in% targets) next
      x <- as.numeric(strsplit(row[[2L]], ",", fixed = TRUE)[[1L]])
      gradient <- as.numeric(strsplit(row[[4L]], ",", fixed = TRUE)[[1L]])
      n <- length(x)
      corr <- (diag(n) + matrix(1, n, n)) / 2
      sds <- abs(x) / 100
      args <- c(as.list(x), list(std_dev = sds, correlation = corr))
      result <- do.call(name, args)
      independent <- do.call(name, c(as.list(x), list(std_dev = sds, correlation = diag(n))))
      if (grepl("_re$", row[[1L]])) { result <- result$re; independent <- independent$re }
      if (grepl("_im$", row[[1L]])) { result <- result$im; independent <- independent$im }
      expect_equal(as.numeric(result$gradient), gradient, tolerance = 1e-12, info = row[[1L]])
      expect_equal(result$value, as.numeric(row[[3L]]), tolerance = 1e-12)
      gsd <- gradient * sds
      delta <- as.numeric(t(gsd) %*% (corr - diag(n)) %*% gsd)
      expect_equal(result$std_dev^2, independent$std_dev^2 + delta, tolerance = 1e-11)
      checked <- c(checked, name)
    }
  }
  expect_setequal(unique(checked), targets)
  row <- Filter(function(x) x[[1L]] == "debye_length",
    read_tsv_rows(file.path(repo_root(), "tests/data/plasma.tsv")))[[1L]]
  x <- as.numeric(strsplit(row[[2L]], ",", fixed = TRUE)[[1L]])
  expect_error(do.call(debye_length, c(as.list(x), list(correlation = diag(length(x))))),
    class = "ricemath_edl_error")
  expect_error(do.call(debye_length, c(as.list(x), list(std_dev = rep(0, length(x)), correlation = diag(1L)))),
    class = "ricemath_edl_error")
})

test_that("propagation recycles scalar inputs to vector standard deviations", {
  rows <- read_tsv_rows(file.path(repo_root(), "tests/data/plasma.tsv"))
  row <- Filter(function(x) x[[1L]] == "debye_length", rows)[[1L]]
  x <- as.numeric(strsplit(row[[2L]], ",", fixed = TRUE)[[1L]])
  n <- length(x)
  sds <- setNames(lapply(x, function(v) abs(v) / c(100, 200)),
    names(formals(debye_length))[seq_len(n)])
  args <- c(as.list(x), list(std_dev = sds, correlation = diag(n)))
  got <- do.call(debye_length, args)
  expect_length(got$value, 2L)
  expect_equal(dim(got$gradient), c(2L, n))
  for (i in seq_len(2L)) {
    scalar <- do.call(debye_length, c(as.list(x),
      list(std_dev = vapply(sds, function(v) v[[i]], numeric(1)), correlation = diag(n))))
    expect_identical(got$value[[i]], scalar$value)
    expect_identical(got$std_dev[[i]], scalar$std_dev)
    expect_equal(got$gradient[i, ], as.numeric(scalar$gradient))
  }
  empty <- do.call(debye_length, c(as.list(x),
    list(std_dev = setNames(list(numeric(), numeric()), names(sds)), correlation = diag(n))))
  expect_length(empty$value, 0L)
  expect_equal(dim(empty$gradient), c(0L, n))
  invalid <- diag(n)
  invalid[1L, 2L] <- 1
  expect_error(do.call(debye_length, c(as.list(x),
    list(std_dev = rep(0, n), correlation = invalid))), class = "ricemath_edl_error")
})
