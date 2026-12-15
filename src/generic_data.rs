//! The source and destination unit every combat event starts with.

use crate::error::Error;
use crate::guid::Guid;
use crate::php::validate_parameter_count;

/// The eight generic parameters of a combat event: source and destination GUID, name, flags and
/// raid flags. The PHP package's `GenericDataAll`, the only generic data format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericData<'a> {
    source_guid_raw: &'a str,
    source_name: &'a str,
    source_flags: &'a str,
    source_raid_flags: &'a str,
    dest_guid_raw: &'a str,
    dest_name: &'a str,
    dest_flags: &'a str,
    dest_raid_flags: &'a str,
}

impl<'a> GenericData<'a> {
    pub const CLASS: &'static str =
        "Wotuu\\WowCombatLog\\CombatEvents\\GenericData\\Versions\\All\\GenericDataAll";
    pub const PARAMETER_COUNT: usize = 8;

    /// `GenericDataAll::setParameters()`.
    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate_parameter_count(Self::CLASS, parameters.len(), Self::PARAMETER_COUNT, 0)?;

        Ok(GenericData {
            source_guid_raw: parameters[0],
            source_name: parameters[1],
            source_flags: parameters[2],
            source_raid_flags: parameters[3],
            dest_guid_raw: parameters[4],
            dest_name: parameters[5],
            dest_flags: parameters[6],
            dest_raid_flags: parameters[7],
        })
    }

    pub fn source_guid_raw(&self) -> &'a str {
        self.source_guid_raw
    }

    /// Parses the source GUID on every call; the PHP package parses it on first access and keeps
    /// it.
    pub fn source_guid(&self) -> Result<Option<Guid<'a>>, Error> {
        Guid::create_from_guid_string(self.source_guid_raw)
    }

    pub fn source_name(&self) -> &'a str {
        self.source_name
    }

    pub fn source_flags(&self) -> &'a str {
        self.source_flags
    }

    pub fn source_raid_flags(&self) -> &'a str {
        self.source_raid_flags
    }

    pub fn dest_guid_raw(&self) -> &'a str {
        self.dest_guid_raw
    }

    /// Parses the destination GUID on every call, see [`GenericData::source_guid`].
    pub fn dest_guid(&self) -> Result<Option<Guid<'a>>, Error> {
        Guid::create_from_guid_string(self.dest_guid_raw)
    }

    pub fn dest_name(&self) -> &'a str {
        self.dest_name
    }

    pub fn dest_flags(&self) -> &'a str {
        self.dest_flags
    }

    pub fn dest_raid_flags(&self) -> &'a str {
        self.dest_raid_flags
    }
}
