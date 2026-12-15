//! The events a line parses into, and the prefix/suffix lookup of combat event names.
//!
//! The special events' payloads are placeholders that keep the raw parameters; their typed fields
//! follow in the port of the special events.

use crate::advanced::AdvancedData;
use crate::error::Error;
use crate::format::{
    AdvancedDataFormat, AuraAppliedFormat, AuraRemovedFormat, CombatantInfoFormat, DamageFormat,
    DamageLandedFormat, DamageLandedSupportFormat, DamageShieldFormat, DamageShieldMissedFormat,
    DamageSplitFormat, DamageSupportFormat, EncounterEndFormat, EncounterStartFormat,
    EnergizeFormat, EnvironmentalDamageFormat, Format, MissedFormat, SpellAbsorbedFormat,
    SpellAbsorbedSupportFormat,
};
use crate::generic_data::GenericData;
use crate::prefix::PrefixData;
use crate::suffix::SuffixData;
use crate::timestamp::Timestamp;

/// What every event has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseEvent<'a> {
    combat_log_version: i64,
    timestamp: Timestamp<'a>,
    event_name: &'a str,
    raw_event: &'a str,
}

impl<'a> BaseEvent<'a> {
    pub fn new(
        combat_log_version: i64,
        timestamp: Timestamp<'a>,
        event_name: &'a str,
        raw_event: &'a str,
    ) -> Self {
        BaseEvent {
            combat_log_version,
            timestamp,
            event_name,
            raw_event,
        }
    }

    pub fn combat_log_version(&self) -> i64 {
        self.combat_log_version
    }

    pub fn timestamp(&self) -> &Timestamp<'a> {
        &self.timestamp
    }

    pub fn event_name(&self) -> &'a str {
        self.event_name
    }

    pub fn raw_event(&self) -> &'a str {
        self.raw_event
    }
}

/// A special event: one that is not a prefix/suffix pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecialEvent<'a> {
    pub base: BaseEvent<'a>,
    /// The parameters after the event name.
    pub parameters: Vec<&'a str>,
}

/// A special event whose format depends on the combat log version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionedSpecialEvent<'a, F> {
    pub base: BaseEvent<'a>,
    pub format: F,
    /// The parameters after the event name.
    pub parameters: Vec<&'a str>,
}

/// A prefix/suffix combat event, such as `SPELL_DAMAGE`.
#[derive(Debug, Clone, PartialEq)]
pub struct CombatLogEvent<'a> {
    pub base: BaseEvent<'a>,
    pub generic_data: GenericData<'a>,
    pub prefix: PrefixData<'a>,
    pub suffix: SuffixData<'a>,
}

/// A prefix/suffix combat event written with advanced combat logging on: more than 23
/// parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct AdvancedCombatLogEvent<'a> {
    pub base: BaseEvent<'a>,
    pub generic_data: GenericData<'a>,
    pub prefix: PrefixData<'a>,
    pub advanced_data: AdvancedData<'a>,
    pub suffix: SuffixData<'a>,
}

