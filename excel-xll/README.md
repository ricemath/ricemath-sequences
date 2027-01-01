# Excel XLL add-in

Native add-in for 64-bit Windows Excel over the C library. Build, installation,
errors and the complete function table are on [the XLL page](../docs/excel-xll.md).

| Excel function | Arguments | Result |
| --- | --- | --- |
| `SEQUENCES.RADICAL` | n | Product of distinct prime factors |
| `SEQUENCES.ABC_QUALITY` | a, b, c | ABC quality for positive coprime a + b = c |
| `SEQUENCES.ZIGZAG` | n, work | 64-bit Euler zigzag number |
| `SEQUENCES.ZIGZAG_WORK_LEN` | n | Required scratch length |
| `SEQUENCES.PRIME_COUNT` | x, work | Number of primes at most x |
| `SEQUENCES.PRIME_COUNT_WORK_LEN` | x | Required scratch length |
| `SEQUENCES.VERSION` | none | Version text from the C library |

Scratch lengths are caller-selected integers from 0 through 128. A helper can
return a larger requirement; the bounded sequence wrapper rejects such a length.
Numeric results use Excel binary64 and can round, as for existing XLL functions.
The wide-number APIs and exact records have individual technical reasons in
[language coverage](../docs/language-coverage.md).

The C harness checks registration, calls, invalid inputs, scratch bounds and
version text. It replays the generated named-number table and the plain API data,
and checks that the XLL page names every registered function.
