# Language coverage

Each language folder of this library should have each function of the C header. A function can
have another spelling in a language, for example `factor_u128` can be `Factor128`. The check
`tools/check_language_functions.py` compares the names. A function that a language does not have
yet is in `tools/language_gaps/LANGUAGE.txt`; each list only becomes shorter. A function that a language
can never have is in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| perl | motzkin_u128 | the name is motzkin (the default output width is 128 bits) |
| perl | schroeder_large_u128 | the name is schroeder_large (the default output width is 128 bits) |
| perl | schroeder_small_u128 | the name is schroeder_small (the default output width is 128 bits) |
| perl | zigzag_u128 | the name is zigzag (the default output width is 128 bits) |
| perl | zigzag_work_len | Perl allocates its own zigzag workspace; no caller buffer or buffer length is exposed. |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.
