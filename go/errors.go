package sequences

import "errors"

// ErrInvalidInput identifies arguments outside a function's domain.
var ErrInvalidInput = errors.New("invalid input")

// ErrOverflow identifies a result or specified intermediate that does not fit.
var ErrOverflow = errors.New("overflow")

// ErrNoValue identifies arguments for which a function has no value.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes an invalid argument or a short buffer.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// OverflowError describes an exact value that does not fit its output type.
type OverflowError struct{ Reason string }

func (e *OverflowError) Error() string { return "overflow: " + e.Reason }

// Is reports whether target is ErrOverflow.
func (e *OverflowError) Is(target error) bool { return target == ErrOverflow }

// NoValueError describes arguments for which no value exists.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
