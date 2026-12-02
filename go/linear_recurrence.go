package sequences

import "math/big"

const recurrenceReason = "a product or a partial sum does not fit i128"

// Check every product before every partial sum, preserving the Rust operation order.
func recurrenceAccumulate(sum, a, b *big.Int, reason string) error {
	product := new(big.Int).Mul(a, b)
	if err := eulerCheck(product); err != nil {
		return &OverflowError{Reason: reason}
	}
	sum.Add(sum, product)
	if err := eulerCheck(sum); err != nil {
		return &OverflowError{Reason: reason}
	}
	return nil
}

func recurrenceStep(coeffs, window []big.Int, start int) (*big.Int, error) {
	if len(coeffs) == 0 {
		return nil, &InvalidInputError{Name: "coeffs", Reason: "empty"}
	}
	total := new(big.Int)
	order := len(coeffs)
	for j := range coeffs {
		index := (start + order - j - 1) % order
		if err := recurrenceAccumulate(total, &coeffs[j], &window[index], recurrenceReason); err != nil {
			return nil, err
		}
	}
	return total, nil
}

// LinearRecurrenceNth returns dimensionless a_n for a_i = sum coeffs[j-1]*a_(i-j).
// Values are exact signed 128-bit integers, represented by big.Int; n is a zero-based index.
// ErrInvalidInput checks nonempty coeffs, equal init length, then work length >= len(coeffs).
// ErrOverflow marks the first product or ascending partial sum outside i128, before cancellation.
// Input and scratch slices must be disjoint. Entries beyond len(coeffs) in work stay unchanged.
func LinearRecurrenceNth(coeffs, init []big.Int, n uint64, work []big.Int) (*big.Int, error) {
	order := len(coeffs)
	if order == 0 {
		return nil, &InvalidInputError{Name: "coeffs", Reason: "empty"}
	}
	if len(init) != order {
		return nil, &InvalidInputError{Name: "init", Reason: "length differs from the coefficients"}
	}
	if err := checkLen("work", len(work), order); err != nil {
		return nil, err
	}
	if n < uint64(order) {
		return new(big.Int).Set(&init[n]), nil
	}
	for i := range init {
		work[i].Set(&init[i])
	}
	start := 0
	for index := uint64(order); ; index++ {
		next, err := recurrenceStep(coeffs, work, start)
		if err != nil {
			return nil, err
		}
		work[start].Set(next)
		start++
		if start == order {
			start = 0
		}
		if index == n {
			return next, nil
		}
	}
}

// Reduced operands allow addition without overflowing even when p is near 2^64.
func recurrenceAddMod(a, b, p uint64) uint64 {
	a %= p
	b %= p
	if a >= p-b {
		return a - (p - b)
	}
	return a + b
}

func recurrenceMulReduce(work, coeffs []uint64, p uint64, left, right, dest int) {
	order := len(coeffs)
	prod := work[2*order : 4*order]
	clear(prod)
	for i := 0; i < order; i++ {
		x := work[left+i]
		for j := 0; j < order; j++ {
			prod[i+j] = recurrenceAddMod(prod[i+j], mulMod(x, work[right+j], p), p)
		}
	}
	for degree := 2*order - 2; degree >= order; degree-- {
		term := prod[degree]
		if term != 0 {
			for j, c := range coeffs {
				prod[degree-j-1] = recurrenceAddMod(prod[degree-j-1], mulMod(term, c, p), p)
			}
		}
	}
	copy(work[dest:dest+order], prod[:order])
}

func recurrenceResiduesBelow(a []uint64, p uint64) bool {
	for _, v := range a {
		if v >= p {
			return false
		}
	}
	return true
}

// LinearRecurrenceNthMod returns dimensionless a_n mod p for a_i = sum coeffs[j-1]*a_(i-j).
// It computes x^n modulo the characteristic polynomial in O(len(coeffs)^2 log(n+1)) steps.
// ErrInvalidInput checks p >= 2 (composite moduli allowed), nonempty coeffs with residues < p,
// init of equal length with residues < p, then work length >= 4*len(coeffs), in that order.
// Products and sums reduce exactly; no overflow error occurs. Input and scratch must be disjoint.
func LinearRecurrenceNthMod(coeffs, init []uint64, n, p uint64, work []uint64) (uint64, error) {
	if p < 2 {
		return 0, &InvalidInputError{Name: "p", Reason: "below 2"}
	}
	order := len(coeffs)
	if order == 0 || !recurrenceResiduesBelow(coeffs, p) {
		return 0, &InvalidInputError{Name: "coeffs", Reason: "empty or not below the modulus"}
	}
	if len(init) != order || !recurrenceResiduesBelow(init, p) {
		return 0, &InvalidInputError{Name: "init", Reason: "length differs from the coefficients or not below the modulus"}
	}
	if order > int(^uint(0)>>1)/4 {
		return 0, &InvalidInputError{Name: "work", Reason: "buffer too short"}
	}
	if err := checkLen("work", len(work), 4*order); err != nil {
		return 0, err
	}
	clear(work[:2*order])
	work[0] = 1
	base := work[order : 2*order]
	if len(base) == 1 {
		base[0] = coeffs[0]
	} else if len(base) > 1 {
		base[1] = 1
	}
	for exponent := n; exponent > 0; exponent >>= 1 {
		if exponent&1 == 1 {
			recurrenceMulReduce(work, coeffs, p, 0, order, 0)
		}
		recurrenceMulReduce(work, coeffs, p, order, order, order)
	}
	total := uint64(0)
	for i, v := range init {
		total = recurrenceAddMod(total, mulMod(work[i], v, p), p)
	}
	return total, nil
}
