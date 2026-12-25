# Methods of src/fibonacci.rs

## fibonacci

Calculates F(n) with F(0) = 0, F(1) = 1, F(i) = F(i-1) + F(i-2). Steps: n = 0 returns the first
term; else n - 1 times add the two last terms with a checked u128 add (None is Overflow). The result
is converted to T (Overflow when it does not fit). The recurrence is the definition.

## lucas

Calculates L(n) with L(0) = 2, L(1) = 1 and the same recurrence; the same steps as fibonacci
with the start values 2 and 1. The definition.

## fibonacci_index

Calculates the index n with F(n) = x, or None. Steps: walk the pairs (F(n), F(n+1)) from (0, 1);
return Some(n) when F(n) = x, None when F(n) > x. Where the next sum overflows u128, F(186) is the
last u128 term: it is compared and the walk stops. For x = 1 the first index found is 1 (F(1) = F(2)).
A search for the definition of the sequence.
