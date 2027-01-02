# Random-input test. The gate writes a table of new random cases with the result of the Rust
# library (tools/random_check.py --table) and names it in RICEMATH_RANDOM_TABLE. Each row is the C
# name without the module prefix (and with `_u` for an uncertain form), the inputs, the result.
# Without the variable the test prints one line and passes; with RICEMATH_RANDOM_REQUIRED=1 a
# missing table or a table with no case for this package fails.

# Limits. The plain and `_u` value and the `_u` deviation must be the same bits as the Rust result.
EDL_PROPAGATE_RELATIVE_LIMIT <- 1e-9  # propagate with no correlation against the `_u` deviation

rand_decode <- function(cell) {
  kind <- substr(cell, 1L, 2L)
  body <- substring(cell, 3L)
  if (kind == "d:") {
    bytes <- as.raw(strtoi(substring(body, seq(1L, 15L, 2L), seq(2L, 16L, 2L)), 16L))
    return(readBin(bytes, "double", endian = "big"))
  }
  if (kind == "i:") return(as.numeric(body))
  if (kind == "u:") return(vapply(strsplit(body, ",", fixed = TRUE)[[1L]], rand_decode, numeric(1), USE.NAMES = FALSE))
  stop("unknown cell ", cell)
}

rand_r_function <- function(c_name) {
  name <- sub("^(entry|heating|parachute|plasma)_", "", c_name)
  if (identical(name, c_name)) return(NULL)
  get0(name, envir = asNamespace("ricemathedl"), mode = "function", inherits = FALSE)
}

rand_bits <- function(x) paste(format(as.numeric(x), digits = 17L), collapse = ",")

test_that("random table cases agree with the Rust library and the plain functions", {
  path <- Sys.getenv("RICEMATH_RANDOM_TABLE")
  required <- identical(Sys.getenv("RICEMATH_RANDOM_REQUIRED"), "1")
  if (!nzchar(path)) {
    if (required) fail("random check: RICEMATH_RANDOM_TABLE is not set")
    cat("random check: RICEMATH_RANDOM_TABLE not set; skipped\n")
    succeed()
    return(invisible())
  }
  if (!file.exists(path)) {
    fail(paste("random check: table missing:", path))
    return(invisible())
  }
  lines <- readLines(path, warn = FALSE)
  seed <- sub("^# seed ", "", lines[[1L]])
  rows <- strsplit(lines[nzchar(lines) & !startsWith(lines, "#")], "\t", fixed = TRUE)
  problems <- character()
  cases <- 0L
  fail_case <- function(name, inputs, ours, rust, what) {
    problems <<- c(problems, sprintf("%s: %s\n  inputs %s\n  R result %s\n  Rust result %s",
      name, what, rand_bits(inputs), rand_bits(ours), rand_bits(rust)))
  }
  for (row in rows) {
    c_name <- row[[1L]]
    is_u <- endsWith(c_name, "_u")
    fn <- rand_r_function(if (is_u) substr(c_name, 1L, nchar(c_name) - 2L) else c_name)
    if (is.null(fn)) next
    cells <- lapply(row[-1L], rand_decode)
    rust <- cells[[length(cells)]]
    cells <- cells[-length(cells)]
    cases <- cases + 1L
    if (!is_u) {
      got <- tryCatch(as.numeric(do.call(fn, as.list(unlist(cells)))), error = function(e) NA_real_)
      if (!isTRUE(same_bits(got, rust))) fail_case(c_name, unlist(cells), got, rust, "plain result differs")
      next
    }
    x <- vapply(cells, function(p) p[[1L]], numeric(1))
    sd <- vapply(cells, function(p) p[[2L]], numeric(1))
    plain <- tryCatch(as.numeric(do.call(fn, as.list(x))), error = function(e) NA_real_)
    got <- tryCatch(do.call(fn, c(as.list(x), list(std_dev = sd))), error = function(e) NULL)
    if (is.null(got)) { fail_case(c_name, c(x, sd), NA_real_, rust, "call failed"); next }
    ours <- c(got$value, got$std_dev)
    if (!isTRUE(same_bits(ours, rust))) fail_case(c_name, c(x, sd), ours, rust, "uncertain result differs")
    if (!isTRUE(same_bits(got$value, plain))) fail_case(c_name, c(x, sd), got$value, plain, "value differs from the plain function")
    if ("correlation" %in% names(formals(fn))) {
      prop <- do.call(fn, c(as.list(x), list(std_dev = sd, correlation = diag(length(x)))))
      near <- abs(prop$std_dev - got$std_dev) <= EDL_PROPAGATE_RELATIVE_LIMIT * abs(got$std_dev)
      if (!isTRUE(same_bits(prop$value, plain)) || !isTRUE(near || prop$std_dev == got$std_dev)) {
        fail_case(c_name, c(x, sd), c(prop$value, prop$std_dev), c(plain, got$std_dev), "propagate differs")
      }
    }
  }
  if (required && cases == 0L) fail("random check: the table has no case for the R package")
  if (length(problems)) {
    fail(paste0("random check: ", length(problems), " of ", cases, " cases failed\n",
      paste(utils::head(problems, 5L), collapse = "\n"),
      "\nseed ", seed, "\nrepeat with RICEMATH_RANDOM_SEED=", seed))
  } else if (cases > 0L) {
    succeed()
  }
})
