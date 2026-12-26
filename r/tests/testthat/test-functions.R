# The public functions: results equal the C results for the same input, and bad input gives
# an error that the caller can catch. The process never stops.
# Criterion 2: input the C library rejects becomes an R error, and the session goes on.
# Proved by "input that the C library rejects gives an error that tryCatch can read"
# and "an answer that does not fit gives an overflow error and the session goes on".

test_that("each function of the header is reachable by its public name", {
  header <- readLines(file.path(test_path(), "..", "..", "..", "capi", "include", "ricemath_sequences.h"),
                      warn = FALSE)
  skip_if(length(header) == 0L, "the C header is not next to this package")
  names <- sub("^.* rm_sequences_([a-z0-9_]+)\\(.*$", "\\1", grep("^int32_t rm_sequences_", header, value = TRUE))
  # Exceptions, each with its reason:
  # - the `_u128` forms are the default form of the same R function (argument `wide`);
  # - `zigzag_work_len` is internal: the R function allocates its own work buffer;
  # - `prime_count` and `prime_count_work_len` are not in the task that added the other named
  #   numbers; they need a work buffer that grows with sqrt(x), and no cap was chosen for it.
  names <- setdiff(names, c("error_kind",
    "motzkin_u128", "schroeder_large_u128", "schroeder_small_u128", "zigzag_u128",
    "zigzag_work_len", "prime_count", "prime_count_work_len",
    "is_prime_u128", "factor", "factor_u128", "radical", "abc_quality"))
  expect_gt(length(names), 30L)
  exported <- getNamespaceExports("ricemathsequences")
  expect_equal(setdiff(names, exported), character(0))
})

test_that("whole-number results are exact decimal strings", {
  expect_identical(fibonacci(10), "55")
  expect_identical(fibonacci(93), "12200160415121876738")
  expect_identical(binomial(12, 5), "792")
  expect_identical(factorial("20"), "2432902008176640000")
  expect_identical(is_prime(97), TRUE)
  expect_identical(is_prime(91), FALSE)
  expect_identical(mobius(30), -1L)
  expect_identical(omega(360), 3L)
  expect_identical(big_omega(360), 6L)
  expect_identical(next_prime(100), "101")
  expect_identical(primes_into(5), c("2", "3", "5", "7", "11"))
  expect_identical(fibonacci_index(55), 10L)
  expect_null(fibonacci_index(54))
  expect_null(polygonal_index(3, 11))
})

test_that("sequence functions agree with each other", {
  expect_identical(berlekamp_massey(fibonacci_into(12), 1000000007), c("1", "1"))
  expect_identical(guess_linear_recurrence(fibonacci_into(20)), c("1", "1"))
  expect_null(guess_linear_recurrence(c(1, 2, 4, 9, 16)))
  expect_identical(linear_recurrence_nth(c(1, 1), c(0, 1), 10), "55")
  expect_identical(linear_recurrence_nth_mod(c(1, 1), c(0, 1), 10, 1000000007), "55")
  expect_identical(inverse_binomial_transform(binomial_transform(c(1, 2, 3, 4))), c("1", "2", "3", "4"))
  expect_identical(inverse_mobius_transform(mobius_transform(c(5, 6, 7, 8))), c("5", "6", "7", "8"))
  # Euler indexing starts at part size 1; partitions_into starts at p(0).
  parts <- partitions_into(6)
  expect_identical(euler_transform(rep(1, 5)), parts[-1])
  expect_identical(inverse_euler_transform(parts[-1]), rep("1", 5))
})

test_that("an answer that does not fit gives an overflow error and the session goes on", {
  err <- tryCatch(fibonacci(94), error = function(e) e)
  expect_s3_class(err, "ricemath_overflow")
  expect_s3_class(err, "ricemath_error")
  expect_identical(err$kind, "overflow")
  expect_identical(fibonacci(5), "5")
})

test_that("input that the C library rejects gives an error that tryCatch can read", {
  err <- tryCatch(polygonal(2, 5), error = function(e) e)
  expect_s3_class(err, "ricemath_invalidinput")
  expect_gt(err$position, 0L)
  expect_error(berlekamp_massey(c(1, 2, 3), 4), class = "ricemath_error")
  expect_error(linear_recurrence_nth(numeric(0), numeric(0), 3), class = "ricemath_error")
  expect_error(totient(0), class = "ricemath_error")
})

test_that("input that is not a whole number in range is an R error", {
  expect_error(fibonacci(-1), "whole number")
  expect_error(fibonacci(1.5), "whole number")
  expect_error(fibonacci(NA), "whole number")
  expect_error(fibonacci("12x"), "whole number")
  expect_error(fibonacci(2^32), "whole number")
  expect_error(binomial_transform(list(1, 2)), "whole numbers")
  expect_error(binomial_transform(c("1", "340282366920938463463374607431768211456")), "whole number")
  expect_error(fibonacci(), "missing")
  expect_identical(binomial_transform(c("-5", "7")), c("-5", "2"))
})
