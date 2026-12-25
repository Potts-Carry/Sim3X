#!/usr/bin/env bash
# Structural rules rustc and Clippy cannot express:
#   - no mod.rs, and no utils.rs / helpers.rs / common.rs modules
#   - no stray copies ("name 2.rs", *.bak, *.orig)
#   - at most 500 lines per .rs file; lib.rs at most 100 lines and starting
#     with a crate-level //! doc comment
#   - at most 80 lines per function (a brace-depth heuristic; braces inside
#     strings or comments can confuse it)
#   - no `+= 1` in production code: monotonic counters use wrapping_add
# Usage: scripts/check-structure.sh [repo-root]
set -euo pipefail

root="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
cd "$root"

failures=0
fail() {
    echo "check-structure: $*" >&2
    failures=$((failures + 1))
}

tree_files() {
    # SwiftPM checks out third-party sources under each package's build directory.
    find . \( -path ./target -o -path ./.git -o -path '*/dist' -o -path ./book/build \
        -o -path ./.claude -o -path './flightdeck/swift/*/.build' \) -prune -o -type f "$@" -print | sort
}

# One process for all files and not some for each: starting one is slow on Windows.
rust_files="$(tree_files -name '*.rs' || true)"

while IFS= read -r file; do
    case "${file##*/}" in
        mod.rs) fail "$file: use name.rs + name/ instead of mod.rs" ;;
        utils.rs | helpers.rs | common.rs) fail "$file: name modules by domain" ;;
    esac
done <<< "$rust_files"

while IFS= read -r file; do
    fail "$file: stray copy or backup file"
done < <(tree_files \( -name '* 2.*' -o -name '*.bak' -o -name '*.orig' \))

# "<newlines> <file>" for each file. awk cannot tell whether the last line ends with one.
counts=""
if [ -n "$rust_files" ]; then
    counts="$(printf '%s\n' "$rust_files" | tr '\n' '\0' | xargs -0 wc -l)" || exit 1
fi

# Prints how many violations it found, and tells of each as `fail` does.
read_files='
    function fail(message) {
        print "check-structure: " message > "/dev/stderr"
        found++
    }
    # Every path begins with "./"; the sums that wc adds do not.
    !/^ *[0-9]+ \.\// { next }
    {
        lines = $1
        file = $0
        sub(/^ *[0-9]+ /, "", file)
        is_lib = file ~ /\/lib\.rs$/
        is_test = file ~ /\/tests\.rs$/ || file ~ /\/tests\//
        if (is_lib && lines > 100) fail(file ": " lines " lines (lib.rs limit 100)")
        if (!is_lib && lines > 500) fail(file ": " lines " lines (limit 500)")

        nr = depth = in_fn = opened = bad = counter = 0
        while ((got = (getline line < file)) > 0) {
            nr++
            if (nr == 1 && is_lib && line !~ /^\/\/!/) fail(file ": must start with a //! crate doc comment")
            if (!is_test && line ~ /\+= *1([^0-9.]|$)/ && line !~ /^[[:space:]]*\/\//) counter = 1
            if (!in_fn && line ~ /(^|[^[:alnum:]_])fn[ \t]+[A-Za-z_][A-Za-z0-9_]*/) {
                in_fn = 1; start = nr; base = depth; opened = 0
            }
            opens = gsub(/\{/, "{", line)
            closes = gsub(/\}/, "}", line)
            depth += opens - closes
            if (in_fn && opens > 0) opened = 1
            if (in_fn && opened && depth <= base) {
                if (nr - start + 1 > 80) {
                    printf "check-structure: %s:%d: function has %d lines (limit 80)\n", file, start, nr - start + 1 > "/dev/stderr"
                    bad = 1
                }
                in_fn = 0
            }
            if (in_fn && !opened && line ~ /;[ \t]*$/) in_fn = 0
        }
        if (got < 0) {
            print "check-structure: " file ": cannot be read" > "/dev/stderr"
            exit 1
        }
        close(file)
        if (nr == 0 && is_lib) fail(file ": must start with a //! crate doc comment")
        # However many long functions it has, a file counts once.
        found += bad
        if (counter) counters[++counted] = file
    }
    END {
        for (i = 1; i <= counted; i++)
            fail(counters[i] ": \047+= 1\047 in production code; use wrapping_add(1) for counters")
        print found + 0
    }
'
found="$(awk "$read_files" <<< "$counts")" || exit 1
failures=$((failures + found))

if [ "$failures" -gt 0 ]; then
    echo "check-structure: $failures violation(s)" >&2
    exit 1
fi
echo "check-structure: ok"
