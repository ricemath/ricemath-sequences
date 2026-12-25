package sequences

import "math"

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

const (
	sieveSegment = 16384 // odd candidates per segment: 32,768 integers
	sieveBase    = 4096  // base flags cover odd divisors through 8193
)

// primeSieve lists odd primes by segments, without allocation after creation.
type primeSieve struct {
	base    [sieveBase]bool
	segment [sieveSegment]bool
	low     uint64
	nextLow uint64
	more    bool
	cursor  uint64
}

func newPrimeSieve() *primeSieve {
	s := &primeSieve{low: 3, nextLow: 3, more: true, cursor: sieveSegment}
	for i := range s.base {
		s.base[i] = true
	}
	for i := 0; i < sieveBase; i++ {
		p := 2*i + 3
		if p*p > 2*sieveBase+1 {
			break
		}
		if s.base[i] {
			for j := (p*p - 3) / 2; j < sieveBase; j += p {
				s.base[j] = false
			}
		}
	}
	return s
}

func (s *primeSieve) refill() bool {
	if !s.more {
		return false
	}
	s.low = s.nextLow
	high := s.low + 32766
	if high < s.low {
		high = ^uint64(0)
	}
	s.more = high <= ^uint64(0)-2
	s.nextLow = high + 2
	length := (high-s.low)/2 + 1
	for i := uint64(0); i < sieveSegment; i++ {
		s.segment[i] = i < length
	}
	for p := uint64(3); p <= high/p; p += 2 {
		idx := (p - 3) / 2
		prime := false
		if idx < sieveBase {
			prime = s.base[idx]
		} else {
			prime = isPrime(p)
		}
		if prime {
			s.strike(p, high)
		}
	}
	s.cursor = 0
	return true
}

func (s *primeSieve) strike(p, high uint64) {
	first := p * p
	d := uint64(0)
	if r := s.low % p; r != 0 {
		d = p - r
	}
	if s.low+d < s.low {
		return
	}
	if s.low+d > first {
		first = s.low + d
	}
	if first%2 == 0 {
		if first+p < first {
			return
		}
		first += p
	}
	if first > high {
		return
	}
	for i := (first - s.low) / 2; i < sieveSegment; i += p {
		s.segment[i] = false
	}
}

func (s *primeSieve) next() (uint64, bool) {
	for {
		if s.cursor == sieveSegment && !s.refill() {
			return 0, false
		}
		i := s.cursor
		s.cursor++
		if s.segment[i] {
			return s.low + 2*i, true
		}
	}
}

// primeWalk visits two, then odd primes, until yield returns false or uint64 ends.
func primeWalk(yield func(uint64) bool) {
	if !yield(2) {
		return
	}
	s := newPrimeSieve()
	for {
		p, ok := s.next()
		if !ok || !yield(p) {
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

// PrimeCountWorkLen returns the count of work entries (not bytes) that PrimeCount needs for x:
// 2 (floor(sqrt(x)) + 1).
func PrimeCountWorkLen(x uint64) int { return 2 * (sqrtWidth(x)) }

// sqrtWidth returns floor(sqrt(x)) + 1 as an int.
func sqrtWidth(x uint64) int { return int(min(isqrt(U128{Lo: x}).Lo, math.MaxInt-1)) + 1 }

// PrimeCount returns the dimensionless count of primes up to x. work is caller memory with at
// least PrimeCountWorkLen(x) entries, overwritten. A short work gives ErrInvalidInput named work.
func PrimeCount(x uint64, work []uint64) (uint64, error) {
	if x < 2 {
		return 0, nil
	}
	r := isqrt(U128{Lo: x}).Lo
	width := sqrtWidth(x)
	if err := checkLen("work", len(work), 2*width); err != nil {
		return 0, err
	}
	lo, hi := work[:width], work[width:2*width]
	for v := range lo {
		lo[v] = uint64(max(v-1, 0))
	}
	for i := range hi {
		if i == 0 {
			hi[i] = 0
			continue
		}
		hi[i] = x/uint64(i) - 1
	}
	for p := uint64(2); p <= r; p++ {
		sp := lo[p-1]
		if lo[p] == sp {
			continue
		}
		p2 := p * p
		for i := uint64(1); i <= min(r, x/p2); i++ {
			ip := i * p
			var below uint64
			if ip <= r {
				below = hi[ip]
			} else {
				below = lo[x/ip]
			}
			hi[i] -= below - sp
		}
		for v := r; v >= p2; v-- {
			lo[v] -= lo[v/p] - sp
		}
	}
	return hi[1], nil
}
