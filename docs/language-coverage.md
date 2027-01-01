# Language coverage

Each language folder of this library should have each function of the C header. A function can
have another spelling in a language, for example `factor_u128` can be `Factor128`. The check
`tools/check_language_functions.py` compares the names. A function that a language does not have
yet is in `tools/language_gaps/LANGUAGE.txt`; each list only becomes shorter. A function that a language
can never have is in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| ada | motzkin_u128 | the name is Motzkin; its result type is the 128-bit `U128` |
| ada | schroeder_large_u128 | the name is Schroeder_Large; its result type is the 128-bit `U128` |
| ada | schroeder_small_u128 | the name is Schroeder_Small; its result type is the 128-bit `U128` |
| ada | zigzag_u128 | the name is Zigzag; its result type is the 128-bit `U128` |
| excel | factor_u128 | the input is a 128-bit integer and the result is a list of primes with exponents and a rest; an Excel cell holds one 53-bit number or one text |
| excel | is_prime_u128 | the input is a 128-bit integer; an Excel number has 53 bits, so a cell cannot give the value |
| go | motzkin_u128 | the name is Motzkin[U128] |
| go | schroeder_large_u128 | the name is SchroederLarge[U128] |
| go | schroeder_small_u128 | the name is SchroederSmall[U128] |
| matlab | factor | the result is two lists of caller buffers (primes and exponents): the gateway has no form for it |
| matlab | factor_u128 | the result is two lists of caller buffers (primes and exponents): the gateway has no form for it |
| matlab | prime_count | the C function needs a caller work buffer whose size depends on the input: the gateway has no form for it |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
