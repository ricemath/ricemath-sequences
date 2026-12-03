package sequences

// IsPrime returns whether dimensionless n has exactly two positive divisors.
// Every uint64 is accepted; integers below two give false. No errors occur.
func IsPrime(n uint64) bool { return isPrime(n) }

// NextPrime returns the smallest dimensionless prime p > n.
// ErrOverflow means no greater prime fits uint64; increment is checked first.
func NextPrime(n uint64) (uint64, error) {
	for {
		if n == ^uint64(0) {
			return 0, &OverflowError{Reason: "no greater prime fits u64"}
		}
		n++
		if IsPrime(n) {
			return n, nil
		}
	}
}

// PrevPrime returns the largest dimensionless prime p < n.
// ErrNoValue means n <= 2, so there is no preceding prime.
func PrevPrime(n uint64) (uint64, error) {
	if n <= 2 {
		return 0, &NoValueError{Reason: "no prime below n"}
	}
	for {
		n--
		if IsPrime(n) {
			return n, nil
		}
	}
}

// primeWalk visits two, then odd primes, until yield returns false or uint64 ends.
func primeWalk(yield func(uint64) bool) {
	if !yield(2) {
		return
	}
	for n := uint64(3); ; n += 2 {
		if IsPrime(n) && !yield(n) {
			return
		}
		if n == ^uint64(0) {
			return
		}
	}
}

// PrimesInto writes dimensionless p_1 through p_len(out), with p_1 = 2.
// An empty output succeeds. There are no input errors or arithmetic errors.
func PrimesInto(out []uint64) {
	if len(out) == 0 {
		return
	}
	index := 0
	primeWalk(func(p uint64) bool { out[index] = p; index++; return index < len(out) })
}

// NthPrime returns dimensionless p_n, indexed from p_1 = 2.
// Zero n gives ErrInvalidInput named n. Exhausting uint64 gives ErrOverflow.
func NthPrime(n uint32) (uint64, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "prime indices start at 1"}
	}
	var count uint32
	var result uint64
	primeWalk(func(p uint64) bool {
		count++
		if count == n {
			result = p
			return false
		}
		return true
	})
	if result == 0 {
		return 0, &OverflowError{Reason: "the requested prime does not fit u64"}
	}
	return result, nil
}
