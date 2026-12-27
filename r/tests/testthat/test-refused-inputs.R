# Every refused input gives a ricemath_error that names the input.
# Criterion: a negative number, a number with a fraction, NA, text and a vector of two numbers
# each give an error of class ricemath_error with the input name "n" and position 1.

test_that("each refused input gives a ricemath_error that names the input", {
  bad <- list(-1, 1.5, NA_real_, NA_integer_, "abc", c(1, 2))
  for (x in bad) {
    err <- tryCatch(fibonacci(x), error = function(e) e)
    expect_s3_class(err, "ricemath_error")
    expect_equal(err$field, "n")
    expect_equal(err$position, 1L)
    expect_match(conditionMessage(err), "^fibonacci: invalid_input \\(parameter 1\\), n: ")
  }
})
