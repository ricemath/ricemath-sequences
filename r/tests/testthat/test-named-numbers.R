# Replay of tests/generated/named_numbers.tsv (made by tools/oracle/gen_named_numbers.py)
# through the public R functions. No value is typed here.
# Criterion: each new function agrees with the reference file, or gives an overflow error when
# the exact value does not fit; one invalid input gives an error that tryCatch can read.

named_path <- function() {
  candidates <- c(
    file.path(test_path(), "..", "..", "..", "tests", "generated", "named_numbers.tsv"),
    file.path("..", "..", "..", "tests", "generated", "named_numbers.tsv")
  )
  found <- candidates[file.exists(candidates)]
  if (length(found) == 0L) NA_character_ else found[[1L]]
}

fits_u128 <- function(text) {
  digits <- sub("^-", "", text)
  max <- "340282366920938463463374607431768211455"
  nchar(digits) < 39L || (nchar(digits) == 39L && digits <= max)
}

test_that("the named numbers agree with the reference file", {
  path <- named_path()
  skip_if(is.na(path), "the reference file is not next to this package")
  lines <- readLines(path, warn = FALSE)
  lines <- lines[!startsWith(lines, "#") & !startsWith(lines, "function\t")]
  funs <- list(
    motzkin = motzkin, schroeder_large = schroeder_large, schroeder_small = schroeder_small,
    zigzag = zigzag, bernoulli = bernoulli, genocchi = genocchi
  )
  bad <- character(0)
  checked <- 0L
  for (line in lines) {
    cols <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    f <- funs[[cols[[1L]]]]
    if (is.null(f)) next
    n <- cols[[2L]]
    expected <- cols[[3L]]
    got <- tryCatch(f(n), ricemath_overflow = function(e) "overflow")
    fits <- if (cols[[1L]] == "bernoulli") {
      all(vapply(strsplit(expected, "/", fixed = TRUE)[[1L]], fits_u128, logical(1L)))
    } else {
      fits_u128(expected)
    }
    # bernoulli and genocchi work to n = 38 (docs/expansion/named-numbers-and-prime-count.md).
    limited <- cols[[1L]] %in% c("bernoulli", "genocchi") && as.numeric(n) > 38
    ok <- if (identical(got, "overflow")) (!fits || limited) else identical(got, expected)
    if (identical(got, "overflow")) NULL else checked <- checked + 1L
    if (!ok) bad <- c(bad, line)
  }
  expect_equal(bad, character(0))
  expect_gt(checked, 300L)
})

test_that("the 64-bit form overflows where the 128-bit form fits", {
  expect_identical(zigzag(24, wide = FALSE), zigzag(24))
  expect_error(zigzag(25, wide = FALSE), class = "ricemath_overflow")
  expect_identical(zigzag(25), "246921480190207983616")
  expect_identical(bernoulli(16), "-3617/510")
})

test_that("bad input to the named numbers gives an error that tryCatch can read", {
  expect_error(bernoulli(64), class = "ricemath_overflow")
  expect_error(genocchi(-1), "whole number")
  expect_error(zigzag(500000), class = "ricemath_overflow")
  err <- tryCatch(motzkin(200), error = function(e) e)
  expect_s3_class(err, "ricemath_error")
  expect_identical(motzkin(3), "4")
})

test_that("radical agrees with the replay data of the repository", {
  path <- file.path(test_path(), "..", "..", "..", "tests", "data", "plain_api.tsv")
  skip_if(!file.exists(path), "the repository data is not next to this package")
  rows <- grep("^radical\\(", readLines(path, warn = FALSE), value = TRUE)
  expect_gt(length(rows), 0L)
  for (row in rows) {
    cells <- strsplit(row, "\t", fixed = TRUE)[[1L]]
    arg <- gsub("_", "", sub("^radical\\((.*)\\)$", "\\1", cells[[1L]]))
    parts <- as.numeric(strsplit(arg, " * ", fixed = TRUE)[[1L]])
    expected <- sub("^Ok\\((.*)\\)$", "\\1", cells[[2L]])
    expect_identical(radical(format(prod(parts), scientific = FALSE)), expected)
  }
})
