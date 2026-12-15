#!/usr/bin/env bash
# Runs the PHP package's `dump` and this crate's `dump` over the same files and compares them line
# by line. Prints only aggregates: lines compared, lines that differ, and the differences counted
# by event class and key, so it is safe to run over logs that hold player data.
#
# Usage: scripts/conformance.sh <wow-combat-log-php checkout> <file|directory>...
#
# PHP runs in the php:8.4-cli image and cargo in the rust:1 image; the PHP checkout needs its
# composer dependencies installed. Exit code 0 when every line matches, 1 when some differ.
set -euo pipefail

if [ "$#" -lt 2 ]; then
    sed -n '2,10p' "$0" >&2
    exit 2
fi

crate="$(cd "$(dirname "$0")/.." && pwd)"
php_checkout="$(cd "$1" && pwd)"
shift

mkdir -p "$HOME/.cache/cargo-docker"
docker run --rm -u "$(id -u):$(id -g)" -e CARGO_HOME=/cargo -v "$HOME/.cache/cargo-docker":/cargo \
    -v "$crate":/work -w /work rust:1 cargo build --quiet --release --features cli

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

# Every input file, expanded the way both tools expand directories, so each is dumped on its own.
files=()
for path in "$@"; do
    if [ -d "$path" ]; then
        while IFS= read -r -d '' file; do files+=("$file"); done \
            < <(find "$path" -type f -print0 | LC_ALL=C sort -z)
    else
        files+=("$path")
    fi
done

: > "$scratch/report.jsonl"
for file in "${files[@]}"; do
    directory="$(cd "$(dirname "$file")" && pwd)"
    name="$(basename "$file")"
    docker run --rm -u "$(id -u):$(id -g)" -v "$php_checkout":/php:ro -v "$directory":/in:ro \
        php:8.4-cli php -d memory_limit=-1 /php/bin/wow-combat-log dump "/in/$name" \
        > "$scratch/php.ndjson" 2> /dev/null
    docker run --rm -u "$(id -u):$(id -g)" -v "$crate":/work:ro -v "$directory":/in:ro rust:1 \
        /work/target/release/wow-combat-log dump "/in/$name" \
        > "$scratch/rust.ndjson" 2> /dev/null
    python3 -I "$crate/scripts/conformance-compare.py" "$scratch/php.ndjson" "$scratch/rust.ndjson" \
        >> "$scratch/report.jsonl"
done

python3 -I "$crate/scripts/conformance-compare.py" --summary "$scratch/report.jsonl"
