package sequences

import (
	"errors"
	"math"
	"math/big"
	"testing"
)

func u128Big(s string) U128 {
	v, _ := new(big.Int).SetString(s, 10)
	return fromBig(v)
}

func TestIsPrimeU128(t *testing.T) {
	two127m1 := fromBig(new(big.Int).Sub(new(big.Int).Lsh(big.NewInt(1), 127), big.NewInt(1)))
	cases := []struct {
		n    U128
		want PrimeTest
	}{
		{two127m1, ProbablePrime},
		{U128{}, Composite},
		{U128{Lo: 1}, Composite},
		{U128{Lo: 2}, Prime},
		{U128{Lo: 97}, Prime},
		{U128{Hi: ^uint64(0), Lo: ^uint64(0)}, Composite},
		{u128Big("18446744073709551557"), Prime},
	}
	for _, c := range cases {
		if got := IsPrimeU128(c.n); got != c.want {
			t.Errorf("IsPrimeU128(%v) = %v, want %v", c.n, got, c.want)
		}
	}
	p := big.NewInt(4294967311)
	q, _ := new(big.Int).SetString("18446744073709551557", 10)
	if IsPrimeU128(fromBig(new(big.Int).Mul(p, p))) != Composite {
		t.Error("square of a prime must be composite")
	}
	if IsPrimeU128(fromBig(new(big.Int).Mul(p, q))) != Composite {
		t.Error("product of two primes must be composite")
	}
}

func TestIsPrimeU128AgreesWithBigInt(t *testing.T) {
	for _, shift := range []uint{64, 100, 127} {
		base := new(big.Int).Lsh(big.NewInt(1), shift)
		for k := int64(1); k < 400; k += 2 {
			n := new(big.Int).Add(base, big.NewInt(k))
			want := Composite
			if n.ProbablyPrime(20) {
				want = ProbablePrime
			}
			if got := IsPrimeU128(fromBig(n)); got != want {
				t.Fatalf("IsPrimeU128(%v) = %v, want %v", n, got, want)
			}
		}
	}
}

func TestFactor(t *testing.T) {
	var out [15]PrimePower
	k, err := Factor(^uint64(0), out[:])
	want := []uint64{3, 5, 17, 257, 641, 65537, 6700417}
	if err != nil || k != len(want) {
		t.Fatalf("Factor(max) = %d, %v", k, err)
	}
	for i, w := range want {
		if out[i] != (PrimePower{w, 1}) {
			t.Errorf("entry %d = %v", i, out[i])
		}
	}
	k, err = Factor(360, out[:])
	if err != nil {
		t.Fatalf("Factor(360): %v", err)
	}
	if k != 3 || out[0] != (PrimePower{2, 3}) || out[1] != (PrimePower{3, 2}) || out[2] != (PrimePower{5, 1}) {
		t.Errorf("Factor(360) = %d %v", k, out[:3])
	}
	if k, err = Factor(1, out[:]); k != 0 || err != nil {
		t.Errorf("Factor(1) = %d, %v", k, err)
	}
	if _, err = Factor(0, out[:]); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("Factor(0) error = %v", err)
	}
	if _, err = Factor(30, out[:2]); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short out error = %v", err)
	}
}

func TestFactorMultipliesBack(t *testing.T) {
	var out [15]PrimePower
	x := uint64(88172645463325252)
	for i := 0; i < 100; i++ {
		x ^= x << 13
		x ^= x >> 7
		x ^= x << 17
		k, err := Factor(x|1, out[:])
		if err != nil {
			t.Fatal(err)
		}
		prod := uint64(1)
		prev := uint64(0)
		for _, pe := range out[:k] {
			if prev >= pe.P {
				t.Fatalf("not ascending for %d", x|1)
			}
			prev = pe.P
			for e := uint32(0); e < pe.E; e++ {
				prod *= pe.P
			}
		}
		if prod != x|1 {
			t.Fatalf("product %d != %d", prod, x|1)
		}
	}
}

func TestFactorU128(t *testing.T) {
	var out [26]PrimePower128
	p := u128Big("18446744073709551557")
	q := u128Big("4294967311")
	n := fromBig(new(big.Int).Mul(new(big.Int).Mul(toBig(p), toBig(q)), big.NewInt(6)))
	r, err := FactorU128(n, 1000000, out[:])
	if err != nil || r.Count != 4 || r.Rest != (U128{Lo: 1}) {
		t.Fatalf("FactorU128 = %v, %v", r, err)
	}
	wantP := []U128{{Lo: 2}, {Lo: 3}, q, p}
	for i, w := range wantP {
		if out[i] != (PrimePower128{w, 1}) {
			t.Errorf("entry %d = %v", i, out[i])
		}
	}
	r, err = FactorU128(U128{Hi: 1 << 36}, 1000, out[:]) // 2^100
	if err != nil || r.Count != 1 || r.Rest != (U128{Lo: 1}) || out[0] != (PrimePower128{U128{Lo: 2}, 100}) {
		t.Errorf("2^100 = %v %v %v", r, err, out[0])
	}
	// a step limit of 0 leaves a product of two large primes unsplit
	m := new(big.Int).Mul(big.NewInt(4294967311), big.NewInt(4294967357))
	m3 := fromBig(new(big.Int).Mul(m, big.NewInt(3)))
	r, err = FactorU128(m3, 0, out[:])
	if err != nil || r.Count != 1 || toBig(r.Rest).Cmp(m) != 0 {
		t.Errorf("limited = %v, %v", r, err)
	}
	if r, err = FactorU128(U128{Lo: 1}, 10, out[:]); err != nil || r.Count != 0 || r.Rest != (U128{Lo: 1}) {
		t.Errorf("FactorU128(1) = %v, %v", r, err)
	}
	if _, err = FactorU128(U128{}, 10, out[:]); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("FactorU128(0) error = %v", err)
	}
	if _, err = FactorU128(U128{Lo: 30}, 10, out[:2]); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short out error = %v", err)
	}
}

func TestRadical(t *testing.T) {
	for _, c := range [][2]uint64{{1, 1}, {360, 30}, {^uint64(0), ^uint64(0)}, {1 << 63, 2}} {
		if got, err := Radical(c[0]); err != nil || got != c[1] {
			t.Errorf("Radical(%d) = %d, %v", c[0], got, err)
		}
	}
	if _, err := Radical(0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("Radical(0) error = %v", err)
	}
}

func TestAbcQuality(t *testing.T) {
	q, err := AbcQuality(2, 59049*109, 6436343)
	if err != nil || math.Abs(q-1.62991168413) > 1e-10 {
		t.Errorf("AbcQuality = %v, %v", q, err)
	}
	q, err = AbcQuality(1, 1, 2)
	if err != nil || math.Abs(q-1) > 1e-15 {
		t.Errorf("AbcQuality(1,1,2) = %v", q)
	}
	for _, c := range []struct {
		a, b, c uint64
		err     error
	}{
		{0, 1, 1, ErrInvalidInput},
		{1, 0, 1, ErrInvalidInput},
		{2, 4, 6, ErrInvalidInput},
		{1, 2, 4, ErrInvalidInput},
		{^uint64(0), 2, 1, ErrOverflow},
	} {
		if _, err := AbcQuality(c.a, c.b, c.c); !errors.Is(err, c.err) {
			t.Errorf("AbcQuality(%d,%d,%d) error = %v, want %v", c.a, c.b, c.c, err, c.err)
		}
	}
}
