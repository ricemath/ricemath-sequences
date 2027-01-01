# Step: the Kotlin, PHP, Swift and Visual Basic gate scripts stop with "MISSING TOOL" when their tool is absent.
# Each script runs with bash and with a PATH that holds only bash, dirname and readlink. Status must be 1 and
# the line "MISSING TOOL: TOOL" must be printed. No gate script may print a skipped check.
ltg_bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$ltg_bin"
for ltg_prog in bash dirname readlink; do
  ln -sf "$(command -v "$ltg_prog")" "$ltg_bin/$ltg_prog"
done

ltg_fail=0
while read -r ltg_dir ltg_tool; do
  ltg_rc=0
  ltg_out=$(PATH="$ltg_bin" "$ltg_bin/bash" "$ltg_dir/gate.sh" 2>&1) || ltg_rc=$?
  if [ "$ltg_rc" -ne 1 ]; then
    echo "language gate tools: $ltg_dir/gate.sh exits $ltg_rc without its tool, want 1" >&2
    ltg_fail=1
  elif ! grep -qxF "MISSING TOOL: $ltg_tool" <<<"$ltg_out"; then
    echo "language gate tools: $ltg_dir/gate.sh does not print MISSING TOOL: $ltg_tool" >&2
    ltg_fail=1
  fi
done <<'LIST'
kotlin kotlinc
php php
swift swift
vb dotnet
LIST

# The word of a skipped check must not be in a language gate script.
if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "language gate tools: a language gate script has a skipped check" >&2
  ltg_fail=1
fi

if [ "$ltg_fail" -ne 0 ]; then
  exit 1
fi
echo "Language gate tools: the four gate scripts stop on a missing tool"
