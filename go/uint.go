package sequences

// Uint is the sealed set of dimensionless unsigned output types U64 and U128.
// Conversions preserve v exactly; FromU128 returns false when v exceeds the
// destination range. Sequence functions report that failure as ErrOverflow.
type Uint[T any] interface {
	U64 | U128
	// FromU128 returns v in units of one, or zero and false if v does not fit.
	FromU128(v U128) (T, bool)
	// ToU128 returns the same dimensionless integer exactly, without error.
	ToU128() U128
}

// U64 is a dimensionless integer in [0, 2^64 - 1]. Converting a larger value
// fails; sequence functions report ErrOverflow for such a result.
type U64 uint64

// U128 is the dimensionless integer Hi * 2^64 + Lo, in [0, 2^128 - 1].
// Every pair of words is valid; conversion to U128 cannot overflow.
type U128 struct {
	// Hi is the coefficient of 2^64, in units of one, with no invalid values.
	Hi uint64
	// Lo is the coefficient of 1, in units of one, with no invalid values.
	Lo uint64
}

// FromU128 returns v as a dimensionless U64 when v.Hi is zero.
// Otherwise it returns zero and false, indicating an overflow of 64 bits.
func (U64) FromU128(v U128) (U64, bool) {
	if v.Hi != 0 {
		return 0, false
	}
	return U64(v.Lo), true
}

// ToU128 returns the same dimensionless value with Hi = 0, without error.
func (v U64) ToU128() U128 {
	return U128{Lo: uint64(v)}
}

// FromU128 returns v unchanged in units of one, and true; no error is possible.
func (U128) FromU128(v U128) (U128, bool) {
	return v, true
}

// ToU128 returns v unchanged in units of one, without error.
func (v U128) ToU128() U128 {
	return v
}

// fit converts v to T, preserving the caller's overflow reason.
func fit[T Uint[T]](v U128, reason string) (T, error) {
	var zero T
	if value, ok := zero.FromU128(v); ok {
		return value, nil
	}
	return zero, &OverflowError{Reason: reason}
}

// checkLen refuses a buffer name shorter than need, before any computation.
func checkLen(name string, length, need int) error {
	if length < need {
		return &InvalidInputError{Name: name, Reason: "buffer too short"}
	}
	return nil
}
