#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/go/bin" "$HOME/go/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/perl5/bin"; do
    PATH="$place:$PATH"
done
PATH="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules/.bin:$PATH"
PATH="$PATH:$HOME/.local/rlang/bin"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/lib/gnat:$HOME/.local/share/gpr"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_ADA_OBJ="$PWD/target/ada"
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: the files of the repository below the folder
    folder=$1; shift
    for pattern in "$@"; do
        git ls-files --cached --others --exclude-standard -- "$folder/$pattern"
    done | sort -u | while IFS= read -r path; do
        [ ! -f "$path" ] || printf '%s\n' "$path"
    done
}

lint_capi() {
    C_INC="-I capi/include"; C_HEADERS=$(files capi 'include/*.h')
    C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
    for c in $C_FILES; do
        cc -std=c11 -c -o "$OUT/c.o" -Wall -Wextra -Wpedantic -Werror -Wshadow -Wstrict-prototypes -Wvla -Icapi/include -Icapi/tests "$c" || return 1
    done
      for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null || return 1; done
      for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c - || return 1; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ - || return 1; done
      clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC || return 1
      cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
}

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    JS_FILES=$(files wasm '*.js' '*.mjs')
    if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
    else
      for f in $JS_FILES; do node --check "$f" || return 1; done
    fi
    if [ -d wasm/js ]; then tsc -p tools/lint/tsconfig.lint.json || return 1; fi
    type_check wasm

}

lint_go() {
    out=$(gofmt -l go) || return 1
    [ -z "$out" ] || { printf '%s\n' "$out"; return 1; }
    (cd go && go vet ./...) || return 1
    for tool in gofumpt goimports; do
      out=$("$tool" -l go) || return 1
      if [ -n "$out" ]; then printf '%s\n' "$out"; return 1; fi
    done
    (cd go && staticcheck ./...) || return 1
    (cd go && golangci-lint run --allow-serial-runners ./...)

}

lint_ada() {
    gnatformat --check -P ada/ricemath_sequences.gpr || return 1
    gnatcheck -P ada/ricemath_sequences.gpr -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_r() {
    PATH="$HOME/.local/rlang/bin:$PATH"; export PATH
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java') || return 1
    javadoc -quiet -Xdoclint:all -Werror -d "$OUT/java-doc" $(files java 'src/main/*.java')
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

# gfortran does not recognize the C ABI of 16-byte integers; match fortran/check.sh.
lint_fortran() { # a file waits until the modules that it uses exist
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=gnu -ffree-line-length-none -Wall -Wextra -Werror -Wno-c-binding-type -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/log" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/log" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    PERL_FILES=$(find perl \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) 2>/dev/null | sort || true)
    PM_FILES=$(find perl -name '*.pm' 2>/dev/null | sort || true)
    for f in $PERL_FILES; do perl -Iperl/lib -c "$f" || return 1; done
    for f in $PM_FILES; do
      pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_out"; return 1; }
      if printf '%s\n' "$pod_out" | grep -Eq 'WARNING|ERROR'; then printf '%s\n' "$pod_out"; return 1; fi
    done
    bad_nc=$(grep -nE '##[[:space:]]*no[[:space:]]+critic' $PERL_FILES 2>/dev/null | grep -vE '## no critic \([A-Za-z:]+\) -- .+' || true)
    if [ -n "$bad_nc" ]; then printf '%s\n' "$bad_nc"; return 1; fi
    # Load the same policy once for all files to keep the standalone check fast.
    perlcritic --profile perl/.perlcriticrc $PERL_FILES || return 1
    for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" >"$OUT/perltidy" || return 1; diff -u "$f" "$OUT/perltidy" || return 1; done

}

lint_matlab() {
    for tool in mh_style mh_lint mh_metric; do
      if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/ || return 1; else "$tool" matlab/ || return 1; fi
    done

    OCT_INC=$(mkoctfile -p OCTINCLUDEDIR) || return 1
    M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
    M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
    gcc -std=c99 $M_WARN $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null || return 1
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC" || return 1
    cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$OCT_INC" -i "$OCT_INC" --language=c -U__cplusplus '-D__has_builtin(x)=0' matlab/src/mex_core.c || return 1

}

lint_excel() {
    tsc -p excel/tsconfig.json --noEmit || return 1
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
      --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
      --types node --typeRoots "$JS/@types" excel/tests/*.ts || return 1
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
    prettier --config excel/package.json --check excel

}

lint_excel_xll() {
      XLL_MINGW_INC=$(x86_64-w64-mingw32-gcc -print-file-name=include)/../../../../x86_64-w64-mingw32/include
      [ -d "$XLL_MINGW_INC" ] || XLL_MINGW_INC=/usr/x86_64-w64-mingw32/include
      if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c -- --target=x86_64-w64-mingw32 -isystem "$XLL_MINGW_INC" -std=c11 -Icapi/include -Iexcel-xll/src || return 1
      else return 1; fi
      if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c || return 1
      else return 1; fi
}

lint_kotlin() {
    # Reuse the Java classes already checked by --all; Kotlin alone needs only the main API.
    if [ ! -d "$OUT/java" ]; then
        javac --release 22 -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    fi
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/kotlin-main" $(files kotlin 'src/main/*.kt') || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/kotlin-main" -d "$OUT/kotlin-test" $(files kotlin 'src/test/*.kt')
}

lint_php() {
    for f in php/src/*.php php/tests/*.php; do
        php -l "$f" >/dev/null || return 1
    done
}

lint_swift() {
    for f in $(files swift '*.swift'); do
        swiftc -frontend -parse "$f" || return 1
    done
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    case "$language" in
        capi) required="cc c++ gcc g++ clang-tidy cppcheck" ;;
        wasm) required="node tsc" ;;
        go) required="gofmt go gofumpt goimports staticcheck golangci-lint" ;;
        ada) required="gnatformat gnatcheck" ;;
        r) required="Rscript" ;;
        java) required="javac javadoc" ;;
        csharp) required="dotnet" ;;
        fortran) required="gfortran" ;;
        cobol) required="cobc" ;;
        perl) required="perl perlcritic perltidy podchecker" ;;
        matlab) required="mh_style mh_lint mh_metric mkoctfile gcc clang-tidy cppcheck" ;;
        excel) required="tsc eslint prettier" ;;
        kotlin) required="kotlinc javac" ;;
        php) required="php" ;;
        swift) required="swiftc" ;;
        vb) required="dotnet" ;;
        excel-xll) required="x86_64-w64-mingw32-gcc clang-tidy cppcheck" ;;
    esac
    missing=
    for tool in $required; do
        command -v "$tool" >/dev/null 2>&1 || { echo "lint: $language needs missing tool $tool"; missing=1; }
    done
    if [ -n "$missing" ]; then
        echo "lint: $language has findings"; touch "$OUT/red"; continue
    fi
    (if [ "$language" = excel-xll ]; then lint_excel_xll; else lint_"$language"; fi) >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
