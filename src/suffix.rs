//! The parameters of a combat event's suffix.

use crate::error::Error;
use crate::event::Suffix;
use crate::format::{
    AuraAppliedFormat, AuraRemovedFormat, DamageFormat, DamageLandedFormat,
    DamageLandedSupportFormat, DamageSupportFormat, EnergizeFormat, MissedFormat,
};
use crate::guid::Guid;
use crate::php::{Properties, bool_cast, int_cast, validate_parameter_count};

macro_rules! suffix_class {
    ($path:literal) => {
        concat!("Wotuu\\WowCombatLog\\CombatEvents\\Suffixes\\", $path)
    };
}

/// The `_DAMAGE` fields: `DamageV20` and everything built on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Damage<'a> {
    pub amount: i64,
    pub raw_amount: i64,
    pub over_kill: i64,
    pub school: i64,
    /// `nil` is 0.
    pub resisted: i64,
    /// `nil` is 0.
    pub blocked: i64,
    /// `nil` is 0.
    pub absorbed: i64,
    pub critical: bool,
    pub glancing: bool,
    pub crushing: bool,
    /// `ST` or `AOE`; only the `V22` formats of `_DAMAGE` and `_DAMAGE_LANDED` log it, and it may
    /// be absent there.
    pub damage_type: Option<&'a str>,
}

/// The `_DAMAGE_SUPPORT` and `_DAMAGE_LANDED_SUPPORT` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DamageSupport<'a> {
    pub damage: Damage<'a>,
    pub support_guid: Option<Guid<'a>>,
}

/// The `_DURABILITY_DAMAGE` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurabilityDamage<'a> {
    pub item_id: i64,
    pub item_name: &'a str,
}

/// The `_MISSED` fields, in any of its formats.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missed<'a> {
    pub miss_type: Guid<'a>,
    pub off_hand: bool,
    pub amount_missed: i64,
    pub amount_total: i64,
    /// Always `false` in the `V9SoD` format.
    pub critical: bool,
    /// Always `None` in the `V20` format.
    pub damage_type: Option<&'a str>,
}

/// The `_HEAL` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heal {
    pub amount: i64,
    pub base_amount: i64,
    pub over_healing: i64,
    pub absorbed: i64,
    pub critical: bool,
}

/// The `_HEAL_SUPPORT` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealSupport<'a> {
    pub heal: Heal,
    pub support_guid: Option<Guid<'a>>,
}

/// The `_HEAL_ABSORBED` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealAbsorbed<'a> {
    pub extra_guid: Option<Guid<'a>>,
    pub extra_name: &'a str,
    pub extra_flags: &'a str,
    pub extra_raid_flags: &'a str,
    pub extra_spell_id: i64,
    pub extra_spell_name: &'a str,
    pub extra_school: &'a str,
    pub absorbed_amount: i64,
    /// `None` when the line omits it: the PHP property stays uninitialized and its getter throws.
    pub total_amount: Option<i64>,
}

/// The `_ENERGIZE` fields, in either format.
#[derive(Debug, Clone, PartialEq)]
pub struct Energize {
    pub amount: f64,
    pub over_energize: f64,
    pub power_type: i64,
    /// `None` when a `V22` line omits it: the PHP property stays uninitialized and its getter
    /// throws. The `V9` format defaults it to 0.
    pub max_power: Option<i64>,
}

/// The `_LEECH` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leech {
    pub amount: i64,
    pub power_type: i64,
    pub extra_amount: i64,
}

/// The `_DRAIN` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drain {
    pub leech: Leech,
    pub max_power: Option<i64>,
}

/// The `_EMPOWER_INTERRUPT` and `_EMPOWER_END` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmpowerLevel {
    pub power_level: i64,
}

/// The extra spell of `_INTERRUPT` and `_DISPEL_FAILED`: PHP's `SpellBase`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraSpell<'a> {
    pub extra_spell_id: i64,
    pub extra_spell_name: &'a str,
    pub extra_school: i64,
}

