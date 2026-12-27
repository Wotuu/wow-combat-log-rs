//! A raw combat log line and the event it parses into.

use crate::error::Error;
use crate::event::{BaseEvent, Event};
use crate::string_parser::{parse_combat_log_line, php_trim};
use crate::timestamp::{Timestamp, split_line};
use crate::version::CombatLogVersion;

/// Lines without a timestamp that real logs contain and that parse to no event.
const RAW_EVENT_IGNORE: [&str; 4] = [
    "Search the gold piles for magic items!",
    "Everyone within 10 yards will be consumed!",
    ":20|t Voidstone Monstrosity is weakened by |cFFFF0000|Hspell:423839|h[Storm's Vengeance]|h|r!",
    "COMBAT_LOG_VERSION,20,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,11.0.0,PROJECT_ID,1",
];

/// One raw line of a combat log.
#[derive(Debug, Clone)]
pub struct CombatLogEntry<'a> {
    raw_event: &'a str,
    parsed_timestamp: Option<Timestamp<'a>>,
    parsed_event: Option<Event<'a>>,
}

impl<'a> CombatLogEntry<'a> {
    pub fn new(raw_event: &'a str) -> Self {
        CombatLogEntry {
            raw_event,
            parsed_timestamp: None,
            parsed_event: None,
        }
    }

    /// Parses the line into an event.
    ///
    /// `event_white_list` empty parses every event; otherwise only lines whose event data starts
    /// with one of its non-empty entries are parsed. A line the white list excludes only gets its
    /// timestamp parsed and returns the event an earlier call parsed, if any, else `Ok(None)`. `combat_log_version` `None` parses with
    /// [`CombatLogVersion::latest_retail`]. A known stray line without a timestamp is `Ok(None)`.
    pub fn parse_event(
        &mut self,
        event_white_list: &[&str],
        combat_log_version: Option<i64>,
    ) -> Result<Option<&Event<'a>>, Error> {
        let combat_log_version = combat_log_version.unwrap_or_else(CombatLogVersion::latest_retail);

        let (timestamp, event_data) = match Timestamp::split_from_line(self.raw_event) {
            Some(split) => split,
            None => {
                let Some((timestamp, event_data)) = split_line(self.raw_event) else {
                    if !RAW_EVENT_IGNORE.contains(&php_trim(self.raw_event)) {
                        return Err(Error::UnparsableEvent(self.raw_event.to_string()));
                    }

                    return Ok(None);
                };
                let timestamp = Timestamp::parse(timestamp)
                    .ok_or_else(|| Error::UnparsableTimestamp(timestamp.to_string()))?;

                (timestamp, event_data)
            }
        };
        self.parsed_timestamp = Some(timestamp);

        let may_parse_event = event_white_list.is_empty()
            || event_white_list
                .iter()
                .any(|name| !name.is_empty() && event_data.starts_with(name));

        if may_parse_event {
            let fields = parse_combat_log_line(event_data)?;
            let (event_name, parameters) = match fields.split_first() {
                Some((&event_name, parameters)) => (event_name, parameters),
                None => ("", [].as_slice()),
            };

            let base = BaseEvent::new(combat_log_version, timestamp, event_name, self.raw_event);
            self.parsed_event = Some(Event::from_parameters(base, parameters)?);
        }

        Ok(self.parsed_event.as_ref())
    }

    pub fn raw_event(&self) -> &'a str {
        self.raw_event
    }

    /// `None` before [`CombatLogEntry::parse_event`], or when the line was a known stray line
    /// without a timestamp.
    pub fn parsed_timestamp(&self) -> Option<&Timestamp<'a>> {
        self.parsed_timestamp.as_ref()
    }

    pub fn parsed_event(&self) -> Option<&Event<'a>> {
        self.parsed_event.as_ref()
    }

    pub fn into_parsed_event(self) -> Option<Event<'a>> {
        self.parsed_event
    }
}
