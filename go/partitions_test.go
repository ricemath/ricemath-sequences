// Partition fixture replays and independent generating-function identities.
package sequences

import (
	"errors"
	"math/big"
	"slices"
	"testing"
)

func partitionReplays[T Uint[T]](t *testing.T, small bool) {
	t.Helper()
	for _, c := range []struct {
		name string
		f    func([]T) error
		x    int
	}{
		{"partitions_into", PartitionsInto[T], 8}, {"distinct_partitions_into", DistinctPartitionsInto[T], 0},
	} {
		t.Run(c.name, func(t *testing.T) {
			narrow, x := 0, c.x
			if small {
				narrow = 2
				if x != 0 {
					x -= narrow
				}
			}
			r := replay(t, c.name, outputLimit[[]T](), func(cse replayCase) ([]T, error) {
				out := make([]T, replayArg[uint64](t, cse, 0))
				err := c.f(out)
				return out, err
			})
			t.Logf("%s: %+v", c.name, r)
			checkReplay(t, r, replayReport{Rows: 9, ErrorRows: 1, TypeOverflowRows: narrow, XRows: x})
		})
	}
}

func TestPartitionsIntoDistinctPartitionsIntoReplays(t *testing.T) {
	t.Run("U64", func(t *testing.T) { partitionReplays[U64](t, true) })
	t.Run("U128", func(t *testing.T) { partitionReplays[U128](t, false) })
}

func TestPartitionsIntoPentagonalRecurrence(t *testing.T) {
	p := make([]U128, 400)
	require(t, PartitionsInto(p) == nil, "partition prefix")
	for n := 1; n < len(p); n++ {
		sum := new(big.Int)
		for k := 1; k <= n; k++ {
			a, b := k*(3*k-1)/2, k*(3*k+1)/2
			if a > n {
				break
			}
			sign := int64(1)
			if k%2 == 0 {
				sign = -1
			}
			sum.Add(sum, new(big.Int).Mul(big.NewInt(sign), toBig(p[n-a])))
			if b <= n {
				sum.Add(sum, new(big.Int).Mul(big.NewInt(sign), toBig(p[n-b])))
			}
		}
		require(t, sum.Cmp(toBig(p[n])) == 0, "pentagonal n=%d", n)
	}
}

func TestDistinctPartitionsIntoOddPartsAndOrder(t *testing.T) {
	p, q := make([]U128, 400), make([]U128, 400)
	require(t, PartitionsInto(p) == nil && DistinctPartitionsInto(q) == nil, "prefixes")
	odd := make([]big.Int, 400)
	odd[0].SetInt64(1)
	for k := 1; k < len(odd); k += 2 {
		for i := k; i < len(odd); i++ {
			odd[i].Add(&odd[i], &odd[i-k])
		}
	}
	for i := range q {
		require(t, toBig(q[i]).Cmp(&odd[i]) == 0 && toBig(q[i]).Cmp(toBig(p[i])) <= 0, "odd identity %d", i)
	}
}

func TestPartitionsIntoPrefixesAndTypesAgree(t *testing.T) {
	for _, pair := range []struct {
		wide   func([]U128) error
		narrow func([]U64) error
	}{
		{PartitionsInto[U128], PartitionsInto[U64]}, {DistinctPartitionsInto[U128], DistinctPartitionsInto[U64]},
	} {
		wide, narrow := make([]U128, 417), make([]U64, 417)
		require(t, pair.wide(wide) == nil && pair.narrow(narrow) == nil, "types")
		for i := range wide {
			require(t, wide[i] == narrow[i].ToU128(), "width %d", i)
		}
		for _, n := range []int{0, 1, 2, 17, 100, 416} {
			short := make([]U128, n)
			for i := range short {
				short[i] = U128{Lo: 99}
			}
			require(t, pair.wide(short) == nil && slices.Equal(short, wide[:n]), "prefix %d", n)
		}
	}
}

func TestPartitionsIntoInitializationReplacesContents(t *testing.T) {
	out := []U64{9, 9, 9}
	require(t, partitionInitialize(out) == nil && slices.Equal(out, []U64{1, 0, 0}), "initialize")
	require(t, partitionInitialize([]U128{}) == nil, "empty")
}

func TestPartitionsIntoAdditionChecksBothWidths(t *testing.T) {
	var overflow *OverflowError
	err := partitionAdd([]U64{1, ^U64(0)}, 1, 1)
	require(t, errors.As(err, &overflow) && overflow.Reason == "partition term", "narrow: %v", err)
	err = partitionAdd([]U128{{Lo: 1}, {Hi: ^uint64(0), Lo: ^uint64(0)}}, 1, 1)
	require(t, errors.As(err, &overflow) && overflow.Reason == "partition sum", "wide: %v", err)
	exact := []U128{{Lo: 2}, {Lo: 3}}
	require(t, partitionAdd(exact, 1, 1) == nil && exact[1] == (U128{Lo: 5}), "exact")
}
