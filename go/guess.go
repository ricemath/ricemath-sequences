package sequences

import "math/big"

const (
	guessP1     uint64 = (1 << 61) - 1
	guessP2     uint64 = (1 << 31) - 1
	guessReason        = "recurrence check product or partial sum does not fit i128"
)

// GuessLinearRecurrence infers dimensionless integers c_j with a_i = sum c_j*a_(i-j).
// It returns *L and writes out[:L] when 2*L <= len(seq) and the checked exact recurrence holds.
// It uses Berlekamp-Massey modulo 2^61-1 and 2^31-1, followed by a symmetric CRT lift.
// A nil length means no verified integer recurrence; empty and zero sequences return *L=0.
// ErrInvalidInput checks out length >= len(seq), then work length >= 5*len(seq)+2.
// ErrOverflow marks the first product or ascending partial sum outside signed 128 bits.
// seq and out hold i128 values as big.Int. Input and output storage must be disjoint.
func GuessLinearRecurrence(seq, out []big.Int, work []uint64) (*int, error) {
	size := len(seq)
	if err := checkLen("out", len(out), size); err != nil {
		return nil, err
	}
	if size > (int(^uint(0)>>1)-2)/5 {
		return nil, &InvalidInputError{Name: "work", Reason: "required length is too large"}
	}
	if err := checkLen("work", len(work), 5*size+2); err != nil {
		return nil, err
	}
	reduced, coeffs := work[:size], work[size:2*size]
	scratch, saved := work[2*size:4*size+2], work[4*size+2:5*size+2]
	guessReduce(seq, guessP1, reduced)
	length, err := BerlekampMassey(reduced, guessP1, coeffs, scratch)
	if err != nil {
		return nil, err
	}
	if length > size/2 {
		return nil, nil
	}
	copy(saved[:length], coeffs[:length])
	guessReduce(seq, guessP2, reduced)
	other, err := BerlekampMassey(reduced, guessP2, coeffs, scratch)
	if err != nil {
		return nil, err
	}
	if other != length {
		return nil, nil
	}
	inverse := powMod(guessP1%guessP2, guessP2-2, guessP2)
	for i := 0; i < length; i++ {
		out[i].Set(guessLift(saved[i], coeffs[i], inverse))
	}
	found, err := guessVerify(seq, out[:length])
	if err != nil || !found {
		return nil, err
	}
	return &length, nil
}

func guessReduce(seq []big.Int, prime uint64, reduced []uint64) {
	modulus := new(big.Int).SetUint64(prime)
	for i := range reduced {
		if i >= len(seq) {
			break
		}
		reduced[i] = new(big.Int).Mod(&seq[i], modulus).Uint64()
	}
}

func guessLift(r1, r2, inverse uint64) *big.Int {
	difference := subMod(r2, r1%guessP2, guessP2)
	modulus := new(big.Int).Mul(new(big.Int).SetUint64(guessP1), new(big.Int).SetUint64(guessP2))
	value := new(big.Int).Mul(new(big.Int).SetUint64(guessP1), new(big.Int).SetUint64(mulMod(difference, inverse, guessP2)))
	value.Add(value, new(big.Int).SetUint64(r1))
	if value.Cmp(new(big.Int).Quo(modulus, big.NewInt(2))) > 0 {
		value.Sub(value, modulus)
	}
	return value
}

func guessVerify(seq, coeffs []big.Int) (bool, error) {
	for i := len(coeffs); i < len(seq); i++ {
		sum := new(big.Int)
		for j := range coeffs {
			if err := recurrenceAccumulate(sum, &coeffs[j], &seq[i-j-1], guessReason); err != nil {
				return false, err
			}
		}
		if sum.Cmp(&seq[i]) != 0 {
			return false, nil
		}
	}
	return true, nil
}
