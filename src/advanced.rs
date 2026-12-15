//! The unit state advanced combat logging writes between a combat event's prefix and suffix.

use crate::error::Error;
use crate::format::AdvancedDataFormat;
use crate::guid::Guid;
use crate::php::{Properties, int_cast, negate_to_float, validate_parameter_count};

/// Advanced combat logging data, in any of its formats (`AdvancedDataV9`, `AdvancedDataV9SoD`,
/// `AdvancedDataV20`, `AdvancedDataV22`).
#[derive(Debug, Clone, PartialEq)]
pub struct AdvancedData<'a> {
    format: AdvancedDataFormat,
    info_guid_raw: &'a str,
    owner_guid_raw: &'a str,
    current_hp: i64,
    max_hp: i64,
    attack_power: i64,
    spell_power: i64,
    armor: i64,
    unknown1: Option<i64>,
    unknown2: Option<i64>,
    absorb: i64,
    power_type_raw: &'a str,
    current_power_raw: &'a str,
    max_power_raw: &'a str,
    power_cost_raw: &'a str,
    position_x: f64,
    position_y: f64,
    ui_map_id: i64,
    facing: f64,
    level: i64,
}

impl<'a> AdvancedData<'a> {
    /// How many parameters the format takes.
    pub fn parameter_count(format: AdvancedDataFormat) -> usize {
        match format {
            AdvancedDataFormat::V9 => 16,
            AdvancedDataFormat::V9SoD => 18,
            AdvancedDataFormat::V20 => 17,
            AdvancedDataFormat::V22 => 19,
        }
    }

