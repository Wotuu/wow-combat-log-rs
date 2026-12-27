//! The events a line parses into, and the prefix/suffix lookup of combat event names.

use crate::advanced::AdvancedData;
use crate::error::Error;
use crate::format::{
    AdvancedDataFormat, AuraAppliedFormat, AuraRemovedFormat, DamageFormat, DamageLandedFormat,
    DamageLandedSupportFormat, DamageShieldFormat, DamageShieldMissedFormat, DamageSplitFormat,
    DamageSupportFormat, EnergizeFormat, EnvironmentalDamageFormat, Format, MissedFormat,
    SpellAbsorbedFormat, SpellAbsorbedSupportFormat,
};
use crate::generic_data::GenericData;
use crate::prefix::PrefixData;
use crate::special::{
    self, ChallengeModeEnd, ChallengeModeStart, CombatantInfo, Emote, Enchant, EncounterEnd,
    EncounterStart, MapChange, RioLogVersion, SpellResurrect, Stagger, UnitDied, UnitDissipates,
    Unparsed, WorldMarkerPlaced, WorldMarkerRemoved, ZoneChange,
};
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

/// A special event: one that is not a prefix/suffix pair. `D` is its typed data, see
/// [`crate::special`].
#[derive(Debug, Clone, PartialEq)]
pub struct SpecialEvent<'a, D> {
    pub base: BaseEvent<'a>,
    pub data: D,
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

