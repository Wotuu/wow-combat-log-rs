# wow-combat-log-rs

A Rust port of [wow-combat-log-php](https://github.com/Wotuu/wow-combat-log-php): parses World of Warcraft combat log lines (`WoWCombatLog.txt`) into typed events.

Lines tokenize and dispatch to a typed event: prefix/suffix combat events and special events parse into typed data. The crate has no release yet and is not published on crates.io.

## Licence

MIT, see [LICENSE](LICENSE).
