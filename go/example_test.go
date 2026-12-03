// Executable examples use the first successful fixture rows and first Lucas overflow.
package sequences_test

import (
	"errors"
	"fmt"
	"math/big"

	sequences "github.com/ricemath/ricemath-sequences-rust/go"
)

func ExampleTotient() {
	// docs:start
	value, err := sequences.Totient(1)
	fmt.Printf("totient: %d (error: %v)\n", value, err)
	// docs:end

	// Output:
	// totient: 1 (error: <nil>)
}

func ExampleBerlekampMassey() {
	out := make([]uint64, 0)
	work := make([]uint64, 2)
	order, err := sequences.BerlekampMassey(nil, 1000000007, out, work)
	fmt.Printf("order: %d, coefficients: %v (error: %v)\n", order, out[:order], err)
	// Output:
	// order: 0, coefficients: [] (error: <nil>)
}

func ExampleFactorial() {
	value, err := sequences.Factorial[sequences.U64](0)
	fmt.Printf("factorial: %d (error: %v)\n", value, err)
	// Output:
	// factorial: 1 (error: <nil>)
}

func ExampleGuessLinearRecurrence() {
	values := []int64{0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181}
	seq := make([]big.Int, len(values))
	for i, value := range values {
		seq[i].SetInt64(value)
	}
	out := make([]big.Int, 20)
	work := make([]uint64, 102)
	order, err := sequences.GuessLinearRecurrence(seq, out, work)
	if err != nil || order == nil {
		fmt.Printf("no recurrence (error: %v)\n", err)
		return
	}
	fmt.Printf("order: %d, coefficients:", *order)
	for i := range out[:*order] {
		fmt.Printf(" %s", &out[i])
	}
	fmt.Printf(" (error: %v)\n", err)
	// Output:
	// order: 2, coefficients: 1 1 (error: <nil>)
}

func Example_errors() {
	// docs:start
	_, err := sequences.Lucas[sequences.U128](185)
	fmt.Printf("overflow: %t\n", errors.Is(err, sequences.ErrOverflow))
	var detail *sequences.OverflowError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	// docs:end

	// Output:
	// overflow: true
	// reason: the term does not fit the output type
}