/// A parsed line. One variant per PHP event class, named alike; a versioned special event's
/// format names its PHP class.
// Boxing the large variants would allocate for every combat event line.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum Event<'a> {
    CombatLogVersion(SpecialEvent<'a, special::CombatLogVersion<'a>>),
    ZoneChange(SpecialEvent<'a, ZoneChange<'a>>),
    MapChange(SpecialEvent<'a, MapChange<'a>>),
    ChallengeModeStart(SpecialEvent<'a, ChallengeModeStart<'a>>),
    ChallengeModeEnd(SpecialEvent<'a, ChallengeModeEnd<'a>>),
    PartyKill(SpecialEvent<'a, UnitDied<'a>>),
    UnitDestroyed(SpecialEvent<'a, UnitDied<'a>>),
    UnitDied(SpecialEvent<'a, UnitDied<'a>>),
    UnitDissipates(SpecialEvent<'a, UnitDissipates>),
    SpellResurrect(SpecialEvent<'a, SpellResurrect<'a>>),
    Emote(SpecialEvent<'a, Emote<'a>>),
    EnchantApplied(SpecialEvent<'a, Enchant<'a>>),
    EnchantRemoved(SpecialEvent<'a, Enchant<'a>>),
    WorldMarkerPlaced(SpecialEvent<'a, WorldMarkerPlaced>),
    WorldMarkerRemoved(SpecialEvent<'a, WorldMarkerRemoved>),
    StaggerClear(SpecialEvent<'a, Stagger<'a>>),
    StaggerPrevented(SpecialEvent<'a, Stagger<'a>>),
    RioLogVersion(SpecialEvent<'a, RioLogVersion<'a>>),
    DamageShieldMissed(SpecialEvent<'a, Unparsed<'a, DamageShieldMissedFormat>>),
    DamageShield(SpecialEvent<'a, Unparsed<'a, DamageShieldFormat>>),
    DamageSplit(SpecialEvent<'a, Unparsed<'a, DamageSplitFormat>>),
    EncounterStart(SpecialEvent<'a, EncounterStart<'a>>),
    EncounterEnd(SpecialEvent<'a, EncounterEnd<'a>>),
    SpellAbsorbedSupport(SpecialEvent<'a, Unparsed<'a, SpellAbsorbedSupportFormat>>),
    SpellAbsorbed(SpecialEvent<'a, Unparsed<'a, SpellAbsorbedFormat>>),
    EnvironmentalDamage(SpecialEvent<'a, Unparsed<'a, EnvironmentalDamageFormat>>),
    CombatantInfo(SpecialEvent<'a, CombatantInfo<'a>>),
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
    /// The special event for a name in [`SPECIAL_EVENT_ALL`], a combat event for any other name:
    /// `CombatLogEntry::parseEvent()` after the line is split, or a PHP builder's `create()`.
    pub fn create(base: BaseEvent<'a>, parameters: Vec<&'a str>) -> Result<Self, Error> {
        Self::from_parameters(base, &parameters)
    }

    /// [`Event::create`] without taking the parameters: only an [`Unparsed`] event keeps them.
    pub(crate) fn from_parameters(
        base: BaseEvent<'a>,
        parameters: &[&'a str],
    ) -> Result<Self, Error> {
        let version = base.combat_log_version;
        let raw_event = base.raw_event;
        macro_rules! special {
            ($data:expr $(,)?) => {
                SpecialEvent { base, data: $data }
            };
        }
        let p = parameters;

        let event_name = base.event_name;
        Ok(match event_name {
            "COMBAT_LOG_VERSION" => {
                Event::CombatLogVersion(special!(special::CombatLogVersion::from_parameters(p)?))
            }
            "ZONE_CHANGE" => Event::ZoneChange(special!(ZoneChange::from_parameters(p)?)),
            "MAP_CHANGE" => Event::MapChange(special!(MapChange::from_parameters(p)?)),
            "CHALLENGE_MODE_START" => {
                Event::ChallengeModeStart(special!(ChallengeModeStart::from_parameters(p)?))
            }
            "CHALLENGE_MODE_END" => {
                Event::ChallengeModeEnd(special!(ChallengeModeEnd::from_parameters(p)?))
            }
            "PARTY_KILL" => Event::PartyKill(special!(UnitDied::from_parameters(
                UnitDied::PARTY_KILL_CLASS,
                p,
            )?)),
            "UNIT_DESTROYED" => Event::UnitDestroyed(special!(UnitDied::from_parameters(
                UnitDied::UNIT_DESTROYED_CLASS,
                p,
            )?)),
            "UNIT_DIED" => {
                Event::UnitDied(special!(UnitDied::from_parameters(UnitDied::CLASS, p)?))
            }
            "UNIT_DISSIPATES" => {
                Event::UnitDissipates(special!(UnitDissipates::from_parameters(p)?))
            }
            "SPELL_RESURRECT" => {
                Event::SpellResurrect(special!(SpellResurrect::from_parameters(p)?))
            }
            "EMOTE" => Event::Emote(special!(Emote::from_parameters(p, raw_event)?)),
            "ENCHANT_APPLIED" => Event::EnchantApplied(special!(Enchant::from_parameters(
                Enchant::APPLIED_CLASS,
                p,
            )?)),
            "ENCHANT_REMOVED" => Event::EnchantRemoved(special!(Enchant::from_parameters(
                Enchant::REMOVED_CLASS,
                p,
            )?)),
            "WORLD_MARKER_PLACED" => {
                Event::WorldMarkerPlaced(special!(WorldMarkerPlaced::from_parameters(p)?))
            }
            "WORLD_MARKER_REMOVED" => {
                Event::WorldMarkerRemoved(special!(WorldMarkerRemoved::from_parameters(p)?))
            }
            "STAGGER_CLEAR" => Event::StaggerClear(special!(Stagger::from_clear_parameters(p)?)),
            "STAGGER_PREVENTED" => {
                Event::StaggerPrevented(special!(Stagger::from_prevented_parameters(p)?))
            }
            "RIO_LOG_VERSION" => Event::RioLogVersion(special!(RioLogVersion::from_parameters(p)?)),
            "DAMAGE_SHIELD_MISSED" => Event::DamageShieldMissed(special!(
                Unparsed::from_parameters(Format::resolve(version)?, p.to_vec())?,
            )),
            "DAMAGE_SHIELD" => Event::DamageShield(special!(Unparsed::from_parameters(
                Format::resolve(version)?,
                p.to_vec(),
            )?)),
            "DAMAGE_SPLIT" => Event::DamageSplit(special!(Unparsed::from_parameters(
                Format::resolve(version)?,
                p.to_vec(),
            )?)),
            "ENCOUNTER_START" => Event::EncounterStart(special!(EncounterStart::from_parameters(
                Format::resolve(version)?,
                p,
            )?)),
            "ENCOUNTER_END" => Event::EncounterEnd(special!(EncounterEnd::from_parameters(
                Format::resolve(version)?,
                p,
            )?)),
            "SPELL_ABSORBED_SUPPORT" => Event::SpellAbsorbedSupport(special!(
                Unparsed::from_parameters(Format::resolve(version)?, p.to_vec())?,
            )),
            "SPELL_ABSORBED" => Event::SpellAbsorbed(special!(Unparsed::from_parameters(
                Format::resolve(version)?,
                p.to_vec(),
            )?)),
            "ENVIRONMENTAL_DAMAGE" => Event::EnvironmentalDamage(special!(
                Unparsed::from_parameters(Format::resolve(version)?, p.to_vec())?,
            )),
            "COMBATANT_INFO" => Event::CombatantInfo(special!(CombatantInfo::from_parameters(
                Format::resolve(version)?,
                p,
            )?)),
            _ => Event::create_combat(base, parameters)?,
        })
    }

    /// A prefix/suffix combat event; advanced when it has more than 23 parameters.
    ///
    /// The generic data, prefix, advanced data and suffix each take their share of the parameters
    /// in that order, and each is resolved and validated before the next one is looked up, as in
    /// `CombatLogEvent::setParameters()`.
    fn create_combat(base: BaseEvent<'a>, parameters: &[&'a str]) -> Result<Self, Error> {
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
            Event::CombatLogVersion(event) => &event.base,
            Event::ZoneChange(event) => &event.base,
            Event::MapChange(event) => &event.base,
            Event::ChallengeModeStart(event) => &event.base,
            Event::ChallengeModeEnd(event) => &event.base,
            Event::PartyKill(event) | Event::UnitDestroyed(event) | Event::UnitDied(event) => {
                &event.base
            }
            Event::UnitDissipates(event) => &event.base,
            Event::SpellResurrect(event) => &event.base,
            Event::Emote(event) => &event.base,
            Event::EnchantApplied(event) | Event::EnchantRemoved(event) => &event.base,
            Event::WorldMarkerPlaced(event) => &event.base,
            Event::WorldMarkerRemoved(event) => &event.base,
            Event::StaggerClear(event) | Event::StaggerPrevented(event) => &event.base,
            Event::RioLogVersion(event) => &event.base,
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
            Event::DamageShieldMissed(event) => event.data.format.class_name(),
            Event::DamageShield(event) => event.data.format.class_name(),
            Event::DamageSplit(event) => event.data.format.class_name(),
            Event::EncounterStart(event) => event.data.format.class_name(),
            Event::EncounterEnd(event) => event.data.format.class_name(),
            Event::SpellAbsorbedSupport(event) => event.data.format.class_name(),
            Event::SpellAbsorbed(event) => event.data.format.class_name(),
            Event::EnvironmentalDamage(event) => event.data.format.class_name(),
            Event::CombatantInfo(event) => event.data.format.class_name(),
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
        // Four bytes rule out most names without a string comparison
        let start = event_name.as_bytes().first_chunk::<4>();
        Self::BY_NAME
            .iter()
            .find(|(prefix, _)| {
                prefix.as_bytes().first_chunk() == start && event_name.starts_with(prefix)
            })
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl SuffixKind {
    fn from_event_name(event_name: &str) -> Option<Self> {
        // Four bytes rule out most names without a string comparison
        let end = event_name.as_bytes().last_chunk::<4>();
        Suffix::BY_NAME
            .iter()
            .find(|(suffix, _)| {
                suffix.as_bytes().last_chunk() == end && event_name.ends_with(suffix)
            })
            .map(|&(_, kind)| kind)
    }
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
        let kind = SuffixKind::from_event_name(event_name)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::{random_strings, with_one_change};

    #[test]
    fn from_event_name_given_any_name_finds_the_first_prefix_and_suffix_that_fit() {
        let mut names: Vec<String> = Vec::new();
        for prefix in Prefix::ALL_NAMES {
            names.extend(with_one_change(prefix));
            for (suffix, _) in Suffix::BY_NAME {
                names.push(format!("{prefix}_{suffix}"));
            }
        }
        for (suffix, _) in Suffix::BY_NAME {
            names.extend(with_one_change(suffix));
        }
        names.extend(random_strings(
            &[
                "SPELL", "SWING", "_", "HEAL", "EAL", "AURA", "DAMAGE", "é", "E",
            ],
            5,
            20_000,
        ));

        for name in &names {
            let prefix = Prefix::BY_NAME
                .iter()
                .find(|(prefix, _)| name.starts_with(prefix));
            assert_eq!(
                Prefix::from_event_name(name).ok(),
                prefix.map(|&(_, prefix)| prefix),
                "{name:?}"
            );

            let suffix = Suffix::BY_NAME
                .iter()
                .find(|(suffix, _)| name.ends_with(suffix));
            assert_eq!(
                SuffixKind::from_event_name(name),
                suffix.map(|&(_, kind)| kind),
                "{name:?}"
            );
        }
    }
}
