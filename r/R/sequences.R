#' Call one function of the C library and return its result strings.
#'
#' A failure of the C library becomes an R error of class `ricemath_error`.
#' The condition holds `kind`, `position`, `field` and `reason`.
#'
#' @param name Name of the function in the C library, without its prefix.
#' @param ... Arguments, in the order of the C header.
#' @return A character vector.
#' @noRd
.rm <- function(name, ...) {
  # Names of the parameters of the public function that called us; read before any error.
  params <- .param_names()
  res <- tryCatch(
    .Call(C_rm_call, name, list(...)),
    error = function(e) .input_error(name, params, conditionMessage(e), sys.call(-1L))
  )
  if (res$code != 0L) {
    kind <- res$kind
    msg <- paste0(
      name, ": ", kind,
      if (res$position > 0L) paste0(" (parameter ", res$position, ")") else "",
      if (nzchar(res$field)) paste0(", ", res$field) else "",
      if (nzchar(res$reason)) paste0(": ", res$reason) else ""
    )
    stop(.ricemath_condition(kind, msg, res$position, res$field, res$reason, sys.call(-1L)))
  }
  res$value
}

#' Build the condition of class `ricemath_error` (and a subclass named after the kind).
#' @noRd
.ricemath_condition <- function(kind, msg, position, field, reason, call) {
  structure(
    class = c(paste0("ricemath_", tolower(gsub("_", "", kind))), "ricemath_error", "error", "condition"),
    list(
      message = msg, call = call, kind = kind, position = position,
      field = field, reason = reason
    )
  )
}

#' Turn an error of the C layer into a `ricemath_error`.
#' A refused input carries its parameter position in the message ("ricemath-input:<n>:").
#' Any other error of the C layer is an invalid input with no known position.
#' @noRd
.input_error <- function(name, params, text, call) {
  m <- regmatches(text, regexec("^ricemath-input:([0-9]+): ?(.*)$", text))[[1L]]
  if (length(m) == 3L) {
    pos <- as.integer(m[[2L]])
    reason <- m[[3L]]
  } else {
    pos <- 0L
    reason <- text
  }
  field <- if (pos > 0L && pos <= length(params)) params[[pos]] else "a list element"
  msg <- paste0(
    name, ": invalid_input",
    if (pos > 0L) paste0(" (parameter ", pos, ")") else "",
    ", ", field, ": ", reason
  )
  stop(.ricemath_condition("invalid_input", msg, pos, field, reason, call))
}

#' Parameter names (without `...`) of the public function that called `.rm` or `.one`.
#' @noRd
.param_names <- function() {
  frames <- lapply(seq_len(sys.nframe()), sys.function)
  for (f in rev(frames)) {
    if (identical(f, .param_names) || identical(f, .rm) || identical(f, .one)) next
    return(setdiff(names(formals(f)), "..."))
  }
  character(0)
}

.one <- function(name, ...) .rm(name, ...)[[1L]]

.len <- function(x) length(x)

#' Version of the C library
#'
#' @return The version as a string.
#' @export
sequences_version <- function() .Call(C_rm_version)

# ---- Fibonacci and Lucas numbers ----

#' Fibonacci number
#' @param n Index, from 0.
#' @return The exact number, as a decimal string.
#' @export
fibonacci <- function(n) .one("fibonacci", n)

#' Lucas number
#' @param n Index, from 0.
#' @return The exact number, as a decimal string.
#' @export
lucas <- function(n) .one("lucas", n)

#' The first Fibonacci numbers
#' @param count How many numbers.
#' @return A character vector.
#' @export
fibonacci_into <- function(count) .rm("fibonacci_into", count)

#' Index of a Fibonacci number
#' @param x A whole number.
#' @return The index as an integer, or `NULL` when `x` is not a Fibonacci number.
#' @export
fibonacci_index <- function(x) {
  r <- .rm("fibonacci_index", x)
  if (r[[1L]] == "1") as.integer(r[[2L]]) else NULL
}

# ---- Counting numbers ----

#' Binomial coefficient
#' @param n,k Whole numbers.
#' @return The exact number, as a decimal string.
#' @export
binomial <- function(n, k) .one("binomial", n, k)

#' Catalan number
#' @param n Index, from 0.
#' @return The exact number, as a decimal string.
#' @export
catalan <- function(n) .one("catalan", n)

#' Bell number
#' @param n Index, from 0.
#' @return The exact number, as a decimal string.
#' @export
bell <- function(n) .one("bell", n)

