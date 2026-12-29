# Settings: a block of the C library, the config file, the environment and the default of the package.
# A settings object is a list of class `ricemath_edl_settings` with `ptr` (the block) and `origin`
# (a named character vector: where each changed key came from). It is never changed in place.

.new_settings <- function(ptr, origin = character()) {
  structure(list(ptr = ptr, origin = origin), class = "ricemath_edl_settings")
}

.check_settings <- function(s) {
  if (!inherits(s, "ricemath_edl_settings")) {
    stop(ricemath_edl_error("BadArgument", "settings", "not a settings object"))
  }
  s
}

# The keys and lines of the yaml text of a block, as a named character vector (path -> text).
.flatten_yaml <- function(text) {
  out <- character()
  path <- character()
  indent <- integer()
  for (line in strsplit(text, "\n", fixed = TRUE)[[1L]]) {
    m <- regmatches(line, regexec("^( *)([A-Za-z0-9_.]+):(.*)$", line))[[1L]]
    if (length(m) == 0L) next
    depth <- nchar(m[2L])
    while (length(indent) > 0L && indent[length(indent)] >= depth) {
      indent <- indent[-length(indent)]
      path <- path[-length(path)]
    }
    value <- trimws(sub("\\s+#.*$", "", m[4L]))
    parts <- c(path, m[3L])
    parts <- parts[parts != "edl"]
    if (nzchar(value)) out[paste(parts, collapse = ".")] <- value
    indent <- c(indent, depth)
    path <- c(path, m[3L])
  }
  out
}

# Record the origin of the keys that an operation changed.
.mark <- function(before, after, origin_text, origin) {
  a <- .flatten_yaml(before)
  b <- .flatten_yaml(after)
  changed <- names(b)[is.na(a[names(b)]) | a[names(b)] != b]
  changed <- sub("\\.set$", "", changed)
  changed <- sub("_sd$", "", changed)
  origin[unique(changed)] <- origin_text
  origin
}

.apply <- function(s, fn, text, origin_text, file = NULL) {
  out <- .new_settings(.Call(C_edl_settings_copy, s$ptr), s$origin)
  before <- .Call(C_edl_settings_yaml, s$ptr)
  res <- .edl_check(fn(out$ptr, text), file = file, text = text)
  out$origin <- .mark(before, .Call(C_edl_settings_yaml, out$ptr), origin_text, out$origin)
  out
}

.read_text <- function(path) {
  if (!is.character(path) || length(path) != 1L || !file.exists(path)) {
    stop(ricemath_edl_error("BadArgument", "path", "the file does not exist"))
  }
  rawToChar(readBin(path, "raw", file.size(path)))
}

.apply_env <- function(s, environ) {
  for (name in sort(names(environ))) {
    if (!startsWith(name, "RICEMATH_EDL_")) next
    before <- .Call(C_edl_settings_yaml, s$ptr)
    out <- .new_settings(.Call(C_edl_settings_copy, s$ptr), s$origin)
    res <- .edl_check(.Call(C_edl_settings_apply_env_var, out$ptr, name, environ[[name]]), key = name)
    if (res != 0L) {
      out$origin <- .mark(before, .Call(C_edl_settings_yaml, out$ptr),
                          paste("environment variable", name), out$origin)
      s <- out
    }
  }
  s
}

.initial_settings <- function(environ) {
  s <- .new_settings(.Call(C_edl_settings_new))
  path <- if ("RICEMATH_CONFIG" %in% names(environ)) environ[["RICEMATH_CONFIG"]] else ""
  if (nzchar(path)) s <- settings_from_file(path, s)
  .apply_env(s, as.list(environ))
}

#' Settings of the library
#'
#' `settings()` gives the default settings of the package: the built-in defaults, then the file
#' that `RICEMATH_CONFIG` names, then the variables `RICEMATH_EDL_*`, read when the package is
#' loaded, then `set_default_settings()`. With `builtin = TRUE` it gives the built-in defaults only. Arguments `key = value` change keys (a number, a pair
#' `c(value, std_dev)` or a text that names a set). A settings object is never changed in place.
#' @noRd
settings <- function(..., base = NULL, builtin = FALSE) {
  s <- if (builtin) .new_settings(.Call(C_edl_settings_new)) else
    if (is.null(base)) .state$default else .check_settings(base)
  changes <- list(...)
  for (key in names(changes)) s <- settings_set(s, key, changes[[key]])
  s
}

