#!/usr/bin/env bash
# Plants one violation per rule in a scratch tree and requires
# check-structure.sh to reject each one, and to accept the clean tree.
set -euo pipefail

script="$(cd "$(dirname "$0")" && pwd)/check-structure.sh"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

clean_tree() {
    rm -rf "$scratch/tree"
    mkdir -p "$scratch/tree/crates/a/src"
    printf '//! Crate docs.\n\nmod model;\n' > "$scratch/tree/crates/a/src/lib.rs"
    printf 'fn ok() {\n    let mut n = 0u32;\n    n = n.wrapping_add(1);\n    let _ = n;\n}\n' \
        > "$scratch/tree/crates/a/src/model.rs"
}

expect_pass() {
    clean_tree
    "$script" "$scratch/tree" > /dev/null 2>&1 || { echo "FAIL: clean tree rejected"; exit 1; }
}

expect_reject() {
    local name="$1"
    shift
    clean_tree
    "$@"
    if "$script" "$scratch/tree" > /dev/null 2>&1; then
        echo "FAIL: $name was not rejected"
        exit 1
    fi
}

src="$scratch/tree/crates/a/src"
expect_pass
expect_reject "mod.rs" touch "$src/mod.rs"
expect_reject "utils.rs" touch "$src/utils.rs"
expect_reject "stray copy" touch "$src/model 2.rs"
expect_reject "backup" touch "$src/model.rs.bak"
expect_reject "lib.rs without docs" sed -i.tmp '1d' "$src/lib.rs"
expect_reject "long lib.rs" bash -c "for i in \$(seq 1 101); do echo '// x' >> '$src/lib.rs'; done"
expect_reject "long file" bash -c "for i in \$(seq 1 501); do echo '// x' >> '$src/model.rs'; done"
expect_reject "long function" bash -c "{ echo 'fn big() {'; for i in \$(seq 1 81); do echo '    let _ = 1;'; done; echo '}'; } >> '$src/model.rs'"
expect_reject "+= 1 counter" bash -c "printf 'fn tick(n: &mut u32) {\n    *n += 1;\n}\n' >> '$src/model.rs'"

# Every rule at once: each fault is told of in the same words and order, and counted.
clean_tree
comments() { awk -v n="$1" 'BEGIN { while (n-- > 0) print "// x" }'; }
long_function() { echo "fn $1() {"; comments 79; echo "}"; }
mkdir -p "$src/deep" "$scratch/tree/crates/b/src" "$scratch/tree/target"
touch "$src/mod.rs" "$src/common.rs" "$src/helpers.rs" "$src/utils.rs" "$src/old.orig" "$src/model.rs.bak"
printf 'fn a() {}\n' > "$src/deep/a 2.rs"
{ echo "use b;"; comments 100; long_function in_lib; } > "$src/lib.rs"
: > "$scratch/tree/crates/b/src/lib.rs"
{ long_function first; echo "impl A {"; long_function second; echo "}"; echo "    n += 1;"; echo "n +=1"; } > "$src/model.rs"
{ comments 500; printf "// no newline"; } > "$src/deep/just_short_enough.rs"
{ comments 501; echo "    // n += 1;"; echo "n += 10; n += 1.5;"; } > "$src/deep/too_long.rs"
comments 600 > "$scratch/tree/target/generated.rs"
if "$script" "$scratch/tree" > "$scratch/said" 2>&1; then
    echo "FAIL: a tree with every fault was accepted"
    exit 1
fi
diff - "$scratch/said" << 'END' || { echo "FAIL: the faults are told of in another way"; exit 1; }
check-structure: ./crates/a/src/common.rs: name modules by domain
check-structure: ./crates/a/src/helpers.rs: name modules by domain
check-structure: ./crates/a/src/mod.rs: use name.rs + name/ instead of mod.rs
check-structure: ./crates/a/src/utils.rs: name modules by domain
check-structure: ./crates/a/src/deep/a 2.rs: stray copy or backup file
check-structure: ./crates/a/src/model.rs.bak: stray copy or backup file
check-structure: ./crates/a/src/old.orig: stray copy or backup file
check-structure: ./crates/a/src/deep/too_long.rs: 503 lines (limit 500)
check-structure: ./crates/a/src/lib.rs: 182 lines (lib.rs limit 100)
check-structure: ./crates/a/src/lib.rs: must start with a //! crate doc comment
check-structure: ./crates/a/src/lib.rs:102: function has 81 lines (limit 80)
check-structure: ./crates/a/src/model.rs:1: function has 81 lines (limit 80)
check-structure: ./crates/a/src/model.rs:83: function has 81 lines (limit 80)
check-structure: ./crates/b/src/lib.rs: must start with a //! crate doc comment
check-structure: ./crates/a/src/model.rs: '+= 1' in production code; use wrapping_add(1) for counters
check-structure: 14 violation(s)
END

# Legal variants must still pass.
clean_tree
# SwiftPM dependency checkouts are generated third-party sources.
checkout="$scratch/tree/flightdeck/swift/FlightDeckKit/.build/checkouts/pkg"
mkdir -p "$checkout"
touch "$checkout/lib.rs"
printf 'fn decl();\nfn one() { }\n' >> "$src/model.rs"
mkdir -p "$src/model" && printf 'fn t() {\n    let mut n = 0;\n    n += 1;\n}\n' > "$src/model/tests.rs"
rm -f "$src"/*.tmp
"$script" "$scratch/tree" > /dev/null 2>&1 || { echo "FAIL: legal variants rejected"; exit 1; }

echo "check-structure.test: ok"
