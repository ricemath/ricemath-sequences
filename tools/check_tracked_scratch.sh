#!/usr/bin/env bash
# Refuses tracked scratch, build and compiled files. In a copy without git, the file list comes
# from the folder itself, leaving out target/ and .git. Run from anywhere; exit 1 on a bad file.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

list_files() {
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    git ls-files
  else
    find . -path ./target -prune -o -path ./.git -prune -o -type f -print | sed 's|^\./||'
  fi
}

is_scratch_or_build() {
  case "$1" in
    *.orig | *.tmp | *.o | *.so | *.a | *.dll | *.exe | *.class | *.pyc) return 0 ;;
    .grok-write-* | */.grok-write-*) return 0 ;;
    .scratch*/* | */.scratch*/*) return 0 ;;
    perl/blib/* | perl/pm_to_blib | perl/MYMETA.*) return 0 ;;
    python/build/* | obj/* | */obj/*) return 0 ;;
  esac
  return 1
}

bad=0
while IFS= read -r path; do
  if is_scratch_or_build "$path"; then
    printf 'check_tracked_scratch: scratch or build file: %s\n' "$path" >&2
    bad=1
  fi
done < <(list_files)
if ((bad)); then
  echo 'check_tracked_scratch: ERROR: remove these files from git and keep them out (see .gitignore)' >&2
  exit 1
fi
echo 'check_tracked_scratch: no scratch or build files'
