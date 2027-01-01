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
| excel | abc_quality | the add-in calls the WebAssembly interface, which has no operation for the floating-point abc quality result |
| excel | factor_u128 | the add-in calls the WebAssembly interface, which has no operation for the factor records and unsplit rest |
| excel | is_prime_u128 | the add-in calls the WebAssembly interface, which has no operation for the composite, prime or probable-prime result |
| excel | radical | the add-in calls the WebAssembly interface, which has no operation for the radical |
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
