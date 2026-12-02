package sequences

import "math/big"

const eulerReason = "Euler transform intermediate does not fit i128"

// Each checked step accepts exactly [-2^127, 2^127-1], including the negative endpoint.
func eulerCheck(n *big.Int) error {
	if n.BitLen() <= 127 || n.Sign() < 0 && n.BitLen() == 128 && n.TrailingZeroBits() == 127 {
		return nil
	}
	return &OverflowError{Reason: eulerReason}
}

func eulerMu(n int) int {
	sign := 1
	for p := 2; p <= n/p; p++ {
		if n%p == 0 {
			n /= p
			sign = -sign
			if n%p == 0 {
				return 0
			}
		}
	}
	if n > 1 {
		return -sign
	}
	return sign
}

func eulerBuffers(length int, out, work []big.Int) error {
	if err := checkLen("out", len(out), length); err != nil {
		return err
	}
	return checkLen("work", len(work), length)
}

// EulerTransform writes dimensionless b_n defined by 1+sum b_n*x^n = product (1-x^k)^(-a_k).
// All slices start at index 1. ErrInvalidInput checks out length then work length.
// ErrOverflow marks the first product or sum outside signed 128 bits, in ascending index order.
// Entries past len(a) stay unchanged; input and output storage must be disjoint.
func EulerTransform(a, out, work []big.Int) error {
	if err := eulerBuffers(len(a), out, work); err != nil {
		return err
	}
	for k := 1; k <= len(a); k++ {
		sum := new(big.Int)
		for d := 1; d <= k; d++ {
			if k%d == 0 {
				product := new(big.Int).Mul(big.NewInt(int64(d)), &a[d-1])
				if err := eulerCheck(product); err != nil {
					return err
				}
				sum.Add(sum, product)
				if err := eulerCheck(sum); err != nil {
					return err
				}
			}
		}
		work[k-1].Set(sum)
	}
	for n := 1; n <= len(a); n++ {
		sum := new(big.Int).Set(&work[n-1])
		for k := 1; k < n; k++ {
			product := new(big.Int).Mul(&work[k-1], &out[n-k-1])
			if err := eulerCheck(product); err != nil {
				return err
			}
			sum.Add(sum, product)
			if err := eulerCheck(sum); err != nil {
				return err
			}
		}
		out[n-1].Quo(sum, big.NewInt(int64(n)))
	}
	return nil
}

// InverseEulerTransform recovers dimensionless exponents a_n from the Euler series b_n.
// It computes c_n=n*b_n-sum c_k*b_(n-k), then a_n=sum_{d|n} mu(n/d)*c_d/n.
// All slices start at index 1. ErrInvalidInput checks out length then work length.
// ErrOverflow marks the first product, subtraction, negation or sum outside signed 128 bits.
// Entries past len(b) stay unchanged; input and output storage must be disjoint.
func InverseEulerTransform(b, out, work []big.Int) error {
	if err := eulerBuffers(len(b), out, work); err != nil {
		return err
	}
	for n := 1; n <= len(b); n++ {
		sum := new(big.Int).Mul(big.NewInt(int64(n)), &b[n-1])
		if err := eulerCheck(sum); err != nil {
			return err
		}
		for k := 1; k < n; k++ {
			product := new(big.Int).Mul(&work[k-1], &b[n-k-1])
			if err := eulerCheck(product); err != nil {
				return err
			}
			sum.Sub(sum, product)
			if err := eulerCheck(sum); err != nil {
				return err
			}
		}
		work[n-1].Set(sum)
	}
	for n := 1; n <= len(b); n++ {
		sum := new(big.Int)
		for d := 1; d <= n; d++ {
			if n%d != 0 {
				continue
			}
			sign := eulerMu(n / d)
			if sign == 0 {
				continue
			}
			term := new(big.Int).Set(&work[d-1])
			if sign < 0 {
				term.Neg(term)
				if err := eulerCheck(term); err != nil {
					return err
				}
			}
			sum.Add(sum, term)
			if err := eulerCheck(sum); err != nil {
				return err
			}
		}
		out[n-1].Quo(sum, big.NewInt(int64(n)))
	}
	return nil
}