/// A parsed line. One variant per PHP event class, named alike.
// Boxing the large variants would allocate for every combat event line.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Event<'a> {
    CombatLogVersion(SpecialEvent<'a>),
    ZoneChange(SpecialEvent<'a>),
    MapChange(SpecialEvent<'a>),
    ChallengeModeStart(SpecialEvent<'a>),
    ChallengeModeEnd(SpecialEvent<'a>),
    PartyKill(SpecialEvent<'a>),
    UnitDestroyed(SpecialEvent<'a>),
    UnitDied(SpecialEvent<'a>),
    UnitDissipates(SpecialEvent<'a>),
    SpellResurrect(SpecialEvent<'a>),
    Emote(SpecialEvent<'a>),
    EnchantApplied(SpecialEvent<'a>),
    EnchantRemoved(SpecialEvent<'a>),
    WorldMarkerPlaced(SpecialEvent<'a>),
    WorldMarkerRemoved(SpecialEvent<'a>),
    StaggerClear(SpecialEvent<'a>),
    StaggerPrevented(SpecialEvent<'a>),
    RioLogVersion(SpecialEvent<'a>),
    DamageShieldMissed(VersionedSpecialEvent<'a, DamageShieldMissedFormat>),
    DamageShield(VersionedSpecialEvent<'a, DamageShieldFormat>),
    DamageSplit(VersionedSpecialEvent<'a, DamageSplitFormat>),
    EncounterStart(VersionedSpecialEvent<'a, EncounterStartFormat>),
    EncounterEnd(VersionedSpecialEvent<'a, EncounterEndFormat>),
    SpellAbsorbedSupport(VersionedSpecialEvent<'a, SpellAbsorbedSupportFormat>),
    SpellAbsorbed(VersionedSpecialEvent<'a, SpellAbsorbedFormat>),
    EnvironmentalDamage(VersionedSpecialEvent<'a, EnvironmentalDamageFormat>),
    CombatantInfo(VersionedSpecialEvent<'a, CombatantInfoFormat>),
    CombatLogEvent(CombatLogEvent<'a>),
    AdvancedCombatLogEvent(AdvancedCombatLogEvent<'a>),
}

/// Every special event name, in the PHP package's `SPECIAL_EVENT_ALL` order.
pub const SPECIAL_EVENT_ALL: [&str; 27] = [
    "COMBAT_LOG_VERSION",
    "ZONE_CHANGE",
    "MAP_CHANGE",
    "CHALLENGE_MODE_START",
    "CHALLENGE_MODE_END",
    "ENCOUNTER_START",
    "ENCOUNTER_END",
    "COMBATANT_INFO",
    "PARTY_KILL",
    "UNIT_DESTROYED",
    "UNIT_DIED",
    "UNIT_DISSIPATES",
    "SPELL_ABSORBED_SUPPORT",
    "SPELL_ABSORBED",
    "ENVIRONMENTAL_DAMAGE",
    "DAMAGE_SPLIT",
    "DAMAGE_SHIELD_MISSED",
    "DAMAGE_SHIELD",
    "SPELL_RESURRECT",
    "EMOTE",
    "ENCHANT_APPLIED",
    "ENCHANT_REMOVED",
    "WORLD_MARKER_PLACED",
    "WORLD_MARKER_REMOVED",
    "STAGGER_CLEAR",
    "STAGGER_PREVENTED",
    "RIO_LOG_VERSION",
];

impl<'a> Event<'a> {
    /// The special event for a name in [`SPECIAL_EVENT_ALL`], a combat event for any other name.
    pub(crate) fn create(base: BaseEvent<'a>, parameters: Vec<&'a str>) -> Result<Self, Error> {
        fn versioned<'a, F: Format>(
            base: BaseEvent<'a>,
            parameters: Vec<&'a str>,
        ) -> Result<VersionedSpecialEvent<'a, F>, Error> {
            Ok(VersionedSpecialEvent {
                format: F::resolve(base.combat_log_version)?,
                base,
                parameters,
            })
        }

        let special = |base, parameters| SpecialEvent { base, parameters };

        Ok(match base.event_name {
            "COMBAT_LOG_VERSION" => Event::CombatLogVersion(special(base, parameters)),
            "ZONE_CHANGE" => Event::ZoneChange(special(base, parameters)),
            "MAP_CHANGE" => Event::MapChange(special(base, parameters)),
            "CHALLENGE_MODE_START" => Event::ChallengeModeStart(special(base, parameters)),
            "CHALLENGE_MODE_END" => Event::ChallengeModeEnd(special(base, parameters)),
            "PARTY_KILL" => Event::PartyKill(special(base, parameters)),
            "UNIT_DESTROYED" => Event::UnitDestroyed(special(base, parameters)),
            "UNIT_DIED" => Event::UnitDied(special(base, parameters)),
            "UNIT_DISSIPATES" => Event::UnitDissipates(special(base, parameters)),
            "SPELL_RESURRECT" => Event::SpellResurrect(special(base, parameters)),
            "EMOTE" => Event::Emote(special(base, parameters)),
            "ENCHANT_APPLIED" => Event::EnchantApplied(special(base, parameters)),
            "ENCHANT_REMOVED" => Event::EnchantRemoved(special(base, parameters)),
            "WORLD_MARKER_PLACED" => Event::WorldMarkerPlaced(special(base, parameters)),
            "WORLD_MARKER_REMOVED" => Event::WorldMarkerRemoved(special(base, parameters)),
            "STAGGER_CLEAR" => Event::StaggerClear(special(base, parameters)),
            "STAGGER_PREVENTED" => Event::StaggerPrevented(special(base, parameters)),
            "RIO_LOG_VERSION" => Event::RioLogVersion(special(base, parameters)),
            "DAMAGE_SHIELD_MISSED" => Event::DamageShieldMissed(versioned(base, parameters)?),
            "DAMAGE_SHIELD" => Event::DamageShield(versioned(base, parameters)?),
            "DAMAGE_SPLIT" => Event::DamageSplit(versioned(base, parameters)?),
            "ENCOUNTER_START" => Event::EncounterStart(versioned(base, parameters)?),
            "ENCOUNTER_END" => Event::EncounterEnd(versioned(base, parameters)?),
            "SPELL_ABSORBED_SUPPORT" => Event::SpellAbsorbedSupport(versioned(base, parameters)?),
            "SPELL_ABSORBED" => Event::SpellAbsorbed(versioned(base, parameters)?),
            "ENVIRONMENTAL_DAMAGE" => Event::EnvironmentalDamage(versioned(base, parameters)?),
            "COMBATANT_INFO" => Event::CombatantInfo(versioned(base, parameters)?),
            _ => Event::create_combat(base, parameters)?,
        })
    }

    /// A prefix/suffix combat event; advanced when it has more than 23 parameters.
    ///
    /// The generic data, prefix, advanced data and suffix each take their share of the parameters
    /// in that order, and each is resolved and validated before the next one is looked up, as in
    /// `CombatLogEvent::setParameters()`.
    fn create_combat(base: BaseEvent<'a>, parameters: Vec<&'a str>) -> Result<Self, Error> {
        let version = base.combat_log_version;
        let slice = |offset: usize, length: Option<usize>| {
            let start = offset.min(parameters.len());
            let end = length.map_or(parameters.len(), |length| {
                (start + length).min(parameters.len())
            });
            &parameters[start..end]
        };

        let generic_data =
            GenericData::from_parameters(slice(0, Some(GenericData::PARAMETER_COUNT)))?;
        let prefix_kind = Prefix::from_event_name(base.event_name)?;
        let prefix_count = PrefixData::parameter_count(prefix_kind);
        let prefix = PrefixData::from_parameters(
            prefix_kind,
            slice(GenericData::PARAMETER_COUNT, Some(prefix_count)),
        )?;
        let offset = GenericData::PARAMETER_COUNT + prefix_count;

        if parameters.len() > 23 {
            let format = AdvancedDataFormat::resolve(version)?;
            let advanced_count = AdvancedData::parameter_count(format);
            let advanced_data =
                AdvancedData::from_parameters(format, slice(offset, Some(advanced_count)))?;
            let suffix = SuffixData::from_parameters(
                Suffix::from_event_name(version, base.event_name)?,
                slice(offset + advanced_count, None),
            )?;

            return Ok(Event::AdvancedCombatLogEvent(AdvancedCombatLogEvent {
                base,
                generic_data,
                prefix,
                advanced_data,
                suffix,
            }));
        }

        let suffix = SuffixData::from_parameters(
            Suffix::from_event_name(version, base.event_name)?,
            slice(offset, None),
        )?;

        Ok(Event::CombatLogEvent(CombatLogEvent {
            base,
            generic_data,
            prefix,
            suffix,
        }))
    }

    pub fn base(&self) -> &BaseEvent<'a> {
        match self {
            Event::CombatLogVersion(event)
            | Event::ZoneChange(event)
            | Event::MapChange(event)
            | Event::ChallengeModeStart(event)
            | Event::ChallengeModeEnd(event)
            | Event::PartyKill(event)
            | Event::UnitDestroyed(event)
            | Event::UnitDied(event)
            | Event::UnitDissipates(event)
            | Event::SpellResurrect(event)
            | Event::Emote(event)
            | Event::EnchantApplied(event)
            | Event::EnchantRemoved(event)
            | Event::WorldMarkerPlaced(event)
            | Event::WorldMarkerRemoved(event)
            | Event::StaggerClear(event)
            | Event::StaggerPrevented(event)
            | Event::RioLogVersion(event) => &event.base,
            Event::DamageShieldMissed(event) => &event.base,
            Event::DamageShield(event) => &event.base,
            Event::DamageSplit(event) => &event.base,
            Event::EncounterStart(event) => &event.base,
            Event::EncounterEnd(event) => &event.base,
            Event::SpellAbsorbedSupport(event) => &event.base,
            Event::SpellAbsorbed(event) => &event.base,
            Event::EnvironmentalDamage(event) => &event.base,
            Event::CombatantInfo(event) => &event.base,
            Event::CombatLogEvent(event) => &event.base,
            Event::AdvancedCombatLogEvent(event) => &event.base,
        }
    }

    /// The short name of the PHP class the PHP package parses this line into, e.g. `UnitDied`,
    /// `CombatantInfoV22` or `AdvancedCombatLogEvent`.
    pub fn class_name(&self) -> &'static str {
        match self {
            Event::CombatLogVersion(_) => "CombatLogVersion",
            Event::ZoneChange(_) => "ZoneChange",
            Event::MapChange(_) => "MapChange",
            Event::ChallengeModeStart(_) => "ChallengeModeStart",
            Event::ChallengeModeEnd(_) => "ChallengeModeEnd",
            Event::PartyKill(_) => "PartyKill",
            Event::UnitDestroyed(_) => "UnitDestroyed",
            Event::UnitDied(_) => "UnitDied",
            Event::UnitDissipates(_) => "UnitDissipates",
            Event::SpellResurrect(_) => "SpellResurrect",
            Event::Emote(_) => "Emote",
            Event::EnchantApplied(_) => "EnchantApplied",
            Event::EnchantRemoved(_) => "EnchantRemoved",
            Event::WorldMarkerPlaced(_) => "WorldMarkerPlaced",
            Event::WorldMarkerRemoved(_) => "WorldMarkerRemoved",
            Event::StaggerClear(_) => "StaggerClear",
            Event::StaggerPrevented(_) => "StaggerPrevented",
            Event::RioLogVersion(_) => "RioLogVersion",
            Event::DamageShieldMissed(event) => event.format.class_name(),
            Event::DamageShield(event) => event.format.class_name(),
            Event::DamageSplit(event) => event.format.class_name(),
            Event::EncounterStart(event) => event.format.class_name(),
            Event::EncounterEnd(event) => event.format.class_name(),
            Event::SpellAbsorbedSupport(event) => event.format.class_name(),
            Event::SpellAbsorbed(event) => event.format.class_name(),
            Event::EnvironmentalDamage(event) => event.format.class_name(),
            Event::CombatantInfo(event) => event.format.class_name(),
            Event::CombatLogEvent(_) => "CombatLogEvent",
            Event::AdvancedCombatLogEvent(_) => "AdvancedCombatLogEvent",
        }
    }
}

/// The prefix of a combat event name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Prefix {
    /// `SWING_DAMAGE_LANDED_SUPPORT`, which is a spell and not a swing.
    SwingDamageLandedSupport,
    Swing,
    Range,
    SpellPeriodic,
    SpellBuilding,
    Spell,
}

impl Prefix {
    /// Longest prefix first: the first one the event name starts with wins.
    const BY_NAME: [(&'static str, Prefix); 6] = [
        (
            "SWING_DAMAGE_LANDED_SUPPORT",
            Prefix::SwingDamageLandedSupport,
        ),
        ("SWING", Prefix::Swing),
        ("RANGE", Prefix::Range),
        ("SPELL_PERIODIC", Prefix::SpellPeriodic),
        ("SPELL_BUILDING", Prefix::SpellBuilding),
        ("SPELL", Prefix::Spell),
    ];

    /// Every prefix name, in lookup order.
    pub const ALL_NAMES: [&'static str; 6] = [
        Self::BY_NAME[0].0,
        Self::BY_NAME[1].0,
        Self::BY_NAME[2].0,
        Self::BY_NAME[3].0,
        Self::BY_NAME[4].0,
        Self::BY_NAME[5].0,
    ];

    pub fn from_event_name(event_name: &str) -> Result<Self, Error> {
        Self::BY_NAME
            .iter()
            .find(|(prefix, _)| event_name.starts_with(prefix))
            .map(|&(_, prefix)| prefix)
            .ok_or_else(|| Error::UnknownPrefix(event_name.to_string()))
    }

    /// The fully qualified name of PHP's `Range` prefix, which declares the spell fields.
    pub const RANGE_CLASS: &'static str = "Wotuu\\WowCombatLog\\CombatEvents\\Prefixes\\Range";

    /// The fully qualified PHP class name.
    pub fn php_class(self) -> &'static str {
        match self {
            Prefix::SwingDamageLandedSupport => {
                "Wotuu\\WowCombatLog\\CombatEvents\\Prefixes\\SwingDamageLandedSupport"
            }
            Prefix::Swing => "Wotuu\\WowCombatLog\\CombatEvents\\Prefixes\\Swing",
            Prefix::Range => Self::RANGE_CLASS,
            Prefix::SpellPeriodic => "Wotuu\\WowCombatLog\\CombatEvents\\Prefixes\\SpellPeriodic",
            Prefix::SpellBuilding => "Wotuu\\WowCombatLog\\CombatEvents\\Prefixes\\SpellBuilding",
            Prefix::Spell => "Wotuu\\WowCombatLog\\CombatEvents\\Prefixes\\Spell",
        }
    }

    /// Whether the PHP prefix class is a `Spell`.
    pub fn is_spell(self) -> bool {
        matches!(
            self,
            Prefix::Spell | Prefix::SpellPeriodic | Prefix::SpellBuilding
        )
    }

    /// The short PHP class name.
    pub fn class_name(self) -> &'static str {
        match self {
            Prefix::SwingDamageLandedSupport => "SwingDamageLandedSupport",
            Prefix::Swing => "Swing",
            Prefix::Range => "Range",
            Prefix::SpellPeriodic => "SpellPeriodic",
            Prefix::SpellBuilding => "SpellBuilding",
            Prefix::Spell => "Spell",
        }
    }
}

/// The suffix of a combat event name, with its format where that depends on the combat log
/// version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suffix {
    DamageLandedSupport(DamageLandedSupportFormat),
    DamageLanded(DamageLandedFormat),
    DamageSupport(DamageSupportFormat),
    DurabilityDamageAll,
    DurabilityDamage,
    Damage(DamageFormat),
    Missed(MissedFormat),
    HealAbsorbed,
    HealSupport,
    Heal,
    Absorbed,
    Energize(EnergizeFormat),
    Drain,
    Leech,
    EmpowerInterrupt,
    Interrupt,
    DispelFailed,
    Dispel,
    Stolen,
    ExtraAttacks,
    AuraApplied(AuraAppliedFormat),
    AuraRemoved(AuraRemovedFormat),
    AuraAppliedDose,
    AuraRemovedDose,
    AuraRefresh,
    AuraBrokenSpell,
    AuraBroken,
    CastStart,
    CastSuccess,
    CastFailed,
    Instakill,
    Create,
    Summon,
    EmpowerStart,
    EmpowerEnd,
}

/// A suffix without a format, or the format enum of one with.
#[derive(Clone, Copy)]
enum SuffixKind {
    Plain(Suffix),
    DamageLandedSupport,
    DamageLanded,
    DamageSupport,
    Damage,
    Missed,
    Energize,
    AuraApplied,
    AuraRemoved,
}

impl Suffix {
    /// In the PHP package's lookup order: the first suffix the event name ends with wins.
    const BY_NAME: [(&'static str, SuffixKind); 35] = [
        ("DAMAGE_LANDED_SUPPORT", SuffixKind::DamageLandedSupport),
        ("DAMAGE_LANDED", SuffixKind::DamageLanded),
        ("DAMAGE_SUPPORT", SuffixKind::DamageSupport),
        (
            "DURABILITY_DAMAGE_ALL",
            SuffixKind::Plain(Suffix::DurabilityDamageAll),
        ),
        (
            "DURABILITY_DAMAGE",
            SuffixKind::Plain(Suffix::DurabilityDamage),
        ),
        ("DAMAGE", SuffixKind::Damage),
        ("MISSED", SuffixKind::Missed),
        ("HEAL_ABSORBED", SuffixKind::Plain(Suffix::HealAbsorbed)),
        ("HEAL_SUPPORT", SuffixKind::Plain(Suffix::HealSupport)),
        ("HEAL", SuffixKind::Plain(Suffix::Heal)),
        ("ABSORBED", SuffixKind::Plain(Suffix::Absorbed)),
        ("ENERGIZE", SuffixKind::Energize),
        ("DRAIN", SuffixKind::Plain(Suffix::Drain)),
        ("LEECH", SuffixKind::Plain(Suffix::Leech)),
        (
            "EMPOWER_INTERRUPT",
            SuffixKind::Plain(Suffix::EmpowerInterrupt),
        ),
        ("INTERRUPT", SuffixKind::Plain(Suffix::Interrupt)),
        ("DISPEL_FAILED", SuffixKind::Plain(Suffix::DispelFailed)),
        ("DISPEL", SuffixKind::Plain(Suffix::Dispel)),
        ("STOLEN", SuffixKind::Plain(Suffix::Stolen)),
        ("EXTRA_ATTACKS", SuffixKind::Plain(Suffix::ExtraAttacks)),
        ("AURA_APPLIED", SuffixKind::AuraApplied),
        ("AURA_REMOVED", SuffixKind::AuraRemoved),
        (
            "AURA_APPLIED_DOSE",
            SuffixKind::Plain(Suffix::AuraAppliedDose),
        ),
        (
            "AURA_REMOVED_DOSE",
            SuffixKind::Plain(Suffix::AuraRemovedDose),
        ),
        ("AURA_REFRESH", SuffixKind::Plain(Suffix::AuraRefresh)),
        (
            "AURA_BROKEN_SPELL",
            SuffixKind::Plain(Suffix::AuraBrokenSpell),
        ),
        ("AURA_BROKEN", SuffixKind::Plain(Suffix::AuraBroken)),
        ("CAST_START", SuffixKind::Plain(Suffix::CastStart)),
        ("CAST_SUCCESS", SuffixKind::Plain(Suffix::CastSuccess)),
        ("CAST_FAILED", SuffixKind::Plain(Suffix::CastFailed)),
        ("INSTAKILL", SuffixKind::Plain(Suffix::Instakill)),
        ("CREATE", SuffixKind::Plain(Suffix::Create)),
        ("SUMMON", SuffixKind::Plain(Suffix::Summon)),
        ("EMPOWER_START", SuffixKind::Plain(Suffix::EmpowerStart)),
        ("EMPOWER_END", SuffixKind::Plain(Suffix::EmpowerEnd)),
    ];

    pub fn from_event_name(combat_log_version: i64, event_name: &str) -> Result<Self, Error> {
        let kind = Self::BY_NAME
            .iter()
            .find(|(suffix, _)| event_name.ends_with(suffix))
            .map(|&(_, kind)| kind)
            .ok_or_else(|| Error::UnknownSuffix(event_name.to_string()))?;

        let version = combat_log_version;
        Ok(match kind {
            SuffixKind::Plain(suffix) => suffix,
            SuffixKind::DamageLandedSupport => {
                Suffix::DamageLandedSupport(Format::resolve(version)?)
            }
            SuffixKind::DamageLanded => Suffix::DamageLanded(Format::resolve(version)?),
            SuffixKind::DamageSupport => Suffix::DamageSupport(Format::resolve(version)?),
            SuffixKind::Damage => Suffix::Damage(Format::resolve(version)?),
            SuffixKind::Missed => Suffix::Missed(Format::resolve(version)?),
            SuffixKind::Energize => Suffix::Energize(Format::resolve(version)?),
            SuffixKind::AuraApplied => Suffix::AuraApplied(Format::resolve(version)?),
            SuffixKind::AuraRemoved => Suffix::AuraRemoved(Format::resolve(version)?),
        })
    }

    /// The short PHP class name, e.g. `Heal` or `DamageV22`.
    pub fn class_name(self) -> &'static str {
        match self {
            Suffix::DamageLandedSupport(format) => format.class_name(),
            Suffix::DamageLanded(format) => format.class_name(),
            Suffix::DamageSupport(format) => format.class_name(),
            Suffix::DurabilityDamageAll => "DurabilityDamageAll",
            Suffix::DurabilityDamage => "DurabilityDamage",
            Suffix::Damage(format) => format.class_name(),
            Suffix::Missed(format) => format.class_name(),
            Suffix::HealAbsorbed => "HealAbsorbed",
            Suffix::HealSupport => "HealSupport",
            Suffix::Heal => "Heal",
            Suffix::Absorbed => "Absorbed",
            Suffix::Energize(format) => format.class_name(),
            Suffix::Drain => "Drain",
            Suffix::Leech => "Leech",
            Suffix::EmpowerInterrupt => "EmpowerInterrupt",
            Suffix::Interrupt => "Interrupt",
            Suffix::DispelFailed => "DispelFailed",
            Suffix::Dispel => "Dispel",
            Suffix::Stolen => "Stolen",
            Suffix::ExtraAttacks => "ExtraAttacks",
            Suffix::AuraApplied(format) => format.class_name(),
            Suffix::AuraRemoved(format) => format.class_name(),
            Suffix::AuraAppliedDose => "AuraAppliedDose",
            Suffix::AuraRemovedDose => "AuraRemovedDose",
            Suffix::AuraRefresh => "AuraRefresh",
            Suffix::AuraBrokenSpell => "AuraBrokenSpell",
            Suffix::AuraBroken => "AuraBroken",
            Suffix::CastStart => "CastStart",
            Suffix::CastSuccess => "CastSuccess",
            Suffix::CastFailed => "CastFailed",
            Suffix::Instakill => "Instakill",
            Suffix::Create => "Create",
            Suffix::Summon => "Summon",
            Suffix::EmpowerStart => "EmpowerStart",
            Suffix::EmpowerEnd => "EmpowerEnd",
        }
    }
}
