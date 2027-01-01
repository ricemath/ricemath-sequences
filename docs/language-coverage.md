# Language coverage

Each language folder of this library should have each function of the C header. A function can
have another spelling in a language, for example `factor_u128` can be `Factor128`. The check
`tools/check_language_functions.py` compares the names. A function that a language does not have
yet is in `tools/language_gaps/LANGUAGE.txt`; each list only becomes shorter. A function that a language
can never have is in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| excel-xll | bernoulli | The C result is an exact signed 128-bit numerator and unsigned 128-bit denominator; the numeric-cell interface has no exact rational pair type. |
| excel-xll | factor_u128 | The C result combines 128-bit prime factors, exponents and an unfactored remainder; the numeric-cell interface has no exact factorization record type. |
| excel-xll | genocchi | The C result is a signed 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL has no exact digit-text form. |
| excel-xll | is_prime_u128 | The C input is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all its integer digits and the XLL has no wide-integer input form. |
| excel-xll | motzkin_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit MOTZKIN form. |
| excel-xll | schroeder_large_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit SCHROEDER_LARGE form. |
| excel-xll | schroeder_small_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit SCHROEDER_SMALL form. |
| excel-xll | zigzag_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit ZIGZAG form. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
