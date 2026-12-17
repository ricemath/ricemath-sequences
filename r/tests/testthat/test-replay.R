# Replay of the repository fixture (tests/fixtures/values.tsv) through the C library.
# Each row calls the low-level entry point with the arguments of the row; no value is typed here.
# Criterion 1: every header function, called from r/, agrees with the fixture or the C result.
# Proved by this file, scenario "every fixture row of every function agrees with the C library".

fixture_path <- function() {
  candidates <- c(
    file.path(test_path(), "..", "..", "..", "tests", "fixtures", "values.tsv"),
    file.path("..", "..", "..", "tests", "fixtures", "values.tsv")
  )
  found <- candidates[file.exists(candidates)]
  if (length(found) == 0L) NA_character_ else found[[1L]]
}

parse_arg <- function(text) {
  if (startsWith(text, "[")) {
    inner <- substr(text, 2L, nchar(text) - 1L)
    if (inner == "") character(0) else strsplit(inner, ",", fixed = TRUE)[[1L]]
  } else {
    text
  }
}

list_text <- function(v) paste0("[", paste(v, collapse = ","), "]")

format_result <- function(name, v) {
  if (name %in% c("fibonacci_index", "polygonal_index")) {
    if (v[[1L]] == "1") v[[2L]] else "none"
  } else if (name == "is_prime") {
    if (v[[1L]] == "1") "true" else "false"
  } else if (name %in% c(
    "fibonacci_into", "partitions_into", "distinct_partitions_into", "primes_into",
    "binomial_transform", "inverse_binomial_transform", "mobius_transform",
    "inverse_mobius_transform", "euler_transform", "inverse_euler_transform"
  )) {
    list_text(v)
  } else if (name == "berlekamp_massey") {
    paste0(v[[1L]], ";", list_text(v[-1L]))
  } else if (name == "guess_linear_recurrence") {
    if (v[[1L]] == "0") "none" else paste0(v[[2L]], ";", list_text(v[-(1:2)]))
  } else {
    v[[1L]]
  }
}

u64_max <- "18446744073709551615"

above_u64 <- function(o) {
  tokens <- regmatches(o, gregexpr("[0-9]+", o))[[1L]]
  any(nchar(tokens) > 20L | (nchar(tokens) == 20L & tokens > u64_max))
}

u64_functions <- c(
  "totient", "divisor_count", "next_prime", "prev_prime", "catalan", "bell", "factorial",
  "double_factorial", "subfactorial", "fibonacci", "lucas", "nth_prime", "stirling2",
  "stirling1", "divisor_sigma", "polygonal", "pyramidal", "binomial", "fibonacci_into",
  "partitions_into", "distinct_partitions_into", "primes_into", "linear_recurrence_nth_mod"
)

test_that("every fixture row of every function agrees with the C library", {
  path <- fixture_path()
  skip_if(is.na(path), "the repository fixture is not next to this package")
  lines <- readLines(path, warn = FALSE)
  lines <- lines[!startsWith(lines, "#") & !startsWith(lines, "function\t")]
  expect_gt(length(lines), 2000L)
  bad <- character(0)
  seen <- character(0)
  for (line in lines) {
    cols <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    name <- cols[[1L]]
    args <- lapply(strsplit(cols[[2L]], ";", fixed = TRUE)[[1L]], parse_arg)
    err <- cols[[3L]]
    expected <- cols[[4L]]
    seen <- union(seen, name)
    got <- tryCatch(
      format_result(name, do.call(ricemathsequences:::.rm, c(list(name), args))),
      ricemath_error = function(e) e
    )
    ok <- if (err != "-") {
      inherits(got, "ricemath_error") &&
        identical(gsub("_", "", tolower(got$kind)), tolower(sub(":.*", "", err)))
    } else if (name %in% u64_functions && above_u64(expected)) {
      inherits(got, "ricemath_overflow")
    } else {
      identical(got, expected)
    }
    if (!isTRUE(ok)) bad <- c(bad, line)
  }
  expect_equal(bad, character(0))
  expect_gte(length(seen), 38L)
})