#' Motzkin number
#' @param n Index, from 0.
#' @param wide `TRUE` (the default) checks the result in 128 bits; `FALSE` checks it in 64 bits.
#' @return The exact number, as a decimal string.
#' @export
motzkin <- function(n, wide = TRUE) .one(if (isTRUE(wide)) "motzkin_u128" else "motzkin", n)

#' Large Schroeder number
#' @inheritParams motzkin
#' @return The exact number, as a decimal string.
#' @export
schroeder_large <- function(n, wide = TRUE) {
  .one(if (isTRUE(wide)) "schroeder_large_u128" else "schroeder_large", n)
}

#' Small Schroeder number
#' @inheritParams motzkin
#' @return The exact number, as a decimal string.
#' @export
schroeder_small <- function(n, wide = TRUE) {
  .one(if (isTRUE(wide)) "schroeder_small_u128" else "schroeder_small", n)
}

#' Zigzag (Euler up/down) number
#' @inheritParams motzkin
#' @return The exact number, as a decimal string.
#' @export
zigzag <- function(n, wide = TRUE) .one(if (isTRUE(wide)) "zigzag_u128" else "zigzag", n)

#' Bernoulli number
#' @param n Index, from 0.
#' @return The exact fraction, as a decimal string `"numerator/denominator"`.
#' @export
bernoulli <- function(n) {
  r <- .rm("bernoulli", n)
  paste0(r[[1L]], "/", r[[2L]])
}

#' Genocchi number
#' @param n Index, from 0.
#' @return The exact number, as a decimal string.
#' @export
genocchi <- function(n) .one("genocchi", n)

#' Stirling number of the second kind
#' @param n,k Whole numbers.
#' @return The exact number, as a decimal string.
#' @export
stirling2 <- function(n, k) .one("stirling2", n, k)

#' Stirling number of the first kind (unsigned)
#' @param n,k Whole numbers.
#' @return The exact number, as a decimal string.
#' @export
stirling1 <- function(n, k) .one("stirling1", n, k)

# ---- Factorials and figurate numbers ----

#' Factorial
#' @param n A whole number.
#' @return The exact number, as a decimal string.
#' @export
factorial <- function(n) .one("factorial", n)

#' Double factorial
#' @param n A whole number.
#' @return The exact number, as a decimal string.
#' @export
double_factorial <- function(n) .one("double_factorial", n)

#' Subfactorial
#' @param n A whole number.
#' @return The exact number, as a decimal string.
#' @export
subfactorial <- function(n) .one("subfactorial", n)

#' Polygonal number
#' @param s Number of corners, 3 or more.
#' @param n Index.
#' @return The exact number, as a decimal string.
#' @export
polygonal <- function(s, n) .one("polygonal", s, n)

#' Pyramidal number
#' @param s Number of corners, 3 or more.
#' @param n Index.
#' @return The exact number, as a decimal string.
#' @export
pyramidal <- function(s, n) .one("pyramidal", s, n)

#' Index of a polygonal number
#' @param s Number of corners, 3 or more.
#' @param x A whole number.
#' @return The index as a decimal string, or `NULL` when `x` is not an `s`-gonal number.
#' @export
polygonal_index <- function(s, x) {
  r <- .rm("polygonal_index", s, x)
  if (r[[1L]] == "1") r[[2L]] else NULL
}

# ---- Partition numbers ----

#' The first partition numbers
#' @param count How many numbers.
#' @return A character vector.
#' @export
partitions_into <- function(count) .rm("partitions_into", count)

#' The first numbers of partitions into distinct parts
#' @param count How many numbers.
#' @return A character vector.
#' @export
distinct_partitions_into <- function(count) .rm("distinct_partitions_into", count)

# ---- Prime numbers ----

#' Test a number for primality
#' @param n A whole number.
#' @return `TRUE` or `FALSE`.
#' @export
is_prime <- function(n) .one("is_prime", n) == "1"

#' The next prime above a number
#' @param n A whole number.
#' @return The prime, as a decimal string.
#' @export
next_prime <- function(n) .one("next_prime", n)

#' The prime below a number
#' @param n A whole number.
#' @return The prime, as a decimal string.
#' @export
prev_prime <- function(n) .one("prev_prime", n)

#' The first primes
#' @param count How many primes.
#' @return A character vector.
#' @export
primes_into <- function(count) .rm("primes_into", count)

