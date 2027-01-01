# Language coverage

Each language folder of this library should have each function of the C header. A function can
have another spelling in a language, for example `factor_u128` can be `Factor128`. The check
`tools/check_language_functions.py` compares the names. A function that a language does not have
yet is in `tools/language_gaps/LANGUAGE.txt`; each list only becomes shorter. A function that a language
can never have is in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| csharp | factor_u128 | the C function takes a 128-bit integer by value; the .NET runtime refuses to marshal `UInt128` by value in a native call, and the by-value layout of `unsigned __int128` differs between the x86-64 System V and Windows ABIs, so no one declaration is correct on all platforms |
| csharp | is_prime_u128 | the C function takes a 128-bit integer by value; the .NET runtime refuses to marshal `UInt128` by value in a native call, and the by-value layout of `unsigned __int128` differs between the x86-64 System V and Windows ABIs, so no one declaration is correct on all platforms |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
