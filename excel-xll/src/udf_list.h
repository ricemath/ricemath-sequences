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
X(omega, OMEGA, N_U32, "QB$", "n",
  "Count the distinct prime factors of n. Result: integer count.")
X(big_omega, BIG_OMEGA, N_U32, "QB$", "n",
  "Count the prime factors of n with multiplicity. Result: integer count.")
X(berlekamp_massey, BERLEKAMP_MASSEY, BM, "QQBBB$", "seq,p,out,work",
  "Shortest linear recurrence of seq modulo prime p. out, work: buffer lengths in cells. Result: row of coefficients.")
X(binomial, BINOMIAL, NN_U64, "QBB$", "n,k",
  "Binomial coefficient: ways to choose k of n. Result: integer count.")
X(catalan, CATALAN, N32_U64, "QB$", "n",
  "Catalan number of index n. Result: integer count.")
X(bell, BELL, N32_U64, "QB$", "n",
  "Bell number of index n: set partitions of n items. Result: integer count.")
X(motzkin, MOTZKIN, N32_U64, "QB$", "n",
  "Motzkin number of index n: paths and chord diagrams counted by M(n). Result: integer count.")
X(schroeder_large, SCHROEDER_LARGE, N32_U64, "QB$", "n",
  "Large Schroeder number of index n: lattice paths with diagonal steps. Result: integer count.")
X(schroeder_small, SCHROEDER_SMALL, N32_U64, "QB$", "n",
  "Small Schroeder number of index n: half of the large Schroeder number. Result: integer count.")
X(stirling2, STIRLING2, KK_U64, "QBB$", "n,k",
  "Stirling number of the second kind: partitions of n items into k blocks. Result: integer count.")
X(stirling1, STIRLING1, KK_U64, "QBB$", "n,k",
  "Unsigned Stirling number of the first kind: permutations of n items with k cycles. Result: integer count.")
X(factorial, FACTORIAL, N32_U64, "QB$", "n",
  "Product of the integers 1 through n. Result: integer.")
X(double_factorial, DOUBLE_FACTORIAL, N32_U64, "QB$", "n",
  "Product of n, n-2, n-4 and so on down to 1 or 2. Result: integer.")
X(subfactorial, SUBFACTORIAL, N32_U64, "QB$", "n",
  "Derangements of n items. Result: integer count.")
X(polygonal, POLYGONAL, KN_U64, "QBB$", "s,n",
  "The n-th s-gonal number. s: number of polygon sides. Result: integer.")
X(pyramidal, PYRAMIDAL, KN_U64, "QBB$", "s,n",
  "The n-th s-gonal pyramidal number. s: number of polygon sides. Result: integer.")
X(polygonal_index, POLYGONAL_INDEX, KN_FOUND, "QBB$", "s,x",
  "Index n for which the n-th s-gonal number equals x; #NUM! when none. s: number of polygon sides. Result: integer index.")
X(euler_transform, EULER_TRANSFORM, AOW_I128, "QQBB$", "a,out,work",
  "Euler transform of the integer row a. out, work: buffer lengths in cells. Result: row of integers.")
X(inverse_euler_transform, INVERSE_EULER_TRANSFORM, AOW_I128, "QQBB$", "b,out,work",
  "Inverse Euler transform of the integer row b. out, work: buffer lengths in cells. Result: row of integers.")
X(fibonacci, FIBONACCI, N32_U64, "QB$", "n",
  "The n-th Fibonacci number. Result: integer.")
X(lucas, LUCAS, N32_U64, "QB$", "n",
  "The n-th Lucas number. Result: integer.")
X(fibonacci_into, FIBONACCI_INTO, OUT_U64, "QB$", "out",
  "The first out Fibonacci numbers. out: count of cells. Result: row of integers.")
X(fibonacci_index, FIBONACCI_INDEX, N128_FOUND, "QB$", "x",
  "Index n for which the n-th Fibonacci number equals x; #NUM! when none. Result: integer index.")
