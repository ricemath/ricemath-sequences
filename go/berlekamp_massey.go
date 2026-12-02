package sequences

// BerlekampMassey finds a shortest recurrence a_n = sum c_j*a_(n-j) over GF(p).
// Terms and coefficients are dimensionless residues. It returns length L and
// writes coefficients to out[:L]; they are unique when 2*L <= len(seq).
// ErrInvalidInput checks p prime, seq elements below p, out length >= len(seq),
// then work length >= 2*len(seq)+2, in that order, with those argument names.
// Empty and zero sequences return L = 0; even empty input needs two work entries.
func BerlekampMassey(seq []uint64, p uint64, out, work []uint64) (int, error) {
	if !isPrime(p) {
		return 0, &InvalidInputError{Name: "p", Reason: "must be prime"}
	}
	for _, v := range seq {
		if v >= p {
			return 0, &InvalidInputError{Name: "seq", Reason: "elements must be below p"}
		}
	}
	size := len(seq)
	if err := checkLen("out", len(out), size); err != nil {
		return 0, err
	}
	if size > int(^uint(0)>>1)/2-1 {
		return 0, &InvalidInputError{Name: "work", Reason: "required length is too large"}
	}
	if err := checkLen("work", len(work), 2*size+2); err != nil {
		return 0, err
	}
	previous, saved := work[:size+1], work[size+1:]
	clear(previous)
	previous[0] = 1
	clear(out)
	length, shift, last := 0, 1, uint64(1)
	for n, v := range seq {
		discrepancy := v
		for j, c := range out[:length] {
			discrepancy = subMod(discrepancy, subMod(0, mulMod(c, seq[n-j-1], p), p), p)
		}
		if discrepancy == 0 {
			shift++
			continue
		}
		factor := mulMod(discrepancy, powMod(last, p-2, p), p)
		saved[0] = 1
		copy(saved[1:], out[:size])
		bmUpdate(out[:size], previous, shift, factor, p)
		if length <= n/2 {
			length = n + 1 - length
			copy(previous, saved)
			last, shift = discrepancy, 1
		} else {
			shift++
		}
	}
	for j := range out[:length] {
		out[j] = subMod(0, out[j], p)
	}
	return length, nil
}

func bmUpdate(out, previous []uint64, shift int, factor, p uint64) {
	for j := range out {
		if i := j + 1 - shift; i >= 0 && i < len(previous) {
			out[j] = subMod(out[j], mulMod(factor, previous[i], p), p)
		}
	}
}

// Both operands are residues; subtraction cannot overflow near the word limit.
func subMod(a, b, p uint64) uint64 {
	if a >= b {
		return a - b
	}
	return p - (b - a)
}
