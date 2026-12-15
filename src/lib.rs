//! Parses World of Warcraft combat log lines (`WoWCombatLog.txt`) into typed events.
//!
//! A Rust port of [wow-combat-log-php](https://github.com/Wotuu/wow-combat-log-php). Work in
//! progress: lines tokenize and dispatch to an [`Event`] variant, whose payload still holds the
//! raw parameters.

pub mod entry;
pub mod error;
pub mod event;
pub mod format;
pub mod guid;
pub mod string_parser;
pub mod timestamp;
pub mod version;

pub use entry::CombatLogEntry;
pub use error::Error;
pub use event::{BaseEvent, Event, Prefix, Suffix};
pub use guid::{Creature, Guid};
pub use string_parser::{BracketedValue, parse_bracketed_string, parse_combat_log_line};
pub use timestamp::Timestamp;
pub use version::{CombatLogLineage, CombatLogVersion};
