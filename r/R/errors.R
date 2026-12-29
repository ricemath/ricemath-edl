# Errors: a condition of class `ricemath_edl_error` with kind, argument and reason.

.status_kinds <- c(
  `1` = "NullPointer", `2` = "Internal", `3` = "BadArgument", `4` = "LengthMismatch",
  `10` = "OutOfRange", `11` = "NotFinite", `12` = "BadSetting", `20` = "BadStdDev",
  `21` = "BadCorrelation", `22` = "Unavailable", `30` = "UnknownKey", `31` = "UnknownSet",
  `32` = "BadNumber", `33` = "OutOfRange", `34` = "NegativeStdDev", `35` = "BadSyntax",
  `36` = "TooDeep", `37` = "DuplicateKey", `38` = "DuplicateSection", `39` = "NotSupported"
)

#' Make an error condition of the package
#'
#' @param kind Name of the kind, for example `"OutOfRange"`.
#' @param argument The name of the argument or key (or the text of a config line).
#' @param reason The reason in words.
#' @param line Line of a config text, 0 for none.
#' @param index Row (first is 1) of a vector call, 0 for none.
#' @param file File of a config text, or NULL.
#' @return A condition of class `ricemath_edl_error`; `stop()` it.
#' @noRd
ricemath_edl_error <- function(kind, argument = "", reason = "", line = 0L, index = 0L,
                               file = NULL, call = NULL) {
  where <- if (!is.null(file)) paste0(file, if (line > 0) paste0(":", line), ": ")
           else if (line > 0) paste0("line ", line, ": ") else ""
  arg <- if (nzchar(argument)) paste0(" (", argument, ")") else ""
  row <- if (index > 0) paste0(" [row ", index, "]") else ""
  structure(
    class = c("ricemath_edl_error", "error", "condition"),
    list(message = paste0(where, kind, ": ", reason, arg, row), call = call, kind = kind,
         argument = argument, reason = reason, line = as.integer(line),
         index = as.integer(index), file = file)
  )
}

# Signal the error of a C result list (class edl_c_error); other values pass.
.edl_check <- function(res, file = NULL, text = NULL, key = "", call = sys.call(-1)) {
  if (!inherits(res, "edl_c_error")) return(res)
  arg <- res$argument
  if (!nzchar(arg)) arg <- key
  if (!is.null(text) && res$line > 0L && res$end > res$start) {
    raw <- charToRaw(text)
    if (res$end <= length(raw)) arg <- rawToChar(raw[(res$start + 1L):res$end])
  }
  kind <- .status_kinds[[as.character(res$status)]]
  if (is.null(kind)) kind <- paste0("Status", res$status)
  stop(ricemath_edl_error(kind, arg, res$reason, res$line, res$index, file, call))
}
