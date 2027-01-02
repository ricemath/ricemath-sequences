# Step: Blood offline verification, native package rules and missing-tool failure (tools/blood/).
step "Blood: native package rules, offline check, test, lint, build and table replay"
python3 -I tools/blood/check_sources.py --self-test
python3 -I tools/blood/check_page.py --self-test
bash tools/blood/run.sh
# Without the compiler the step fails and names it; a PATH of symlinks holds only what the script needs first.
bd_bin="$PWD/target/blood-missing/bin"
mkdir -p "$bd_bin"
for bd_prog in bash dirname; do ln -sf "$(command -v "$bd_prog")" "$bd_bin/$bd_prog"; done
bd_rc=0
bd_out=$(PATH="$bd_bin" "$bd_bin/bash" tools/blood/run.sh 2>&1) || bd_rc=$?
if [ "$bd_rc" -ne 1 ] || ! grep -qxF "MISSING TOOL: blood" <<<"$bd_out" || grep -qi 'skip\|passed' <<<"$bd_out"; then
  fail "Blood: a missing compiler must exit 1 and name blood"
fi