settings_from_file <- function(path, base = NULL) {
  s <- if (is.null(base)) .new_settings(.Call(C_edl_settings_new)) else .check_settings(base)
  .apply(s, function(p, t) .Call(C_edl_settings_apply_yaml, p, t), .read_text(path),
         paste("file", path), file = path)
}

settings_from_env <- function(environ = Sys.getenv(), base = NULL) {
  s <- if (is.null(base)) .new_settings(.Call(C_edl_settings_new)) else .check_settings(base)
  .apply_env(s, as.list(environ))
}

settings_from_env_text <- function(text, base = NULL, file = NULL) {
  s <- if (is.null(base)) .new_settings(.Call(C_edl_settings_new)) else .check_settings(base)
  .apply(s, function(p, t) .Call(C_edl_settings_apply_env_text, p, t), text,
         paste("env text", if (is.null(file)) "" else file), file = file)
}

set_default_settings <- function(s) {
  .state$default <- .check_settings(s)
  invisible(s)
}

settings_get <- function(s, key) {
  res <- .edl_check(.Call(C_edl_settings_get, .check_settings(s)$ptr, key), key = key)
  c(value = res[[1L]], std_dev = res[[2L]])
}

settings_set <- function(s, key, value, std_dev = 0, fraction = NULL) {
  out <- .new_settings(.Call(C_edl_settings_copy, .check_settings(s)$ptr), s$origin)
  if (is.character(value)) {
    res <- .Call(C_edl_settings_set_named, out$ptr, key, value)
  } else if (!is.null(fraction)) {
    res <- .Call(C_edl_settings_set_fraction, out$ptr, key, fraction[[1L]], fraction[[2L]])
  } else {
    if (length(value) == 2L) { std_dev <- value[[2L]]; value <- value[[1L]] }
    res <- .Call(C_edl_settings_set, out$ptr, key, as.double(value), as.double(std_dev))
  }
  .edl_check(res, key = key)
  out$origin[key] <- "program"
  out
}

settings_yaml <- function(s) .edl_check(.Call(C_edl_settings_yaml, .check_settings(s)$ptr))

settings_fingerprint <- function(s) {
  .edl_check(.Call(C_edl_settings_fingerprint, .check_settings(s)$ptr))
}

#' Describe settings: a data frame with one row for each key
#' @noRd
describe_settings <- function(s = NULL) {
  s <- if (is.null(s)) .state$default else .check_settings(s)
  info <- .Call(C_edl_settings_info)
  flat <- .flatten_yaml(settings_yaml(s))
  rows <- list()
  for (i in seq_along(info$key)) {
    key <- info$key[[i]]
    cite <- if (info$locator[[i]] %in% c("", "-")) info$citation[[i]] else
      paste0(info$citation[[i]], "; locator: ", info$locator[[i]])
    got <- .Call(C_edl_settings_get, s$ptr, key)
    origin <- if (key %in% names(s$origin)) s$origin[[key]] else "default"
    if (inherits(got, "edl_c_error")) {   # a set: one row for the set and one for each member
      rows[[length(rows) + 1L]] <- data.frame(key = key, value = NA_real_, std_dev = NA_real_,
        unit = info$unit[[i]], citation = cite, origin = origin, set = flat[[paste0(key, ".set")]])
      members <- names(flat)[startsWith(names(flat), paste0(key, "."))]
      for (m in setdiff(sub("_sd$", "", members), paste0(key, ".set"))) {
        v <- .Call(C_edl_settings_get, s$ptr, m)
        if (inherits(v, "edl_c_error")) next
        rows[[length(rows) + 1L]] <- data.frame(key = m, value = v[[1L]], std_dev = v[[2L]],
          unit = info$unit[[i]], citation = cite, origin = if (m %in% names(s$origin)) s$origin[[m]] else origin,
          set = NA_character_)
      }
    } else {
      rows[[length(rows) + 1L]] <- data.frame(key = key, value = got[[1L]], std_dev = got[[2L]],
        unit = info$unit[[i]], citation = cite, origin = origin, set = NA_character_)
    }
  }
  out <- do.call(rbind, rows)
  out <- out[!duplicated(out$key), ]
  rownames(out) <- NULL
  out
}

#' @export
print.ricemath_edl_settings <- function(x, ...) {
  cat("<ricemath_edl_settings ", settings_fingerprint(x), ">\n", sep = "")
  invisible(x)
}