X(guess_linear_recurrence, GUESS_LINEAR_RECURRENCE, GUESS, "QQBB$", "seq,out,work",
  "Guess a linear recurrence with integer coefficients; #NUM! when none. out, work: buffer lengths in cells. Result: row of coefficients.")
X(linear_recurrence_nth, LINEAR_RECURRENCE_NTH, LRN, "QQQBB$", "coeffs,init,n,work",
  "Term n of the linear recurrence with coefficients coeffs and start values init. work: buffer length in cells. Result: integer.")
X(linear_recurrence_nth_mod, LINEAR_RECURRENCE_NTH_MOD, LRNM, "QQQBBB$", "coeffs,init,n,p,work",
  "Term n of a linear recurrence modulo p. p: modulus. work: buffer length in cells. Result: integer below p.")
X(partitions_into, PARTITIONS_INTO, OUT_U64, "QB$", "out",
  "The first out partition numbers. out: count of cells. Result: row of integers.")
X(distinct_partitions_into, DISTINCT_PARTITIONS_INTO, OUT_U64, "QB$", "out",
  "The first out counts of partitions into distinct parts. out: count of cells. Result: row of integers.")
X(is_prime, IS_PRIME, N_BOOL, "QB$", "n",
  "One when n is prime, otherwise zero. Result: 0 or 1.")
X(next_prime, NEXT_PRIME, N_U64, "QB$", "n",
  "Smallest prime above n. Result: integer.")
X(prev_prime, PREV_PRIME, N_U64, "QB$", "n",
  "Largest prime below n. Result: integer.")
X(primes_into, PRIMES_INTO, OUT_U64, "QB$", "out",
  "The first out primes. out: count of cells. Result: row of integers.")
X(nth_prime, NTH_PRIME, N32_U64, "QB$", "n",
  "The n-th prime, counted from 1. Result: integer.")
X(binomial_transform, BINOMIAL_TRANSFORM, AO_I128, "QQB$", "a,out",
  "Binomial transform of the integer row a. out: length of the result in cells. Result: row of integers.")
X(inverse_binomial_transform, INVERSE_BINOMIAL_TRANSFORM, AO_I128, "QQB$", "a,out",
  "Inverse binomial transform of the integer row a. out: length of the result in cells. Result: row of integers.")
X(mobius_transform, MOBIUS_TRANSFORM, AO_I128, "QQB$", "a,out",
  "Mobius transform of the integer row a. out: length of the result in cells. Result: row of integers.")
X(inverse_mobius_transform, INVERSE_MOBIUS_TRANSFORM, AO_I128, "QQB$", "a,out",
  "Inverse Mobius transform of the integer row a. out: length of the result in cells. Result: row of integers.")
X(radical, RADICAL, N_U64, "QB$", "n",
  "Product of the distinct prime factors of n. Result: integer.")
X(abc_quality, ABC_QUALITY, ABC, "QBBB$", "a,b,c",
  "ABC quality of coprime positive integers a+b=c. Result: dimensionless number.")
X(zigzag, ZIGZAG, ZIGZAG, "QBB$", "n,work",
  "Euler zigzag number of index n. work: scratch length from 0 through 128. Result: integer count.")
X(zigzag_work_len, ZIGZAG_WORK_LEN, ZIGZAG_LEN, "QB$", "n",
  "Required scratch length for the zigzag number of index n. Result: integer length.")
X(prime_count, PRIME_COUNT, PRIME_COUNT, "QBB$", "x,work",
  "Count primes at most x. work: scratch length from 0 through 128. Result: integer count.")
X(prime_count_work_len, PRIME_COUNT_WORK_LEN, PRIME_COUNT_LEN, "QB$", "x",
  "Required scratch length for counting primes at most x. Result: integer length.")
X(version, VERSION, VERSION, "Q$", "",
  "Version of the linked sequences C library. Result: text.")
