start: read AGENTS.md, check which of 21 functions are missing per language; add in order csharp, fortran, xll, cobol
csharp: added Native/Sequences methods, NamedReplay.cs, Program.cs exceptions trimmed; next build+run, README, then fortran
- 2026-12-25T14:48:05Z launcher: no commit for 66 s; 171 s elapsed. Files changed so far: csharp/README.md, csharp/src/Native.cs, csharp/src/Sequences.cs, csharp/tests/NamedReplay.cs, csharp/tests/Program.cs, docs/worker-notes/demand-adc8cbfeb3a84364ad7e739f9a431dbb.md.
- 2026-12-25T14:50:06Z launcher: no commit for 60 s; 292 s elapsed. Files changed so far: csharp/README.md, csharp/src/Native.cs, csharp/src/Sequences.cs, csharp/tests/NamedReplay.cs, csharp/tests/Program.cs, docs/worker-notes/demand-adc8cbfeb3a84364ad7e739f9a431dbb.md.
csharp done+passing; commit; next fortran
fortran: wrappers+named.f90+coverage.f90 written, next run check.sh
fortran committed green; next excel-xll
xll: adding motzkin/schroeder_large/schroeder_small N32_U64 UDFs; then cobol minimal
- 2026-12-25T14:53:49Z launcher: no commit for 61 s; 515 s elapsed. Files changed so far: csharp/README.md, csharp/src/Native.cs, csharp/src/Sequences.cs, csharp/tests/NamedReplay.cs, csharp/tests/Program.cs, docs/excel-xll.md, docs/worker-notes/demand-adc8cbfeb3a84364ad7e739f9a431dbb.md, excel-xll/src/udf_list.h, excel-xll/tests/harness.c, fortran/README.md, fortran/fpm.toml, fortran/src/ricemath_sequences.f90.
xll done green under wine (41 rows); commit; next cobol, then functions.md + CHANGELOG
cobol done; remaining functions.md + CHANGELOG
all done, docs committed
