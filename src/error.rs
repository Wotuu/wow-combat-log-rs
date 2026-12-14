//! Every way parsing a line can fail.

use crate::version::CombatLogLineage;

/// A parse failure. Each variant corresponds to a place where the PHP package throws; see
/// [`Error::php_class`] for the exception class it throws there.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A line has no timestamp and is not one of the known stray lines.
    #[error("Unable to parse event {0}")]
    UnparsableEvent(String),

    /// The timestamp of a line matches none of the date formats.
    #[error("Unable to parse datetime: {0}")]
    UnparsableTimestamp(String),

    /// The line ends inside a quoted string.
    #[error("Unbalanced quotes in string {0}")]
    UnbalancedQuotes(String),

    /// The line opens more brackets than it closes, or the other way around.
    #[error("Unbalanced brackets in string {0}")]
    UnbalancedBrackets(String),

    /// The line opens more parentheses than it closes, or the other way around.
    #[error("Unbalanced parenthesis in string {0}")]
    UnbalancedParenthesis(String),

    /// A builder has no format for the combat log version, because the version is older than the
    /// oldest version its lineage supports.
    #[error("{builder} has no {lineage} format for combat log version {combat_log_version}", lineage = .lineage.value())]
    NoFormatForVersion {
        /// The PHP builder class name, e.g. `MissedBuilder`.
        builder: &'static str,
        /// The lineage of the version.
        lineage: CombatLogLineage,
        /// The version that has no format.
        combat_log_version: i64,
    },

    /// A combat event name starts with no known prefix.
    #[error("Unable to find prefix for {0}!")]
    UnknownPrefix(String),

    /// A combat event name ends in no known suffix.
    #[error("Unable to find suffix for {0}!")]
    UnknownSuffix(String),

    /// A value could not be assigned to a typed field, e.g. a creature GUID part that is not an
    /// integer.
    #[error("{0}")]
    Type(String),
}

impl Error {
    /// The short name of the exception class the PHP package throws for this failure.
    pub fn php_class(&self) -> &'static str {
        match self {
            Error::UnparsableEvent(_)
            | Error::UnparsableTimestamp(_)
            | Error::UnbalancedQuotes(_)
            | Error::UnbalancedBrackets(_)
            | Error::UnbalancedParenthesis(_)
            | Error::NoFormatForVersion { .. } => "InvalidArgumentException",
            Error::UnknownPrefix(_) | Error::UnknownSuffix(_) => "Exception",
            Error::Type(_) => "TypeError",
        }
    }
}
