//! The parameters of a combat event's prefix.

use crate::error::Error;
use crate::event::Prefix;
use crate::php::{Properties, int_cast, int_cast_hexdec, validate_parameter_count};

/// The spell of a `RANGE_`, `SPELL_` (and periodic, building) or `SWING_DAMAGE_LANDED_SUPPORT`
/// event: the PHP package's `Range` prefix and its subclasses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Range<'a> {
    spell_id: i64,
    spell_name: &'a str,
    spell_school: &'a str,
}

impl<'a> Range<'a> {
    pub const PARAMETER_COUNT: usize = 3;

    pub fn spell_id(&self) -> i64 {
        self.spell_id
    }

    pub fn spell_name(&self) -> &'a str {
        self.spell_name
    }

    pub fn spell_school(&self) -> &'a str {
        self.spell_school
    }

    /// The spell school as a bitmask: the logged school is hexadecimal (`0x20`), decimal is
    /// accepted too.
    pub fn spell_school_mask(&self) -> i64 {
        if self.spell_school.len() >= 2
            && self.spell_school.as_bytes()[..2].eq_ignore_ascii_case(b"0x")
        {
            int_cast_hexdec(&self.spell_school[2..])
        } else {
            int_cast(self.spell_school)
        }
    }
}

/// A prefix with its parameters. One variant per PHP prefix class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefixData<'a> {
    SwingDamageLandedSupport(Range<'a>),
    Swing,
    Range(Range<'a>),
    SpellPeriodic(Range<'a>),
    SpellBuilding(Range<'a>),
    Spell(Range<'a>),
}

impl<'a> PrefixData<'a> {
    /// How many of the event's parameters the prefix takes.
    pub fn parameter_count(prefix: Prefix) -> usize {
        match prefix {
            Prefix::Swing => 0,
            _ => Range::PARAMETER_COUNT,
        }
    }

    /// `Prefix::setParameters()` of the prefix's class.
    pub fn from_parameters(prefix: Prefix, parameters: &[&'a str]) -> Result<Self, Error> {
        if prefix == Prefix::Swing {
            return Ok(PrefixData::Swing);
        }

        validate_parameter_count(
            prefix.php_class(),
            parameters.len(),
            Range::PARAMETER_COUNT,
            0,
        )?;
        let range = Range {
            spell_id: Properties(Prefix::RANGE_CLASS).int(Some(parameters[0]), "spellId")?,
            spell_name: parameters[1],
            spell_school: parameters[2],
        };

        Ok(match prefix {
            Prefix::SwingDamageLandedSupport => PrefixData::SwingDamageLandedSupport(range),
            Prefix::Swing => PrefixData::Swing,
            Prefix::Range => PrefixData::Range(range),
            Prefix::SpellPeriodic => PrefixData::SpellPeriodic(range),
            Prefix::SpellBuilding => PrefixData::SpellBuilding(range),
            Prefix::Spell => PrefixData::Spell(range),
        })
    }

    pub fn kind(&self) -> Prefix {
        match self {
            PrefixData::SwingDamageLandedSupport(_) => Prefix::SwingDamageLandedSupport,
            PrefixData::Swing => Prefix::Swing,
            PrefixData::Range(_) => Prefix::Range,
            PrefixData::SpellPeriodic(_) => Prefix::SpellPeriodic,
            PrefixData::SpellBuilding(_) => Prefix::SpellBuilding,
            PrefixData::Spell(_) => Prefix::Spell,
        }
    }

    /// The spell, for every prefix that is a PHP `Range`: all but `SWING`.
    pub fn range(&self) -> Option<&Range<'a>> {
        match self {
            PrefixData::Swing => None,
            PrefixData::SwingDamageLandedSupport(range)
            | PrefixData::Range(range)
            | PrefixData::SpellPeriodic(range)
            | PrefixData::SpellBuilding(range)
            | PrefixData::Spell(range) => Some(range),
        }
    }

    /// Whether the PHP prefix is a `Spell`: `SPELL_`, `SPELL_PERIODIC_` and `SPELL_BUILDING_`.
    pub fn is_spell(&self) -> bool {
        self.kind().is_spell()
    }
}
