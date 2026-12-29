# The root of the repository: tools/check_r.sh sets EDL_REPO_ROOT. The tests read spec/ and tests/data/.
repo_root <- function() {
  root <- Sys.getenv("EDL_REPO_ROOT")
  if (!nzchar(root)) stop("EDL_REPO_ROOT is not set; run tools/check_r.sh")
  root
}

read_tsv_rows <- function(path) {
  lines <- readLines(path, warn = FALSE, encoding = "UTF-8")
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  strsplit(lines, "\t", fixed = TRUE)
}

same_bits <- function(a, b) identical(writeBin(as.double(a), raw()), writeBin(as.double(b), raw()))
