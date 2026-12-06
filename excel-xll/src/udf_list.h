/* One line for each UDF: X(name, NAME, shape, type text, argument names, help).
 * C export rm_sequences_<name>, Excel name SEQUENCES.<NAME>. Names and help
 * texts equal the ones of the Office.js add-in. */
X(totient, TOTIENT, N_U64, "QB$", "n",
  "Count the integers from 1 through n that are coprime to n. Result: integer count.")
X(mobius, MOBIUS, N_I8, "QB$", "n",
  "Zero for a square factor, otherwise the sign of the prime factor parity. Result: -1, 0 or 1.")
X(divisor_count, DIVISOR_COUNT, N_U64, "QB$", "n",
  "Count the positive divisors of n. Result: integer count.")
X(divisor_sigma, DIVISOR_SIGMA, KN_U64, "QBB$", "k,n",
  "Sum the k-th powers of the positive divisors of n. k: dimensionless exponent. Result: integer sum.")