#' The n-th prime
#' @param n Position, from 1.
#' @return The prime, as a decimal string.
#' @export
nth_prime <- function(n) .one("nth_prime", n)

# ---- Divisors and multiplicative functions ----

#' Euler totient
#' @param n A positive whole number.
#' @return The count, as a decimal string.
#' @export
totient <- function(n) .one("totient", n)

#' Radical: the product of the different primes that divide n
#' @param n A positive whole number.
#' @return The radical, as a decimal string.
#' @export
radical <- function(n) .one("radical", n)

#' Moebius function
#' @param n A positive whole number.
#' @return -1, 0 or 1, as an integer.
#' @export
mobius <- function(n) as.integer(.one("mobius", n))

#' Number of divisors
#' @param n A positive whole number.
#' @return The count, as a decimal string.
#' @export
divisor_count <- function(n) .one("divisor_count", n)

#' Sum of powers of divisors
#' @param k The power.
#' @param n A positive whole number.
#' @return The sum, as a decimal string.
#' @export
divisor_sigma <- function(k, n) .one("divisor_sigma", k, n)

#' Number of distinct prime factors
#' @param n A positive whole number.
#' @return The count, as an integer.
#' @export
omega <- function(n) as.integer(.one("omega", n))

#' Number of prime factors with repeats
#' @param n A positive whole number.
#' @return The count, as an integer.
#' @export
big_omega <- function(n) as.integer(.one("big_omega", n))

# ---- Transforms of sequences ----

#' Binomial transform
#' @param a A vector of whole numbers (numbers up to 2^53, or decimal strings).
#' @return A character vector as long as `a`.
#' @export
binomial_transform <- function(a) .rm("binomial_transform", a, .len(a))

#' Inverse binomial transform
#' @param a A vector of whole numbers.
#' @return A character vector as long as `a`.
#' @export
inverse_binomial_transform <- function(a) .rm("inverse_binomial_transform", a, .len(a))

#' Moebius transform
#' @param a A vector of whole numbers.
#' @return A character vector as long as `a`.
#' @export
mobius_transform <- function(a) .rm("mobius_transform", a, .len(a))

#' Inverse Moebius transform
#' @param a A vector of whole numbers.
#' @return A character vector as long as `a`.
#' @export
inverse_mobius_transform <- function(a) .rm("inverse_mobius_transform", a, .len(a))

#' Euler transform
#' @param a A vector of whole numbers.
#' @return A character vector as long as `a`.
#' @export
euler_transform <- function(a) .rm("euler_transform", a, .len(a), .len(a))

#' Inverse Euler transform
#' @param b A vector of whole numbers.
#' @return A character vector as long as `b`.
#' @export
inverse_euler_transform <- function(b) .rm("inverse_euler_transform", b, .len(b), .len(b))

# ---- Recurrences ----

#' Shortest recurrence modulo a prime
#' @param seq Terms, each below `p`.
#' @param p A prime.
#' @return The coefficients as a character vector (empty when the rule has length 0).
#' @export
berlekamp_massey <- function(seq, p) {
  n <- .len(seq)
  r <- .rm("berlekamp_massey", seq, p, n, 2L * n + 2L)
  r[-1L]
}

#' Guess a recurrence with whole-number coefficients
#' @param seq Terms, whole numbers.
#' @return The coefficients as a character vector, or `NULL` when no rule is found.
#' @export
guess_linear_recurrence <- function(seq) {
  n <- .len(seq)
  r <- .rm("guess_linear_recurrence", seq, n, 5L * n + 2L)
  if (r[[1L]] == "1") r[-(1:2)] else NULL
}

#' The n-th term of a linear recurrence
#' @param coeffs Coefficients, the one for the previous term first.
#' @param init The first terms, as many as `coeffs`.
#' @param n Index, from 0.
#' @return The exact term, as a decimal string.
#' @export
linear_recurrence_nth <- function(coeffs, init, n) {
  .one("linear_recurrence_nth", coeffs, init, n, max(.len(coeffs), 1L))
}

#' The n-th term of a linear recurrence modulo a number
#' @param coeffs Coefficients, each below `p`.
#' @param init The first terms, as many as `coeffs`.
#' @param n Index, from 0.
#' @param p The modulus, 2 or more.
#' @return The term, as a decimal string.
#' @export
linear_recurrence_nth_mod <- function(coeffs, init, n, p) {
  .one("linear_recurrence_nth_mod", coeffs, init, n, p, 4L * max(.len(coeffs), 1L))
}