/// The extra spell and aura type of `_DISPEL`, `_STOLEN` and `_AURA_BROKEN_SPELL`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraSpellAura<'a> {
    pub extra_spell: ExtraSpell<'a>,
    pub aura_type: &'a str,
}

/// The `_EXTRA_ATTACKS` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraAttacks {
    pub amount: i64,
}

/// The aura suffixes' fields: PHP's `AuraBase`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aura<'a> {
    /// `BUFF` or `DEBUFF`.
    pub aura_type: &'a str,
    pub amount: Option<i64>,
    /// Only the `V22_1` formats of `_AURA_APPLIED` and `_AURA_REMOVED` log it.
    pub unknown: Option<i64>,
}

impl Aura<'_> {
    pub const AURA_TYPE_BUFF: &'static str = "BUFF";
    pub const AURA_TYPE_DEBUFF: &'static str = "DEBUFF";
}

/// The `_CAST_FAILED` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CastFailed<'a> {
    pub failed_type: &'a str,
}

/// The `_INSTAKILL` fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instakill {
    /// `None` when the line omits it: the PHP property stays uninitialized and its getter throws.
    pub unconscious_on_death: Option<bool>,
}

/// A suffix with its parameters. The variants mirror [`Suffix`]: with the versioned ones' format,
/// they name one PHP suffix class each.
#[derive(Debug, Clone, PartialEq)]
pub enum SuffixData<'a> {
    DamageLandedSupport(DamageLandedSupportFormat, DamageSupport<'a>),
    DamageLanded(DamageLandedFormat, Damage<'a>),
    DamageSupport(DamageSupportFormat, DamageSupport<'a>),
    DurabilityDamageAll,
    DurabilityDamage(DurabilityDamage<'a>),
    Damage(DamageFormat, Damage<'a>),
    Missed(MissedFormat, Missed<'a>),
    HealAbsorbed(HealAbsorbed<'a>),
    HealSupport(HealSupport<'a>),
    Heal(Heal),
    Absorbed,
    Energize(EnergizeFormat, Energize),
    Drain(Drain),
    Leech(Leech),
    EmpowerInterrupt(EmpowerLevel),
    Interrupt(ExtraSpell<'a>),
    DispelFailed(ExtraSpell<'a>),
    Dispel(ExtraSpellAura<'a>),
    Stolen(ExtraSpellAura<'a>),
    ExtraAttacks(ExtraAttacks),
    AuraApplied(AuraAppliedFormat, Aura<'a>),
    AuraRemoved(AuraRemovedFormat, Aura<'a>),
    AuraAppliedDose(Aura<'a>),
    AuraRemovedDose(Aura<'a>),
    AuraRefresh(Aura<'a>),
    AuraBrokenSpell(ExtraSpellAura<'a>),
    AuraBroken(Aura<'a>),
    CastStart,
    CastSuccess,
    CastFailed(CastFailed<'a>),
    Instakill(Instakill),
    Create,
    Summon,
    EmpowerStart,
    EmpowerEnd(EmpowerLevel),
}

const DAMAGE_V20: &str = suffix_class!("Damage\\V20\\DamageV20");
const SPELL_BASE: &str = suffix_class!("SpellBase");
const AURA_BASE: &str = suffix_class!("AuraBase");

/// The fully qualified PHP class of a suffix, and its parameter count and optional parameter
/// count.
fn class_and_counts(suffix: Suffix) -> (&'static str, usize, usize) {
    match suffix {
        Suffix::DamageLandedSupport(DamageLandedSupportFormat::V20) => (
            suffix_class!("DamageLandedSupport\\V20\\DamageLandedSupportV20"),
            11,
            0,
        ),
        Suffix::DamageLandedSupport(DamageLandedSupportFormat::V22) => (
            suffix_class!("DamageLandedSupport\\V22\\DamageLandedSupportV22"),
            11,
            0,
        ),
        Suffix::DamageLanded(DamageLandedFormat::V20) => {
            (suffix_class!("DamageLanded\\V20\\DamageLandedV20"), 10, 0)
        }
        Suffix::DamageLanded(DamageLandedFormat::V22) => {
            (suffix_class!("DamageLanded\\V22\\DamageLandedV22"), 11, 1)
        }
        Suffix::DamageSupport(DamageSupportFormat::V20) => {
            (suffix_class!("DamageSupport\\V20\\DamageSupportV20"), 11, 0)
        }
        Suffix::DamageSupport(DamageSupportFormat::V22) => {
            (suffix_class!("DamageSupport\\V22\\DamageSupportV22"), 11, 0)
        }
        Suffix::DurabilityDamageAll => (suffix_class!("DurabilityDamageAll"), 0, 0),
        Suffix::DurabilityDamage => (suffix_class!("DurabilityDamage"), 2, 0),
        Suffix::Damage(DamageFormat::V20) => (DAMAGE_V20, 10, 0),
        Suffix::Damage(DamageFormat::V22) => (suffix_class!("Damage\\V22\\DamageV22"), 11, 1),
        Suffix::Missed(MissedFormat::V9SoD) => (suffix_class!("Missed\\V9SoD\\MissedV9SoD"), 5, 3),
        Suffix::Missed(MissedFormat::V20) => (suffix_class!("Missed\\V20\\MissedV20"), 5, 3),
        Suffix::Missed(MissedFormat::V22) => (suffix_class!("Missed\\V22\\MissedV22"), 6, 4),
        Suffix::HealAbsorbed => (suffix_class!("HealAbsorbed"), 9, 1),
        Suffix::HealSupport => (suffix_class!("HealSupport"), 6, 0),
        Suffix::Heal => (suffix_class!("Heal"), 5, 0),
        Suffix::Absorbed => (suffix_class!("Absorbed"), 0, 0),
        Suffix::Energize(EnergizeFormat::V9) => (suffix_class!("Energize\\V9\\EnergizeV9"), 4, 2),
        Suffix::Energize(EnergizeFormat::V22) => {
            (suffix_class!("Energize\\V22\\EnergizeV22"), 4, 1)
        }
        Suffix::Drain => (suffix_class!("Drain"), 4, 1),
        Suffix::Leech => (suffix_class!("Leech"), 4, 1),
        Suffix::EmpowerInterrupt => (suffix_class!("EmpowerInterrupt"), 1, 0),
        Suffix::Interrupt => (suffix_class!("Interrupt"), 3, 0),
        Suffix::DispelFailed => (suffix_class!("DispelFailed"), 3, 0),
        Suffix::Dispel => (suffix_class!("Dispel"), 4, 0),
        Suffix::Stolen => (suffix_class!("Stolen"), 4, 0),
        Suffix::ExtraAttacks => (suffix_class!("ExtraAttacks"), 1, 0),
        Suffix::AuraApplied(AuraAppliedFormat::V22) => {
            (suffix_class!("AuraApplied\\V22\\AuraAppliedV22"), 2, 1)
        }
        Suffix::AuraApplied(AuraAppliedFormat::V22_1) => {
            (suffix_class!("AuraApplied\\V22_1\\AuraAppliedV22_1"), 3, 2)
        }
        Suffix::AuraRemoved(AuraRemovedFormat::V22) => {
            (suffix_class!("AuraRemoved\\V22\\AuraRemovedV22"), 2, 1)
        }
        Suffix::AuraRemoved(AuraRemovedFormat::V22_1) => {
            (suffix_class!("AuraRemoved\\V22_1\\AuraRemovedV22_1"), 3, 2)
        }
        Suffix::AuraAppliedDose => (suffix_class!("AuraAppliedDose"), 2, 1),
        Suffix::AuraRemovedDose => (suffix_class!("AuraRemovedDose"), 2, 1),
        Suffix::AuraRefresh => (suffix_class!("AuraRefresh"), 2, 1),
        Suffix::AuraBrokenSpell => (suffix_class!("AuraBrokenSpell"), 4, 0),
        Suffix::AuraBroken => (suffix_class!("AuraBroken"), 2, 1),
        Suffix::CastStart => (suffix_class!("CastStart"), 0, 0),
        Suffix::CastSuccess => (suffix_class!("CastSuccess"), 0, 0),
        Suffix::CastFailed => (suffix_class!("CastFailed"), 1, 0),
        Suffix::Instakill => (suffix_class!("Instakill"), 1, 1),
        Suffix::Create => (suffix_class!("Create"), 0, 0),
        Suffix::Summon => (suffix_class!("Summon"), 0, 0),
        Suffix::EmpowerStart => (suffix_class!("EmpowerStart"), 0, 0),
        Suffix::EmpowerEnd => (suffix_class!("EmpowerEnd"), 1, 0),
    }
}

/// The parameters of one suffix, read the way its PHP class reads them.
struct Parameters<'p, 'a> {
    parameters: &'p [&'a str],
}

impl<'a> Parameters<'_, 'a> {
    /// `$parameters[$index]`; `None` is PHP's `null` for a missing index.
    fn get(&self, index: usize) -> Option<&'a str> {
        self.parameters.get(index).copied()
    }

    /// `$parameters[$index] !== 'nil'`.
    fn is_not_nil(&self, index: usize) -> bool {
        self.get(index) != Some("nil")
    }

    /// `$parameters[$index] ?? 0` assigned to an `int` property.
    fn int_or_zero(
        &self,
        properties: Properties,
        index: usize,
        property: &str,
    ) -> Result<i64, Error> {
        match self.get(index) {
            None => Ok(0),
            value => properties.int(value, property),
        }
    }

    /// `Guid::createFromGuidString($parameters[$index])`.
    fn guid(&self, index: usize) -> Result<Option<Guid<'a>>, Error> {
        Guid::create_from_guid_string(self.get(index).unwrap_or_default())
    }

    /// The miss type GUID the `_MISSED` formats start with.
    fn miss_type(&self) -> Result<Guid<'a>, Error> {
        self.guid(0)?
            .ok_or_else(|| Error::UnknownMissType(self.get(0).unwrap_or_default().to_string()))
    }

    /// `DamageV20::setParameters()`, after the parameter count check.
    fn damage(&self, damage_type: Option<&'a str>) -> Result<Damage<'a>, Error> {
        let properties = Properties(DAMAGE_V20);
        let int = |index, property| properties.int(self.get(index), property);
        let int_or_nil = |index, property| match self.get(index) {
            Some("nil") => Ok(0),
            value => properties.int(value, property),
        };

        Ok(Damage {
            amount: int(0, "amount")?,
            raw_amount: int(1, "rawAmount")?,
            over_kill: int(2, "overKill")?,
            school: int(3, "school")?,
            resisted: int_or_nil(4, "resisted")?,
            blocked: int_or_nil(5, "blocked")?,
            absorbed: int_or_nil(6, "absorbed")?,
            critical: self.is_not_nil(7),
            glancing: self.is_not_nil(8),
            crushing: self.is_not_nil(9),
            damage_type,
        })
    }

    fn damage_support(&self) -> Result<DamageSupport<'a>, Error> {
        Ok(DamageSupport {
            damage: self.damage(None)?,
            support_guid: self.guid(10)?,
        })
    }

    /// `DamageV20` for the `V20` formats, `DamageV22` (with the damage type) for `V22`.
    fn versioned_damage(&self, is_v22: bool) -> Result<Damage<'a>, Error> {
        let damage = self.damage(None)?;

        Ok(Damage {
            damage_type: if is_v22 { self.get(10) } else { None },
            ..damage
        })
    }

    fn missed_v20(&self) -> Result<Missed<'a>, Error> {
        let properties = Properties(suffix_class!("Missed\\V20\\MissedV20"));

        Ok(Missed {
            miss_type: self.miss_type()?,
            off_hand: self.is_not_nil(1),
            amount_missed: self.int_or_zero(properties, 2, "amountMissed")?,
            amount_total: self.int_or_zero(properties, 3, "amountTotal")?,
            critical: self.get(4).unwrap_or("nil") != "nil",
            damage_type: None,
        })
    }

    fn missed_v22(&self) -> Result<Missed<'a>, Error> {
        let properties = Properties(suffix_class!("Missed\\V22\\MissedV22"));
        let miss_type = self.miss_type()?;
        let off_hand = self.is_not_nil(1);

        let (amount_missed, amount_total, critical, damage_type) = match self.get(2) {
            None | Some("ST" | "AOE") => (0, 0, false, self.get(2)),
            amount_missed if matches!(miss_type, Guid::Block(_) | Guid::Resist(_)) => (
                properties.int(amount_missed, "amountMissed")?,
                0,
                false,
                self.get(3),
            ),
            amount_missed => (
                properties.int(amount_missed, "amountMissed")?,
                properties.int(self.get(3), "amountTotal")?,
                self.is_not_nil(4),
                self.get(5),
            ),
        };

        Ok(Missed {
            miss_type,
            off_hand,
            amount_missed,
            amount_total,
            critical,
            damage_type,
        })
    }

    fn missed_v9_sod(&self) -> Result<Missed<'a>, Error> {
        let properties = Properties(suffix_class!("Missed\\V9SoD\\MissedV9SoD"));
        let miss_type = self.miss_type()?;
        let off_hand = self.is_not_nil(1);

        let (amount_missed, amount_total, damage_type) = match self.get(2) {
            None | Some("ST" | "AOE") => (0, 0, self.get(2)),
            damage_type if matches!(miss_type, Guid::Block(_) | Guid::Resist(_)) => {
                (0, 0, damage_type)
            }
            amount_missed => (
                properties.int(amount_missed, "amountMissed")?,
                self.int_or_zero(properties, 3, "amountTotal")?,
                self.get(4),
            ),
        };

        Ok(Missed {
            miss_type,
            off_hand,
            amount_missed,
            amount_total,
            critical: false,
            damage_type,
        })
    }

    fn heal(&self) -> Result<Heal, Error> {
        let properties = Properties(suffix_class!("Heal"));
        let int = |index, property| properties.int(self.get(index), property);

        Ok(Heal {
            amount: int(0, "amount")?,
            base_amount: int(1, "baseAmount")?,
            over_healing: int(2, "overHealing")?,
            absorbed: int(3, "absorbed")?,
            critical: self.is_not_nil(4),
        })
    }

    fn heal_absorbed(&self) -> Result<HealAbsorbed<'a>, Error> {
        let properties = Properties(suffix_class!("HealAbsorbed"));
        let string = |index, property| properties.string(self.get(index), property);

        Ok(HealAbsorbed {
            extra_guid: self.guid(0)?,
            extra_name: string(1, "extraName")?,
            extra_flags: string(2, "extraFlags")?,
            extra_raid_flags: string(3, "extraRaidFlags")?,
            extra_spell_id: properties.int(self.get(4), "extraSpellId")?,
            extra_spell_name: string(5, "extraSpellName")?,
            extra_school: string(6, "extraSchool")?,
            absorbed_amount: properties.int(self.get(7), "absorbedAmount")?,
            total_amount: match self.get(8) {
                None => None,
                total_amount => Some(properties.int(total_amount, "totalAmount")?),
            },
        })
    }

    fn energize_v9(&self) -> Result<Energize, Error> {
        let properties = Properties(suffix_class!("Energize\\V9\\EnergizeV9"));
        let amount = properties.float(self.get(0), "amount")?;
        let power_type = properties.int(self.get(1), "powerType")?;
        let over_energize = match self.get(2) {
            None => 0.0,
            over_energize => properties.float(over_energize, "overEnergize")?,
        };

        Ok(Energize {
            amount,
            over_energize,
            power_type,
            max_power: Some(self.int_or_zero(properties, 3, "maxPower")?),
        })
    }

    fn energize_v22(&self) -> Result<Energize, Error> {
        let properties = Properties(suffix_class!("Energize\\V22\\EnergizeV22"));

        Ok(Energize {
            amount: properties.float(self.get(0), "amount")?,
            over_energize: properties.float(self.get(1), "overEnergize")?,
            power_type: properties.int(self.get(2), "powerType")?,
            max_power: match self.get(3) {
                None => None,
                max_power => Some(properties.int(max_power, "maxPower")?),
            },
        })
    }

    /// `(int)$parameters[$index]`.
    fn int_cast(&self, index: usize) -> i64 {
        self.get(index).map_or(0, int_cast)
    }

    fn leech(&self) -> Leech {
        Leech {
            amount: self.int_cast(0),
            power_type: self.int_cast(1),
            extra_amount: self.int_cast(2),
        }
    }

    fn extra_spell(&self, class: &'static str) -> Result<ExtraSpell<'a>, Error> {
        let properties = Properties(class);

        Ok(ExtraSpell {
            extra_spell_id: properties.int(self.get(0), "extraSpellId")?,
            extra_spell_name: properties.string(self.get(1), "extraSpellName")?,
            extra_school: properties.int(self.get(2), "extraSchool")?,
        })
    }

    fn extra_spell_aura(&self, class: &'static str) -> Result<ExtraSpellAura<'a>, Error> {
        let extra_spell = self.extra_spell(class)?;

        Ok(ExtraSpellAura {
            extra_spell,
            aura_type: Properties(class).string(self.get(3), "auraType")?,
        })
    }

    /// `AuraBase::setParameters()`, plus the unknown value of the `V22_1` formats, whose class is
    /// `unknown_class`.
    fn aura(&self, unknown_class: Option<&'static str>) -> Result<Aura<'a>, Error> {
        let properties = Properties(AURA_BASE);
        let aura_type = properties.string(self.get(0), "auraType")?;
        let amount = properties.nullable_int(self.get(1), "amount")?;
        let unknown = match unknown_class {
            Some(class) => Properties(class).nullable_int(self.get(2), "unknown")?,
            None => None,
        };

        Ok(Aura {
            aura_type,
            amount,
            unknown,
        })
    }
}

impl<'a> SuffixData<'a> {
    /// `Suffix::setParameters()` of the suffix's class: every parameter after the prefix (and the
    /// advanced data).
    pub fn from_parameters(suffix: Suffix, parameters: &[&'a str]) -> Result<Self, Error> {
        let (class, parameter_count, optional_parameter_count) = class_and_counts(suffix);
        validate_parameter_count(
            class,
            parameters.len(),
            parameter_count,
            optional_parameter_count,
        )?;
        let parameters = Parameters { parameters };
        let properties = Properties(class);

        Ok(match suffix {
            Suffix::DamageLandedSupport(format) => {
                SuffixData::DamageLandedSupport(format, parameters.damage_support()?)
            }
            Suffix::DamageLanded(format) => SuffixData::DamageLanded(
                format,
                parameters.versioned_damage(format == DamageLandedFormat::V22)?,
            ),
            Suffix::DamageSupport(format) => {
                SuffixData::DamageSupport(format, parameters.damage_support()?)
            }
            Suffix::DurabilityDamageAll => SuffixData::DurabilityDamageAll,
            Suffix::DurabilityDamage => SuffixData::DurabilityDamage(DurabilityDamage {
                item_id: parameters.int_cast(0),
                item_name: properties.string(parameters.get(1), "itemName")?,
            }),
            Suffix::Damage(format) => SuffixData::Damage(
                format,
                parameters.versioned_damage(format == DamageFormat::V22)?,
            ),
            Suffix::Missed(format) => SuffixData::Missed(
                format,
                match format {
                    MissedFormat::V9SoD => parameters.missed_v9_sod()?,
                    MissedFormat::V20 => parameters.missed_v20()?,
                    MissedFormat::V22 => parameters.missed_v22()?,
                },
            ),
            Suffix::HealAbsorbed => SuffixData::HealAbsorbed(parameters.heal_absorbed()?),
            Suffix::HealSupport => SuffixData::HealSupport(HealSupport {
                heal: parameters.heal()?,
                support_guid: parameters.guid(5)?,
            }),
            Suffix::Heal => SuffixData::Heal(parameters.heal()?),
            Suffix::Absorbed => SuffixData::Absorbed,
            Suffix::Energize(format) => SuffixData::Energize(
                format,
                match format {
                    EnergizeFormat::V9 => parameters.energize_v9()?,
                    EnergizeFormat::V22 => parameters.energize_v22()?,
                },
            ),
            Suffix::Drain => SuffixData::Drain(Drain {
                leech: parameters.leech(),
                max_power: parameters.get(3).map(int_cast),
            }),
            Suffix::Leech => SuffixData::Leech(parameters.leech()),
            Suffix::EmpowerInterrupt => SuffixData::EmpowerInterrupt(EmpowerLevel {
                power_level: parameters.int_cast(0),
            }),
            Suffix::Interrupt => SuffixData::Interrupt(parameters.extra_spell(SPELL_BASE)?),
            Suffix::DispelFailed => SuffixData::DispelFailed(parameters.extra_spell(SPELL_BASE)?),
            Suffix::Dispel => SuffixData::Dispel(spell_target(&parameters)?),
            Suffix::Stolen => SuffixData::Stolen(spell_target(&parameters)?),
            Suffix::ExtraAttacks => SuffixData::ExtraAttacks(ExtraAttacks {
                amount: properties.int(parameters.get(0), "amount")?,
            }),
            Suffix::AuraApplied(format) => SuffixData::AuraApplied(
                format,
                parameters.aura(match format {
                    AuraAppliedFormat::V22 => None,
                    AuraAppliedFormat::V22_1 => Some(class),
                })?,
            ),
            Suffix::AuraRemoved(format) => SuffixData::AuraRemoved(
                format,
                parameters.aura(match format {
                    AuraRemovedFormat::V22 => None,
                    AuraRemovedFormat::V22_1 => Some(class),
                })?,
            ),
            Suffix::AuraAppliedDose => SuffixData::AuraAppliedDose(parameters.aura(None)?),
            Suffix::AuraRemovedDose => SuffixData::AuraRemovedDose(parameters.aura(None)?),
            Suffix::AuraRefresh => SuffixData::AuraRefresh(parameters.aura(None)?),
            Suffix::AuraBrokenSpell => {
                SuffixData::AuraBrokenSpell(parameters.extra_spell_aura(class)?)
            }
            Suffix::AuraBroken => SuffixData::AuraBroken(parameters.aura(None)?),
            Suffix::CastStart => SuffixData::CastStart,
            Suffix::CastSuccess => SuffixData::CastSuccess,
            Suffix::CastFailed => SuffixData::CastFailed(CastFailed {
                failed_type: properties.string(parameters.get(0), "failedType")?,
            }),
            Suffix::Instakill => SuffixData::Instakill(Instakill {
                unconscious_on_death: parameters.get(0).map(bool_cast),
            }),
            Suffix::Create => SuffixData::Create,
            Suffix::Summon => SuffixData::Summon,
            Suffix::EmpowerStart => SuffixData::EmpowerStart,
            Suffix::EmpowerEnd => SuffixData::EmpowerEnd(EmpowerLevel {
                power_level: parameters.int_cast(0),
            }),
        })
    }

    /// The suffix, with its format where it has one.
    pub fn kind(&self) -> Suffix {
        match self {
            SuffixData::DamageLandedSupport(format, _) => Suffix::DamageLandedSupport(*format),
            SuffixData::DamageLanded(format, _) => Suffix::DamageLanded(*format),
            SuffixData::DamageSupport(format, _) => Suffix::DamageSupport(*format),
            SuffixData::DurabilityDamageAll => Suffix::DurabilityDamageAll,
            SuffixData::DurabilityDamage(_) => Suffix::DurabilityDamage,
            SuffixData::Damage(format, _) => Suffix::Damage(*format),
            SuffixData::Missed(format, _) => Suffix::Missed(*format),
            SuffixData::HealAbsorbed(_) => Suffix::HealAbsorbed,
            SuffixData::HealSupport(_) => Suffix::HealSupport,
            SuffixData::Heal(_) => Suffix::Heal,
            SuffixData::Absorbed => Suffix::Absorbed,
            SuffixData::Energize(format, _) => Suffix::Energize(*format),
            SuffixData::Drain(_) => Suffix::Drain,
            SuffixData::Leech(_) => Suffix::Leech,
            SuffixData::EmpowerInterrupt(_) => Suffix::EmpowerInterrupt,
            SuffixData::Interrupt(_) => Suffix::Interrupt,
            SuffixData::DispelFailed(_) => Suffix::DispelFailed,
            SuffixData::Dispel(_) => Suffix::Dispel,
            SuffixData::Stolen(_) => Suffix::Stolen,
            SuffixData::ExtraAttacks(_) => Suffix::ExtraAttacks,
            SuffixData::AuraApplied(format, _) => Suffix::AuraApplied(*format),
            SuffixData::AuraRemoved(format, _) => Suffix::AuraRemoved(*format),
            SuffixData::AuraAppliedDose(_) => Suffix::AuraAppliedDose,
            SuffixData::AuraRemovedDose(_) => Suffix::AuraRemovedDose,
            SuffixData::AuraRefresh(_) => Suffix::AuraRefresh,
            SuffixData::AuraBrokenSpell(_) => Suffix::AuraBrokenSpell,
            SuffixData::AuraBroken(_) => Suffix::AuraBroken,
            SuffixData::CastStart => Suffix::CastStart,
            SuffixData::CastSuccess => Suffix::CastSuccess,
            SuffixData::CastFailed(_) => Suffix::CastFailed,
            SuffixData::Instakill(_) => Suffix::Instakill,
            SuffixData::Create => Suffix::Create,
            SuffixData::Summon => Suffix::Summon,
            SuffixData::EmpowerStart => Suffix::EmpowerStart,
            SuffixData::EmpowerEnd(_) => Suffix::EmpowerEnd,
        }
    }

    /// The short PHP class name, e.g. `Heal` or `DamageV22`.
    pub fn class_name(&self) -> &'static str {
        self.kind().class_name()
    }

    /// The damage of every suffix whose PHP class is a `DamageV20`: the damage, damage landed and
    /// (landed) support suffixes.
    pub fn damage(&self) -> Option<&Damage<'a>> {
        match self {
            SuffixData::DamageLanded(_, damage) | SuffixData::Damage(_, damage) => Some(damage),
            SuffixData::DamageLandedSupport(_, support) | SuffixData::DamageSupport(_, support) => {
                Some(&support.damage)
            }
            _ => None,
        }
    }

    /// The aura of every suffix whose PHP class is an `AuraBase`.
    pub fn aura(&self) -> Option<&Aura<'a>> {
        match self {
            SuffixData::AuraApplied(_, aura)
            | SuffixData::AuraRemoved(_, aura)
            | SuffixData::AuraAppliedDose(aura)
            | SuffixData::AuraRemovedDose(aura)
            | SuffixData::AuraRefresh(aura)
            | SuffixData::AuraBroken(aura) => Some(aura),
            _ => None,
        }
    }
}

/// `SpellTargetBase::setParameters()`: its extra spell fields are `SpellBase`'s.
fn spell_target<'a>(parameters: &Parameters<'_, 'a>) -> Result<ExtraSpellAura<'a>, Error> {
    let extra_spell = parameters.extra_spell(SPELL_BASE)?;

    Ok(ExtraSpellAura {
        extra_spell,
        aura_type: Properties(suffix_class!("SpellTargetBase"))
            .string(parameters.get(3), "auraType")?,
    })
}
