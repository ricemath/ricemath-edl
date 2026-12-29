unescape <- function(s) {
  s <- gsub("\\n", "\n", s, fixed = TRUE)
  s <- gsub("\\r", "\r", s, fixed = TRUE)
  gsub("\\t", "\t", s, fixed = TRUE)
}

test_that("every case of spec/config_cases.tsv gives the expected result", {
  rows <- read_tsv_rows(file.path(repo_root(), "spec", "config_cases.tsv"))
  expect_gt(length(rows), 40L)
  for (cols in rows) {
    id <- cols[[1L]]
    form <- cols[[2L]]
    text <- unescape(cols[[3L]])
    words <- strsplit(cols[[4L]], " ", fixed = TRUE)[[1L]]
    checks <- if (length(cols) > 4L) cols[[5L]] else ""
    fresh <- settings(builtin = TRUE)
    before <- settings_yaml(fresh)
    apply <- function() {
      if (form == "yaml") {
        path <- tempfile(fileext = ".yml")
        writeBin(charToRaw(text), path)
        settings_from_file(path, base = fresh)
      } else {
        settings_from_env_text(text, base = fresh)
      }
    }
    if (words[[1L]] == "ok") {
      got <- apply()
      expect_true(inherits(got, "ricemath_edl_settings"), info = id)
    } else {
      err <- tryCatch(apply(), ricemath_edl_error = function(e) e)
      expect_s3_class(err, "ricemath_edl_error")
      expect_equal(err$kind, words[[2L]], info = id)
      expect_equal(err$line, as.integer(words[[3L]]), info = id)
      expect_equal(settings_yaml(fresh), before, info = id)
      got <- fresh
    }
    for (check in Filter(nzchar, strsplit(checks, ";", fixed = TRUE)[[1L]])) {
      kv <- strsplit(check, "=", fixed = TRUE)[[1L]]
      vs <- strsplit(kv[[2L]], " ", fixed = TRUE)[[1L]]
      m <- settings_get(got, kv[[1L]])
      expect_equal(unname(m[["value"]]), as.numeric(vs[[1L]]), info = paste(id, kv[[1L]]))
      expect_equal(unname(m[["std_dev"]]), as.numeric(vs[[2L]]), info = paste(id, kv[[1L]]))
    }
  }
})

test_that("settings() gives the defaults and a settings object is never changed in place", {
  a <- settings(builtin = TRUE)
  b <- settings_set(a, "constants.speed_of_light", 3e8)
  expect_equal(unname(settings_get(a, "constants.speed_of_light")[["value"]]), 299792458)
  expect_equal(unname(settings_get(b, "constants.speed_of_light")[["value"]]), 3e8)
  expect_false(settings_fingerprint(a) == settings_fingerprint(b))
  expect_equal(settings_fingerprint(a), settings_fingerprint(settings()))
  c <- settings_set(a, "constants.gravitational_constant", c(6.7e-11, 1e-14))
  expect_equal(settings_get(c, "constants.gravitational_constant")[["std_dev"]], 1e-14)
  d <- settings(a, builtin = FALSE)
  expect_s3_class(d, "ricemath_edl_settings")
})

test_that("the file and the variables RICEMATH_EDL_* are read, in this order, and no other file", {
  path <- tempfile(fileext = ".yml")
  writeLines(c("edl:", "  standard_gravity: 9.8"), path)
  s <- ricemathedl:::.initial_settings(c(RICEMATH_CONFIG = path))
  expect_equal(unname(settings_get(s, "standard_gravity")[["value"]]), 9.8)
  s2 <- ricemathedl:::.initial_settings(c(RICEMATH_CONFIG = path, RICEMATH_EDL_STANDARD_GRAVITY = "9.7"))
  expect_equal(unname(settings_get(s2, "standard_gravity")[["value"]]), 9.7)
  s3 <- ricemathedl:::.initial_settings(c(OTHER = "x", HOME = "/nonexistent"))
  expect_equal(settings_fingerprint(s3), settings_fingerprint(settings(builtin = TRUE)))
  e <- settings_from_env(c(RICEMATH_EDL_STANDARD_GRAVITY = "9.6"), base = settings(builtin = TRUE))
  expect_equal(unname(settings_get(e, "standard_gravity")[["value"]]), 9.6)
  expect_error(ricemathedl:::.initial_settings(c(RICEMATH_CONFIG = tempfile())), class = "ricemath_edl_error")
})

test_that("set_default_settings() changes the settings of a call", {
  old <- settings()
  on.exit(set_default_settings(old))
  before <- debye_length(6000, 1e18)
  set_default_settings(settings_set(settings(builtin = TRUE), "vacuum_permittivity", 9e-12))
  expect_false(identical(before, debye_length(6000, 1e18)))
  expect_equal(before, debye_length(6000, 1e18, settings = settings(builtin = TRUE)))
})

test_that("describe_settings() and settings_yaml() show value, unit, citation and origin", {
  s <- settings_set(settings(builtin = TRUE), "standard_gravity", 9.8)
  d <- describe_settings(s)
  expect_true(all(c("key", "value", "std_dev", "unit", "citation", "origin") %in% names(d)))
  expect_equal(d$origin[d$key == "standard_gravity"], "program")
  expect_equal(d$origin[d$key == "vacuum_permittivity"], "default")
  expect_match(settings_yaml(s), "standard_gravity: 9.8", fixed = TRUE)
})

test_that("a settings error carries kind, argument and reason", {
  err <- tryCatch(settings_get(settings(), "no_such_key"), error = function(e) e)
  expect_s3_class(err, "ricemath_edl_error")
  expect_equal(err$kind, "UnknownKey")
  expect_equal(err$argument, "no_such_key")
  expect_true(nzchar(err$reason))
})
