# Worked examples

These examples use exact counts to answer everyday questions.

## Choose volunteers for a shift

A team has 12 people, and a shift needs 5 volunteers. The order of the volunteers does not matter, so count groups of 5 people.

```rust
use ricemath_sequences::binomial;

fn main() {
    let groups = binomial::<u64>(12, 5).unwrap();
    println!("Possible teams: {groups}");
}
```

```text
Possible teams: 792
```

```python
from math import comb

groups = comb(12, 5)
print(f"Possible teams: {groups}")
```

```text
Possible teams: 792
```

There are 792 different teams that can cover the shift.

## Count usable offsets in a repeating cycle

A repeating 36 hour cycle has one offset for each hour. Count the offsets that share no factor with the cycle length.

```rust
use ricemath_sequences::totient;

fn main() {
    let offsets = totient(36).unwrap();
    println!("Usable offsets: {offsets} hours");
}
```

```text
Usable offsets: 12 hours
```

```python
from math import gcd

offsets = sum(gcd(hour, 36) == 1 for hour in range(1, 37))
print(f"Usable offsets: {offsets} hours")
```

```text
Usable offsets: 12 hours
```

Twelve offsets repeat without sharing a divisor with the cycle length.

## Estimate a count from two earlier weeks

A project tracks units per week with a rule that adds the counts from the two previous weeks. Start with 0 and 1 unit, then read the count after 7 steps.

```rust
use ricemath_sequences::fibonacci_into;

fn main() {
    let mut counts = [0_u64; 8];
    fibonacci_into(&mut counts).unwrap();
    println!("Week 7 count: {} units", counts.last().copied().unwrap());
}
```

```text
Week 7 count: 13 units
```

```python
counts = [0, 1]
while len(counts) < 8:
    counts.append(counts[-1] + counts[-2])
print(f"Week 7 count: {counts[-1]} units")
```

```text
Week 7 count: 13 units
```

The rule gives an estimate of 13 units for week 7.
