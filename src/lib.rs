//! Parses World of Warcraft combat log lines (`WoWCombatLog.txt`) into typed events.
//!
//! A Rust port of [wow-combat-log-php](https://github.com/Wotuu/wow-combat-log-php).

pub mod advanced;
pub mod dump;
pub mod entry;
pub mod error;
pub mod event;
pub mod format;
#[cfg(test)]
mod generated;
pub mod generic_data;
pub mod guid;
mod php;
pub mod prefix;
mod scan;
pub mod special;
pub mod string_parser;
pub mod suffix;
pub mod timestamp;
pub mod version;

pub use advanced::AdvancedData;
pub use entry::CombatLogEntry;
pub use error::Error;
pub use event::{
    AdvancedCombatLogEvent, BaseEvent, CombatLogEvent, Event, Prefix, SpecialEvent, Suffix,
};
pub use generic_data::GenericData;
pub use guid::{Creature, Guid};
pub use prefix::{PrefixData, Range};
pub use string_parser::{BracketedValue, parse_bracketed_string, parse_combat_log_line};
pub use suffix::SuffixData;
pub use timestamp::Timestamp;
pub use version::{CombatLogLineage, CombatLogVersion};
