#!/usr/bin/env bash
# Gate of the PHP package: build the C library, check the declarations, lint, run the tests and
# the example of the page. A missing php is the only reason for SKIPPED; every other fault exits 1.
set -euo pipefail

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "PHP gate: $*" >&2; exit 1; }

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded (extension_loaded(\"ffi\") is false)"

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-sequences-capi
LIB="$PWD/target/release/libricemath_sequences_capi.so"
[ -f "$LIB" ] || fail "the build did not make $LIB"

mkdir -p target/php
for f in php/src/*.php php/tests/*.php; do
  php -l "$f" >/dev/null || fail "php -l failed on $f"
done

export RICEMATH_SEQUENCES_LIB="$LIB"
# The replay table is tests/fixtures/values.tsv, the table that the Java replay reads; no command
# of the Java step writes it, so the replay reads the file of the repository.
for t in coverage replay errors loader page; do
  echo "== php/tests/$t.php"
  if [ "$t" = page ]; then
    php -d ffi.enable=1 -d error_reporting=-1 php/tests/page.php target/php
  else
    php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php"
  fi
done
php -l target/php/page_example.php >/dev/null || fail "php -l failed on the example of the page"
echo "PHP gate: ok (PHP $(php -r 'echo PHP_VERSION;'))"