    /// The fully qualified PHP class name of the format.
    pub fn php_class(format: AdvancedDataFormat) -> &'static str {
        match format {
            AdvancedDataFormat::V9 => {
                "Wotuu\\WowCombatLog\\CombatEvents\\Advanced\\Versions\\V9\\AdvancedDataV9"
            }
            AdvancedDataFormat::V9SoD => {
                "Wotuu\\WowCombatLog\\CombatEvents\\Advanced\\Versions\\V9SoD\\AdvancedDataV9SoD"
            }
            AdvancedDataFormat::V20 => {
                "Wotuu\\WowCombatLog\\CombatEvents\\Advanced\\Versions\\V20\\AdvancedDataV20"
            }
            AdvancedDataFormat::V22 => {
                "Wotuu\\WowCombatLog\\CombatEvents\\Advanced\\Versions\\V22\\AdvancedDataV22"
            }
        }
    }

    /// `setParameters()` of the format's class.
    pub fn from_parameters(
        format: AdvancedDataFormat,
        parameters: &[&'a str],
    ) -> Result<Self, Error> {
        let class = Self::php_class(format);
        validate_parameter_count(class, parameters.len(), Self::parameter_count(format), 0)?;
        let properties = Properties(class);
        let int = |index: usize, property| properties.int(Some(parameters[index]), property);
        let float = |index: usize, property| properties.float(Some(parameters[index]), property);

        // The V9 formats log one power for both attack and spell power, the SoD and V22 formats two
        // unknown values before the absorb.
        let (current_hp, max_hp) = (int(2, "currentHP")?, int(3, "maxHP")?);
        let (attack_power, spell_power, armor_index) = match format {
            AdvancedDataFormat::V9 | AdvancedDataFormat::V9SoD => {
                let power = int(4, "power")?;
                (power, power, 5)
            }
            AdvancedDataFormat::V20 | AdvancedDataFormat::V22 => {
                (int(4, "attackPower")?, int(5, "spellPower")?, 6)
            }
        };
        let armor = int(armor_index, "armor")?;
        let (unknown1, unknown2, absorb_index) = match format {
            AdvancedDataFormat::V9 | AdvancedDataFormat::V20 => (None, None, armor_index + 1),
            AdvancedDataFormat::V9SoD | AdvancedDataFormat::V22 => (
                Some(int(armor_index + 1, "unknown1")?),
                Some(int(armor_index + 2, "unknown2")?),
                armor_index + 3,
            ),
        };
        let absorb = int(absorb_index, "absorb")?;
        let power = absorb_index + 1;
        let position = power + 4;

        Ok(AdvancedData {
            format,
            info_guid_raw: parameters[0],
            owner_guid_raw: parameters[1],
            current_hp,
            max_hp,
            attack_power,
            spell_power,
            armor,
            unknown1,
            unknown2,
            absorb,
            power_type_raw: parameters[power],
            current_power_raw: parameters[power + 1],
            max_power_raw: parameters[power + 2],
            power_cost_raw: parameters[power + 3],
            position_x: negate_to_float(parameters[position + 1])?,
            position_y: float(position, "positionY")?,
            ui_map_id: int(position + 2, "uiMapId")?,
            facing: float(position + 3, "facing")?,
            level: int(position + 4, "level")?,
        })
    }

    pub fn format(&self) -> AdvancedDataFormat {
        self.format
    }

    pub fn info_guid_raw(&self) -> &'a str {
        self.info_guid_raw
    }

    /// Parses the info GUID on every call; the PHP package parses it on first access and keeps it.
    pub fn info_guid(&self) -> Result<Option<Guid<'a>>, Error> {
        Guid::create_from_guid_string(self.info_guid_raw)
    }

    pub fn owner_guid_raw(&self) -> &'a str {
        self.owner_guid_raw
    }

    /// Parses the owner GUID on every call, see [`AdvancedData::info_guid`].
    pub fn owner_guid(&self) -> Result<Option<Guid<'a>>, Error> {
        Guid::create_from_guid_string(self.owner_guid_raw)
    }

    pub fn current_hp(&self) -> i64 {
        self.current_hp
    }

    pub fn max_hp(&self) -> i64 {
        self.max_hp
    }

    /// The V9 formats log a single power, returned as both attack and spell power.
    pub fn attack_power(&self) -> i64 {
        self.attack_power
    }

    /// See [`AdvancedData::attack_power`].
    pub fn spell_power(&self) -> i64 {
        self.spell_power
    }

    pub fn armor(&self) -> i64 {
        self.armor
    }

    /// Only the `V9SoD` and `V22` formats have it.
    pub fn unknown1(&self) -> Option<i64> {
        self.unknown1
    }

    /// Only the `V9SoD` and `V22` formats have it.
    pub fn unknown2(&self) -> Option<i64> {
        self.unknown2
    }

    pub fn absorb(&self) -> i64 {
        self.absorb
    }

    pub fn power_type_raw(&self) -> &'a str {
        self.power_type_raw
    }

    /// The `|`-separated power types, each cast to an integer.
    pub fn power_type(&self) -> Vec<i64> {
        split_powers(self.power_type_raw)
    }

    pub fn current_power_raw(&self) -> &'a str {
        self.current_power_raw
    }

    pub fn current_power(&self) -> Vec<i64> {
        split_powers(self.current_power_raw)
    }

    pub fn max_power_raw(&self) -> &'a str {
        self.max_power_raw
    }

    pub fn max_power(&self) -> Vec<i64> {
        split_powers(self.max_power_raw)
    }

    pub fn power_cost_raw(&self) -> &'a str {
        self.power_cost_raw
    }

    pub fn power_cost(&self) -> Vec<i64> {
        split_powers(self.power_cost_raw)
    }

    /// The logged Y coordinate, negated.
    pub fn position_x(&self) -> f64 {
        self.position_x
    }

    /// The logged X coordinate.
    pub fn position_y(&self) -> f64 {
        self.position_y
    }

    pub fn ui_map_id(&self) -> i64 {
        self.ui_map_id
    }

    pub fn facing(&self) -> f64 {
        self.facing
    }

    pub fn level(&self) -> i64 {
        self.level
    }
}

/// `array_map(intval(...), explode('|', $raw))`.
fn split_powers(raw: &str) -> Vec<i64> {
    raw.split('|').map(int_cast).collect()
}
