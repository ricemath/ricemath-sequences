library(ricemathsequences, lib.loc = "rlib-scratch")
r <- tryCatch(fibonacci(-1), ricemath_error = function(e) conditionMessage(e)); print(r)
for (x in list(-1, 1.5, NA, "abc", c(1, 2), NA_integer_)) {
  e <- tryCatch(fibonacci(x), error = function(e) e)
  print(c(class(e)[1], e$field, e$position))
}
e <- tryCatch(binomial(c(1,2), 3), error = function(e) e); print(c(class(e)[1], conditionMessage(e)))
print(binomial(12, 5)); print(is_prime(97)); print(primes_into(5))
print(tryCatch(motzkin(-1), ricemath_error=function(e) e$field))
