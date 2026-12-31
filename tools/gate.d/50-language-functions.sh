# Each language has each function of the C header; the C library exports the names of the header.
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_sequences_capi.so
