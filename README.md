# wow-combat-log-rs

A Rust port of [wow-combat-log-php](https://github.com/Wotuu/wow-combat-log-php): parses World of Warcraft combat log lines (`WoWCombatLog.txt`) into typed events.

Lines tokenize and dispatch to a typed event: prefix/suffix combat events and special events parse into typed data. The crate has no release yet and is not published on crates.io.

## Command line tool

With the `cli` feature the crate builds `wow-combat-log`, the same tool as the PHP package's `bin/wow-combat-log`:

- `wow-combat-log dump <file|directory>...` writes one JSON object per line, byte for byte what the PHP tool writes (the format is the PHP package's `docs/dump-format.md`).
- `wow-combat-log bench [--runs=N] [--threads=N] <file|directory>...` parses without output and reports lines per second.

`scripts/conformance.sh <wow-combat-log-php checkout> <file|directory>...` runs both tools' `dump` over the same logs and prints how many lines differ, counted by event class and key.

## Licence

MIT, see [LICENSE](LICENSE).
