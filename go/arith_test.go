// Tests of the internal integer helpers against their defining identities.
package sequences

import "testing"

func TestGCDAndISqrt(t *testing.T) {
	for _, c := range [][3]U128{{{}, {}, {}}, {{}, {Lo: 12}, {Lo: 12}}, {{Lo: 12}, {Lo: 18}, {Lo: 6}}, {{Hi: 1 << 36}, {Hi: 3 << 26}, {Hi: 1 << 26}}} {
		if gcd(c[0], c[1]) != c[2] {
			t.Fatalf("gcd: %v", c)
		}
	}
	for _, c := range [][2]U128{{{Hi: ^uint64(0), Lo: ^uint64(0)}, {Lo: ^uint64(0)}}, {{Lo: 99}, {Lo: 9}}, {{Lo: 100}, {Lo: 10}}} {
		if isqrt(c[0]) != c[1] {
			t.Fatalf("sqrt: %v", c)
		}
	}
}

func TestModularPower(t *testing.T) {
	if powMod(2, 10, 1000) != 24 || powMod(5, 0, 1) != 0 || mulMod(^uint64(0)-1, ^uint64(0)-1, ^uint64(0)) != 1 {
		t.Fatal("modular arithmetic")
	}
}

func TestMulDivIsExactWithoutASpuriousOverflow(t *testing.T) {
	b := U128{Hi: ^uint64(0) / 3, Lo: ^uint64(0) / 3}
	for _, c := range []struct {
		a, b, c, w U128
		ok         bool
	}{{b, U128{Lo: 6}, U128{Lo: 3}, U128{Hi: b.Hi * 2, Lo: b.Lo * 2}, true}, {b, U128{Lo: 9}, U128{Lo: 2}, U128{}, false}, {U128{Lo: 10}, U128{Lo: 4}, U128{Lo: 8}, U128{Lo: 5}, true}, {U128{Lo: 1}, U128{Lo: 1}, U128{}, U128{}, false}} {
		got, ok := checkedMulDiv(c.a, c.b, c.c)
		if ok != c.ok || ok && got != c.w {
			t.Fatalf("mul/div: %v %v", got, ok)
		}
	}
}

func TestPrimalityOfSmallAndLargeNumbers(t *testing.T) {
	for _, n := range []uint64{2, 3, 97, 7919, (1 << 61) - 1, ^uint64(0) - 58} {
		if !isPrime(n) {
			t.Fatalf("prime %d", n)
		}
	}
	for _, n := range []uint64{0, 1, 4, 9, 2401, 2403, 3215031751, 4294967297} {
		if isPrime(n) {
			t.Fatalf("composite %d", n)
		}
	}
}

func checkFactors(t *testing.T, n uint64) int {
	t.Helper()
	var f factorBuffer
	length := factor(n, &f)
	product := uint64(1)
	previous := uint64(0)
	for _, v := range f[:length] {
		if !isPrime(v.p) || v.e == 0 || previous >= v.p {
			t.Fatalf("factors of %d: %v", n, f)
		}
		previous = v.p
		for j := uint32(0); j < v.e; j++ {
			product *= v.p
		}
	}
	if n > 0 && product != n {
		t.Fatalf("product for %d: %d", n, product)
	}
	return length
}

func TestFactorizationMultipliesBack(t *testing.T) {
	for _, n := range []uint64{2, 1 << 63, 3215031751, 4294967297, ((1 << 31) - 1) * ((1 << 31) - 1), ((1 << 61) - 1) * 7, 4611686014132420609, 18446744073709551557} {
		checkFactors(t, n)
	}
	for _, n := range []uint64{0, 1} {
		if checkFactors(t, n) != 0 {
			t.Fatal("nonempty identity")
		}
	}
}

func TestFactorizationOfAPrimorialHasFifteenPrimes(t *testing.T) {
	n := uint64(1)
	for _, p := range smallPrimes {
		n *= p
	}
	if checkFactors(t, n) != 15 {
		t.Fatal("primorial")
	}
}
