# wow-combat-log-rs

A Rust port of [wow-combat-log-php](https://github.com/Wotuu/wow-combat-log-php): parses World of Warcraft combat log lines (`WoWCombatLog.txt`) into typed events.

Work in progress: lines tokenize and dispatch to a typed event, whose payload still holds the raw parameters. The crate has no release yet and is not published on crates.io.

## Licence

MIT, see [LICENSE](LICENSE).
