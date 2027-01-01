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
| csharp | factor_u128 | the C function takes a 128-bit integer by value; the .NET runtime refuses to marshal `UInt128` by value in a native call, and the by-value layout of `unsigned __int128` differs between the x86-64 System V and Windows ABIs, so no one declaration is correct on all platforms |
| csharp | is_prime_u128 | the C function takes a 128-bit integer by value; the .NET runtime refuses to marshal `UInt128` by value in a native call, and the by-value layout of `unsigned __int128` differs between the x86-64 System V and Windows ABIs, so no one declaration is correct on all platforms |
| excel | abc_quality | the add-in calls the WebAssembly interface, which has no operation for the floating-point abc quality result |
| excel | factor_u128 | the add-in calls the WebAssembly interface, which has no operation for the factor records and unsplit rest |
| excel | is_prime_u128 | the add-in calls the WebAssembly interface, which has no operation for the composite, prime or probable-prime result |
| excel | radical | the add-in calls the WebAssembly interface, which has no operation for the radical |
| excel-xll | bernoulli | The C result is an exact signed 128-bit numerator and unsigned 128-bit denominator; the numeric-cell interface has no exact rational pair type. |
| excel-xll | factor_u128 | The C result combines 128-bit prime factors, exponents and an unfactored remainder; the numeric-cell interface has no exact factorization record type. |
| excel-xll | genocchi | The C result is a signed 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL has no exact digit-text form. |
| excel-xll | is_prime_u128 | The C input is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all its integer digits and the XLL has no wide-integer input form. |
| excel-xll | motzkin_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit MOTZKIN form. |
| excel-xll | schroeder_large_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit SCHROEDER_LARGE form. |
| excel-xll | schroeder_small_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit SCHROEDER_SMALL form. |
| excel-xll | zigzag_u128 | The C result is an unsigned 128-bit integer; binary64 numeric cells cannot preserve all integer digits and the XLL offers the 64-bit ZIGZAG form. |
| go | motzkin_u128 | the name is Motzkin[U128] |
| go | schroeder_large_u128 | the name is SchroederLarge[U128] |
| go | schroeder_small_u128 | the name is SchroederSmall[U128] |
| matlab | factor | the result is two lists of caller buffers (primes and exponents): the gateway has no form for it |
| matlab | factor_u128 | the result is two lists of caller buffers (primes and exponents): the gateway has no form for it |
| matlab | prime_count | the C function needs a caller work buffer whose size depends on the input: the gateway has no form for it |
| perl | motzkin_u128 | the name is motzkin (the default output width is 128 bits) |
| perl | schroeder_large_u128 | the name is schroeder_large (the default output width is 128 bits) |
| perl | schroeder_small_u128 | the name is schroeder_small (the default output width is 128 bits) |
| perl | zigzag_u128 | the name is zigzag (the default output width is 128 bits) |
| perl | zigzag_work_len | Perl allocates its own zigzag workspace; no caller buffer or buffer length is exposed. |
| r | abc_quality | the result is a double from a triple of three 64-bit whole numbers; the R binding passes whole numbers as exact decimal strings and has no entry for a double result |
| r | factor | the result is two arrays of different length (primes and exponents) with a count written; the R binding has entry shapes only for one number or one list |
| r | factor_u128 | the result is two arrays of 128-bit numbers plus a rest value and a step limit; the R binding has no entry shape for it |
| r | is_prime_u128 | the argument is a 128-bit whole number and the result is a three-valued class; the R binding is_prime has one 64-bit shape with a yes or no result |
| r | prime_count | the work buffer grows with the square root of the argument and the binding has no cap for it |
| r | prime_count_work_len | it only sizes the work buffer of prime_count, which the binding does not offer |
| r | zigzag_work_len | the name is zigzag: the R function allocates its own work buffer, so no caller needs the length |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
