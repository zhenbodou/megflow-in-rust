#!/bin/sh
# Stage only the source a reader should have at each stopping point.
set -eu
cd "$(dirname "$0")/.."
dest="$PWD/src/downloads"
mkdir -p "$dest" target
work=$(mktemp -d "$PWD/target/lessons.XXXXXXXX")
project="$work/practice"
mkdir -p "$project/engine" "$project/flows" "$project/examples" "$project/tests"
cp Cargo.toml Cargo.lock "$project/"
touch "$project/engine/lib.rs"

examples() {
    for name in "$@"; do cp "examples/$name.rs" "$project/examples/"; done
}
module() {
    cp "engine/$1.rs" "$project/engine/"
    printf 'mod %s;\npub use %s::*;\n' "$1" "$1" >> "$project/engine/lib.rs"
}
snapshot() {
    name="lesson-$1"
    # Give each archive its own top-level directory so extracting does not merge work.
    mv "$project" "$work/$name"
    (cd "$work" && zip -Xqr "$name.zip" "$name")
    mv "$work/$name.zip" "$dest/"
    mv "$work/$name" "$project"
}
through() {
    awk -v end="// ANCHOR_END: $2" '$0 == end {found=1;exit} !/\/\/ ANCHOR/ {print} END {if(!found)exit 1}' "engine/$1.rs" > "$project/engine/$1.rs"
}
examples hello brightness loops
snapshot 01
examples first pipeline ownership parcel outcome
cp -R examples/lamp "$project/examples/"
snapshot 02
module envelope
examples message pause
snapshot 03
module actor
through actor channel
examples channel actions
snapshot 04
cp engine/actor.rs "$project/engine/"
module builtin
examples actor order
snapshot 05
examples two_nodes config factory
module config
cp flows/basic.toml "$project/flows/"
snapshot 06
module graph
through graph jobs
examples pairs
snapshot 07
through graph wire
sed -n '/^\/\/ ANCHOR: wire_test$/,$p' engine/graph.rs | grep -v 'ANCHOR' >> "$project/engine/graph.rs"
snapshot 08
cp engine/graph.rs "$project/engine/"
snapshot 09
examples graph sum camera lab
cp flows/*.toml "$project/flows/"
cp tests/runtime.rs "$project/tests/"
snapshot 10
# Only files staged by this invocation live in this private temporary directory.
rm -r "$work"
