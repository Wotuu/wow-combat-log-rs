//! The NDJSON dump of the PHP package's `bin/wow-combat-log dump`: one JSON object per line, byte
//! for byte what the PHP tool writes, so the two parsers can be compared on any log. The format is
//! the PHP package's `docs/dump-format.md`.
//!
//! The PHP tool names every key after the getter it called (`getSourceGuid`, `isCritical`). The
//! getters of each PHP class and their order live in the generated [`schema`]; which Rust value
//! each getter name stands for lives in this module's `match` arms, so renaming the keys means
//! regenerating the schema and editing those arms, nothing else.

mod schema;

use crate::advanced::AdvancedData;
use crate::entry::CombatLogEntry;
use crate::error::Error;
use crate::event::{BaseEvent, Event};
use crate::format::Format;
use crate::generic_data::GenericData;
use crate::guid::Guid;
use crate::prefix::PrefixData;
use crate::special::{self, CombatantInfo};
use crate::string_parser::BracketedValue;
use crate::suffix::{Aura, Damage, ExtraSpell, Heal, SuffixData};
use crate::timestamp::Timestamp;
use crate::version::CombatLogVersion;

/// A PHP class as the dump sees it.
#[derive(Debug)]
pub(crate) struct Class {
    pub name: &'static str,
    /// Its getters in dump order.
    pub getters: &'static [&'static str],
    pub parameter_count: Option<i64>,
    pub optional_parameter_count: Option<i64>,
}

/// The dump of one line: the parser's result for it as the PHP tool writes it, without the
/// trailing newline.
pub fn dump_result(out: &mut String, result: Result<Option<&Event<'_>>, &Error>) {
    match result {
        Ok(Some(event)) => dump_event(out, event),
        Ok(None) => out.push_str(r#"{"event":null}"#),
        Err(error) => write_error(out, error.php_class()),
    }
}

/// Parses the lines of one file the way the PHP tool does: the version starts at the latest
/// retail build and follows every `COMBAT_LOG_VERSION` and `RIO_LOG_VERSION` line for the lines
/// after it. Use one per file.
#[derive(Debug, Clone)]
pub struct LineParser {
    combat_log_version: i64,
}

impl Default for LineParser {
    fn default() -> Self {
        LineParser {
            combat_log_version: CombatLogVersion::latest_retail(),
        }
    }
}

impl LineParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// The version the next line is parsed with.
    pub fn combat_log_version(&self) -> i64 {
        self.combat_log_version
    }

    /// Parses `line` and hands the result to `on_result`.
    pub fn parse_line<'a, R>(
        &mut self,
        line: &'a str,
        on_result: impl FnOnce(Result<Option<&Event<'a>>, &Error>) -> R,
    ) -> R {
        let mut entry = CombatLogEntry::new(line);
        let result = entry.parse_event(&[], Some(self.combat_log_version));
        if let Ok(Some(event)) = &result {
            match event {
                Event::CombatLogVersion(event) => {
                    self.combat_log_version = event.data.version_long;
                }
                Event::RioLogVersion(event) => {
                    if let Ok(version_long) = event.data.version_long() {
                        self.combat_log_version = version_long;
                    }
                }
                _ => {}
            }
        }
        on_result(result.as_ref().map(|event| *event))
    }
}

/// The dump of every line of a file's contents, each followed by `\n`.
pub fn dump_contents(contents: &str) -> String {
    let mut parser = LineParser::new();
    let mut out = String::new();
    for line in split_lines(contents) {
        parser.parse_line(line, |result| dump_result(&mut out, result));
        out.push('\n');
    }
    out
}

/// Splits a file's contents into lines the way the PHP tool does: on `\n`, dropping one `\r`
/// before it; a last line without a terminator is still a line.
pub fn split_lines(contents: &str) -> impl Iterator<Item = &str> {
    let empty = contents.is_empty();
    let contents = contents.strip_suffix('\n').unwrap_or(contents);
    contents
        .split('\n')
        .filter(move |_| !empty)
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

fn dump_event(out: &mut String, event: &Event<'_>) {
    let base = event.base();
    write_object(out, "event", event.class_name(), |getter, out| {
        if write_base(out, base, getter) {
            return true;
        }
        match event {
            Event::CombatLogVersion(event) => {
                let data = &event.data;
                match getter {
                    "getVersion" => write_int(out, data.version),
                    "isAdvancedLogEnabled" => write_bool(out, data.advanced_log_enabled),
                    "getBuildVersion" => write_str(out, data.build_version),
                    "getProjectID" => write_int(out, data.project_id),
                    "getVersionLong" => write_int(out, data.version_long),
                    _ => return false,
                }
            }
            Event::ZoneChange(event) => {
                let data = &event.data;
                match getter {
                    "getZoneId" => write_int(out, data.zone_id),
                    "getZoneName" => write_str(out, data.zone_name),
                    "getDifficultyId" => write_str(out, data.difficulty_id),
                    _ => return false,
                }
            }
            Event::MapChange(event) => {
                let data = &event.data;
                match getter {
                    "getUiMapID" => write_int(out, data.ui_map_id),
                    "getUiMapName" => write_str(out, data.ui_map_name),
                    "getXMax" => write_float(out, data.x_max),
                    "getXMin" => write_float(out, data.x_min),
                    "getYMax" => write_float(out, data.y_max),
                    "getYMin" => write_float(out, data.y_min),
                    _ => return false,
                }
            }
            Event::ChallengeModeStart(event) => {
                let data = &event.data;
                match getter {
                    "getZoneName" => write_str(out, data.zone_name),
                    "getInstanceID" => write_int(out, data.instance_id),
                    "getChallengeModeID" => write_int(out, data.challenge_mode_id),
                    "getKeystoneLevel" | "getKeyLevel" => write_int(out, data.keystone_level),
                    "getAffixIDs" => write_ints(out, &data.affix_ids),
                    _ => return false,
                }
            }
            Event::ChallengeModeEnd(event) => {
                let data = &event.data;
                match getter {
                    "getInstanceId" => write_int(out, data.instance_id),
                    "getSuccess" => write_int(out, data.success),
                    "getKeystoneLevel" => write_int(out, data.keystone_level),
                    "getTotalTimeMS" => write_int(out, data.total_time_ms),
                    "getUnknown1" => write_str(out, data.unknown1),
                    "getUnknown2" => write_str(out, data.unknown2),
                    _ => return false,
                }
            }
            Event::PartyKill(event) | Event::UnitDestroyed(event) | Event::UnitDied(event) => {
                match getter {
                    "getGenericData" => write_generic_data(out, &event.data.generic_data),
                    "isUnconsciousOnDeath" => write_bool(out, event.data.unconscious_on_death),
                    _ => return false,
                }
            }
            Event::UnitDissipates(_) => return false,
            Event::SpellResurrect(event) => {
                let data = &event.data;
                match getter {
                    "getGenericData" => write_generic_data(out, &data.generic_data),
                    "getSpellId" => write_int(out, data.spell_id),
                    "getSpellName" => write_str(out, data.spell_name),
                    "getSpellSchool" => write_str(out, data.spell_school),
                    _ => return false,
                }
            }
            Event::Emote(event) => {
                let data = &event.data;
                match getter {
                    "getSourceGuid" => write_str(out, data.source_guid),
                    "getSourceName" => write_str(out, data.source_name),
                    "getDestGuid" => write_str(out, data.dest_guid),
                    "getDestName" => write_str(out, data.dest_name),
                    "getEmoteText" => write_str(out, &data.emote_text),
                    _ => return false,
                }
            }
            Event::EnchantApplied(event) | Event::EnchantRemoved(event) => {
                let data = &event.data;
                match getter {
                    "getSpellName" => write_str(out, data.spell_name),
                    "getItemId" => write_int(out, data.item_id),
                    "getItemName" => write_str(out, data.item_name),
                    _ => return false,
                }
            }
            Event::WorldMarkerPlaced(event) => {
                let data = &event.data;
                match getter {
                    "getInstanceId" => write_int(out, data.instance_id),
                    "getMarker" => write_int(out, data.marker),
                    "getPositionX" => write_float(out, data.position_x),
                    "getPositionY" => write_float(out, data.position_y),
                    _ => return false,
                }
            }
            Event::WorldMarkerRemoved(event) => match getter {
                "getMarker" => write_int(out, event.data.marker),
                _ => return false,
            },
            Event::StaggerClear(event) | Event::StaggerPrevented(event) => match getter {
                "getSourceGuid" => write_option_guid(out, event.data.source_guid.as_ref()),
                "getAmount" => write_float(out, event.data.amount),
                _ => return false,
            },
            Event::RioLogVersion(event) => return write_rio_log_version(out, &event.data, getter),
            Event::DamageShieldMissed(_)
            | Event::DamageShield(_)
            | Event::DamageSplit(_)
            | Event::SpellAbsorbedSupport(_)
            | Event::SpellAbsorbed(_)
            | Event::EnvironmentalDamage(_) => return false,
            Event::EncounterStart(event) => {
                let data = &event.data;
                match getter {
                    "getEncounterId" => write_int(out, data.encounter_id),
                    "getEncounterName" => write_str(out, data.encounter_name),
                    "getDifficultyId" => write_int(out, data.difficulty_id),
                    "getGroupSize" => write_int(out, data.group_size),
                    "getInstanceID" => write_int(out, data.instance_id),
                    _ => return false,
                }
            }
            Event::EncounterEnd(event) => {
                let data = &event.data;
                match getter {
                    "getEncounterId" => write_int(out, data.encounter_id),
                    "getEncounterName" => write_str(out, data.encounter_name),
                    "getDifficultyId" => write_int(out, data.difficulty_id),
                    "getGroupSize" => write_int(out, data.group_size),
                    "getSuccess" => write_int(out, data.success),
                    "getFightTimeMS" => write_int(out, data.fight_time_ms),
                    _ => return false,
                }
            }
            Event::CombatantInfo(event) => return write_combatant_info(out, &event.data, getter),
            Event::CombatLogEvent(event) => match getter {
                "getGenericData" => write_generic_data(out, &event.generic_data),
                "getPrefix" => write_prefix(out, &event.prefix),
                "getSuffix" => write_suffix(out, &event.suffix),
                _ => return false,
            },
            Event::AdvancedCombatLogEvent(event) => match getter {
                "getGenericData" => write_generic_data(out, &event.generic_data),
                "getPrefix" => write_prefix(out, &event.prefix),
                "getSuffix" => write_suffix(out, &event.suffix),
                "getAdvancedData" => write_advanced_data(out, &event.advanced_data),
                _ => return false,
            },
        }
        true
    });
}

fn write_base(out: &mut String, base: &BaseEvent<'_>, getter: &str) -> bool {
    match getter {
        "getCombatLogVersion" => write_int(out, base.combat_log_version()),
        "getTimestamp" => write_timestamp(out, base.timestamp()),
        "getEventName" => write_str(out, base.event_name()),
        "getRawEvent" => write_str(out, base.raw_event()),
        _ => return false,
    }
    true
}

fn write_rio_log_version(
    out: &mut String,
    data: &special::RioLogVersion<'_>,
    getter: &str,
) -> bool {
    match getter {
        "getRioLogVersion" => write_int(out, data.rio_log_version),
        "getSegmentType" => write_str(out, data.segment_type),
        "getAppVersion" => write_str(out, data.app_version),
        "getProcessorVersion" => write_int(out, data.processor_version),
        "getPlatform" => write_str(out, data.platform),
        "getUtcOffsetMinutes" => write_option_int(out, data.utc_offset_minutes),
        "getServerTimeOffsetMS" => write_option_int(out, data.server_time_offset_ms),
        "getReadAtMS" => write_option_int(out, data.read_at_ms),
        "getInstanceID" => write_int(out, data.instance_id),
        "getDungeonID" | "getChallengeModeID" => write_int(out, data.dungeon_id),
        "getEncounterID" => write_option_int(out, data.encounter_id),
        "getSegmentID" => write_int(out, data.segment_id),
        "getCorrelationID" => write_str(out, data.correlation_id),
        "getChallengeModeStartedAt" => write_int(out, data.challenge_mode_started_at),
        "getEncounterStartedAt" => write_option_int(out, data.encounter_started_at),
        "getType" => write_str(out, data.type_),
        "getClientSessionID" => match data.client_session_id {
            Some(client_session_id) => write_str(out, client_session_id),
            None => write_null(out),
        },
        "getEmbeddedCombatLogVersion" => write_int(out, data.embedded_combat_log_version),
        "isAdvancedLogEnabled" => write_bool(out, data.advanced_log_enabled),
        "getBuildVersion" => write_str(out, &data.build_version),
        "getProjectID" => write_int(out, data.project_id),
        "getKeyLevel" | "getAffixIDs" => write_null(out),
        "getVersionLong" => match data.version_long() {
            Ok(version_long) => write_int(out, version_long),
            Err(error) => write_error(out, error.php_class()),
        },
        _ => return false,
    }
    true
}

fn write_combatant_info(out: &mut String, data: &CombatantInfo<'_>, getter: &str) -> bool {
    let int = match getter {
        "getPlayerGuid" => {
            write_guid(out, &data.player_guid);
            return true;
        }
        "getTalents" => return write_bracketed_list(out, &data.talents),
        "getPvpTalents" => return write_bracketed_list(out, &data.pvp_talents),
        "getEquippedItems" => return write_bracketed_list(out, &data.equipped_items),
        "getInterestingAuras" => return write_bracketed_list(out, &data.interesting_auras),
        "getAverageItemLevel" => {
            match data.average_item_level() {
                Ok(average_item_level) => write_float(out, average_item_level),
                Err(error) => write_error(out, error.php_class()),
            }
            return true;
        }
        "getFaction" => data.faction,
        "getStrength" => data.strength,
        "getAgility" => data.agility,
        "getStamina" => data.stamina,
        "getIntellect" => data.intellect,
        "getSpirit" => data.spirit,
        "getDodge" => data.dodge,
        "getParry" => data.parry,
        "getBlock" => data.block,
        "getUnknown1" => data.unknown1,
        "getCritMelee" => data.crit_melee,
        "getCritRanged" => data.crit_ranged,
        "getCritSpell" => data.crit_spell,
        "getSpeed" => data.speed,
        "getLifesteal" => data.lifesteal,
        "getHasteMelee" => data.haste_melee,
        "getHasteRanged" => data.haste_ranged,
        "getHasteSpell" => data.haste_spell,
        "getAvoidance" => data.avoidance,
        "getMastery" => data.mastery,
        "getVersatilityDamageDone" => data.versatility_damage_done,
        "getVersatilityHealingDone" => data.versatility_healing_done,
        "getVersatilityDamageTaken" => data.versatility_damage_taken,
        "getArmor" => data.armor,
        "getCurrentSpecId" => data.current_spec_id,
        "getHonorLevel" => data.honor_level,
        "getSeason" => data.season,
        "getRating" => data.rating,
        "getTier" => data.tier,
        _ => return false,
    };
    write_int(out, int);
    true
}

fn write_generic_data(out: &mut String, data: &GenericData<'_>) {
    write_object(out, "class", "GenericDataAll", |getter, out| {
        match getter {
            "getSourceGuidRaw" => write_str(out, data.source_guid_raw()),
            "getSourceGuid" => write_guid_result(out, data.source_guid()),
            "getSourceName" => write_str(out, data.source_name()),
            "getSourceFlags" => write_str(out, data.source_flags()),
            "getSourceRaidFlags" => write_str(out, data.source_raid_flags()),
            "getDestGuidRaw" => write_str(out, data.dest_guid_raw()),
            "getDestGuid" => write_guid_result(out, data.dest_guid()),
            "getDestName" => write_str(out, data.dest_name()),
            "getDestFlags" => write_str(out, data.dest_flags()),
            "getDestRaidFlags" => write_str(out, data.dest_raid_flags()),
            _ => return false,
        }
        true
    });
}

fn write_prefix(out: &mut String, prefix: &PrefixData<'_>) {
    write_object(out, "class", prefix.kind().class_name(), |getter, out| {
        let Some(range) = prefix.range() else {
            return false;
        };
        match getter {
            "getSpellId" => write_int(out, range.spell_id()),
            "getSpellName" => write_str(out, range.spell_name()),
            "getSpellSchool" => write_str(out, range.spell_school()),
            "getSpellSchoolMask" => write_int(out, range.spell_school_mask()),
            _ => return false,
        }
        true
    });
}

fn write_advanced_data(out: &mut String, data: &AdvancedData<'_>) {
    write_object(out, "class", data.format().class_name(), |getter, out| {
        match getter {
            "getInfoGuidRaw" => write_str(out, data.info_guid_raw()),
            "getInfoGuid" => write_guid_result(out, data.info_guid()),
            "getOwnerGuidRaw" => write_str(out, data.owner_guid_raw()),
            "getOwnerGuid" => write_guid_result(out, data.owner_guid()),
            "getCurrentHP" => write_int(out, data.current_hp()),
            "getMaxHP" => write_int(out, data.max_hp()),
            "getAttackPower" => write_int(out, data.attack_power()),
            "getSpellPower" => write_int(out, data.spell_power()),
            "getArmor" => write_int(out, data.armor()),
            "getUnknown1" => write_option_int(out, data.unknown1()),
            "getUnknown2" => write_option_int(out, data.unknown2()),
            "getAbsorb" => write_int(out, data.absorb()),
            "getPowerType" => write_ints(out, &data.power_type()),
            "getCurrentPower" => write_ints(out, &data.current_power()),
            "getMaxPower" => write_ints(out, &data.max_power()),
            "getPowerCost" => write_ints(out, &data.power_cost()),
            "getPositionX" => write_float(out, data.position_x()),
            "getPositionY" => write_float(out, data.position_y()),
            "getUiMapId" => write_int(out, data.ui_map_id()),
            "getFacing" => write_float(out, data.facing()),
            "getLevel" => write_int(out, data.level()),
            _ => return false,
        }
        true
    });
}

fn write_suffix(out: &mut String, suffix: &SuffixData<'_>) {
    write_object(out, "class", suffix.class_name(), |getter, out| {
        write_suffix_getter(out, suffix, getter)
    });
}

fn write_suffix_getter(out: &mut String, suffix: &SuffixData<'_>, getter: &str) -> bool {
    match suffix {
        SuffixData::DamageLandedSupport(_, data) | SuffixData::DamageSupport(_, data) => {
            match getter {
                "getSupportGuid" => write_option_guid(out, data.support_guid.as_ref()),
                _ => return write_damage(out, &data.damage, getter),
            }
        }
        SuffixData::DamageLanded(_, data) | SuffixData::Damage(_, data) => {
            return write_damage(out, data, getter);
        }
        SuffixData::DurabilityDamage(data) => match getter {
            "getItemId" => write_int(out, data.item_id),
            "getItemName" => write_str(out, data.item_name),
            _ => return false,
        },
        SuffixData::Missed(_, data) => match getter {
            "getMissType" => write_guid(out, &data.miss_type),
            "isOffHand" => write_bool(out, data.off_hand),
            "getAmountMissed" => write_int(out, data.amount_missed),
            "getAmountTotal" => write_int(out, data.amount_total),
            "isCritical" => write_bool(out, data.critical),
            "getDamageType" => write_option_str(out, data.damage_type),
            _ => return false,
        },
        SuffixData::HealAbsorbed(data) => match getter {
            "getExtraGUID" => write_option_guid(out, data.extra_guid.as_ref()),
            "getExtraName" => write_str(out, data.extra_name),
            "getExtraFlags" => write_str(out, data.extra_flags),
            "getExtraRaidFlags" => write_str(out, data.extra_raid_flags),
            "getExtraSpellId" => write_int(out, data.extra_spell_id),
            "getExtraSpellName" => write_str(out, data.extra_spell_name),
            "getExtraSchool" => write_str(out, data.extra_school),
            "getAbsorbedAmount" => write_int(out, data.absorbed_amount),
            "getTotalAmount" => write_uninitialized_int(out, data.total_amount),
            _ => return false,
        },
        SuffixData::HealSupport(data) => match getter {
            "getSupportGuid" => write_option_guid(out, data.support_guid.as_ref()),
            _ => return write_heal(out, &data.heal, getter),
        },
        SuffixData::Heal(data) => return write_heal(out, data, getter),
        SuffixData::Energize(_, data) => match getter {
            "getAmount" => write_float(out, data.amount),
            "getOverEnergize" => write_float(out, data.over_energize),
            "getPowerType" => write_int(out, data.power_type),
            "getMaxPower" => write_uninitialized_int(out, data.max_power),
            _ => return false,
        },
        SuffixData::Drain(data) => match getter {
            "getAmount" => write_int(out, data.leech.amount),
            "getPowerType" => write_int(out, data.leech.power_type),
            "getExtraAmount" => write_int(out, data.leech.extra_amount),
            "getMaxPower" => write_option_int(out, data.max_power),
            _ => return false,
        },
        SuffixData::Leech(data) => match getter {
            "getAmount" => write_int(out, data.amount),
            "getPowerType" => write_int(out, data.power_type),
            "getExtraAmount" => write_int(out, data.extra_amount),
            _ => return false,
        },
        SuffixData::EmpowerInterrupt(data) | SuffixData::EmpowerEnd(data) => match getter {
            "getPowerLevel" => write_int(out, data.power_level),
            _ => return false,
        },
        SuffixData::Interrupt(data) | SuffixData::DispelFailed(data) => {
            return write_extra_spell(out, data, getter);
        }
        SuffixData::Dispel(data) | SuffixData::Stolen(data) | SuffixData::AuraBrokenSpell(data) => {
            match getter {
                "getAuraType" => write_str(out, data.aura_type),
                _ => return write_extra_spell(out, &data.extra_spell, getter),
            }
        }
        SuffixData::ExtraAttacks(data) => match getter {
            "getAmount" => write_int(out, data.amount),
            _ => return false,
        },
        SuffixData::AuraApplied(_, data)
        | SuffixData::AuraRemoved(_, data)
        | SuffixData::AuraAppliedDose(data)
        | SuffixData::AuraRemovedDose(data)
        | SuffixData::AuraRefresh(data)
        | SuffixData::AuraBroken(data) => return write_aura(out, data, getter),
        SuffixData::CastFailed(data) => match getter {
            "getFailedType" => write_str(out, data.failed_type),
            _ => return false,
        },
        SuffixData::Instakill(data) => match getter {
            "isUnconsciousOnDeath" => match data.unconscious_on_death {
                Some(unconscious_on_death) => write_bool(out, unconscious_on_death),
                None => write_error(out, UNINITIALIZED_PROPERTY),
            },
            _ => return false,
        },
        SuffixData::DurabilityDamageAll
        | SuffixData::Absorbed
        | SuffixData::CastStart
        | SuffixData::CastSuccess
        | SuffixData::Create
        | SuffixData::Summon
        | SuffixData::EmpowerStart => return false,
    }
    true
}

fn write_damage(out: &mut String, data: &Damage<'_>, getter: &str) -> bool {
    match getter {
        "getAmount" => write_int(out, data.amount),
        "getRawAmount" => write_int(out, data.raw_amount),
        "getOverKill" => write_int(out, data.over_kill),
        "getSchool" => write_int(out, data.school),
        "getResisted" => write_int(out, data.resisted),
        "getBlocked" => write_int(out, data.blocked),
        "getAbsorbed" => write_int(out, data.absorbed),
        "isCritical" => write_bool(out, data.critical),
        "isGlancing" => write_bool(out, data.glancing),
        "isCrushing" => write_bool(out, data.crushing),
        "getDamageType" => write_option_str(out, data.damage_type),
        _ => return false,
    }
    true
}

fn write_heal(out: &mut String, data: &Heal, getter: &str) -> bool {
    match getter {
        "getAmount" => write_int(out, data.amount),
        "getBaseAmount" => write_int(out, data.base_amount),
        "getOverHealing" => write_int(out, data.over_healing),
        "getAbsorbed" => write_int(out, data.absorbed),
        "isCritical" => write_bool(out, data.critical),
        _ => return false,
    }
    true
}

fn write_extra_spell(out: &mut String, data: &ExtraSpell<'_>, getter: &str) -> bool {
    match getter {
        "getExtraSpellId" => write_int(out, data.extra_spell_id),
        "getExtraSpellName" => write_str(out, data.extra_spell_name),
        "getExtraSchool" => write_int(out, data.extra_school),
        _ => return false,
    }
    true
}

fn write_aura(out: &mut String, data: &Aura<'_>, getter: &str) -> bool {
    match getter {
        "getAuraType" => write_str(out, data.aura_type),
        "getAmount" => write_option_int(out, data.amount),
        "getUnknown" => write_option_int(out, data.unknown),
        _ => return false,
    }
    true
}

fn write_guid(out: &mut String, guid: &Guid<'_>) {
    write_object(out, "class", guid.class_name(), |getter, out| {
        if getter == "getGuid" {
            write_str(out, guid.guid());
            return true;
        }
        let Guid::Creature(creature) = guid else {
            return false;
        };
        match getter {
            "getUnitType" => write_str(out, creature.unit_type()),
            "getUnknown1" => write_int(out, creature.unknown1()),
            "getServerId" => write_int(out, creature.server_id()),
            "getInstanceId" => write_int(out, creature.instance_id()),
            "getZoneUID" => write_int(out, creature.zone_uid()),
            "getId" => write_int(out, creature.id()),
            "getSpawnUID" => write_str(out, creature.spawn_uid()),
            _ => return false,
        }
        true
    });
}

fn write_option_guid(out: &mut String, guid: Option<&Guid<'_>>) {
    match guid {
        Some(guid) => write_guid(out, guid),
        None => write_null(out),
    }
}

fn write_guid_result(out: &mut String, guid: Result<Option<Guid<'_>>, Error>) {
    match guid {
        Ok(guid) => write_option_guid(out, guid.as_ref()),
        Err(error) => write_error(out, error.php_class()),
    }
}

/// The class PHP throws when a getter reads a typed property that was never assigned.
const UNINITIALIZED_PROPERTY: &str = "Error";

/// A PHP `int` property that stays uninitialized when the line omits it.
fn write_uninitialized_int(out: &mut String, value: Option<i64>) {
    match value {
        Some(value) => write_int(out, value),
        None => write_error(out, UNINITIALIZED_PROPERTY),
    }
}

/// `{"<class_key>":"<class_name>","<getter>":<value>,...}`, one key per getter of the PHP class
/// in its order. `write_getter` writes a getter's value and returns `false` for a getter it does
/// not know; the parameter counts are written from the schema.
///
/// # Panics
///
/// When the PHP package has no class `class_name`, or `write_getter` does not know one of its
/// getters: the dump would silently differ from the PHP tool's.
fn write_object<F>(out: &mut String, class_key: &str, class_name: &str, mut write_getter: F)
where
    F: FnMut(&str, &mut String) -> bool,
{
    let class = schema::class(class_name)
        .unwrap_or_else(|| panic!("the PHP package has no class {class_name}"));
    out.push_str("{\"");
    out.push_str(class_key);
    out.push_str("\":");
    write_str(out, class.name);
    for getter in class.getters {
        out.push(',');
        write_str(out, getter);
        out.push(':');
        let count = match *getter {
            "getParameterCount" => class.parameter_count,
            "getOptionalParameterCount" => class.optional_parameter_count,
            _ => None,
        };
        if let Some(count) = count {
            write_int(out, count);
        } else if !write_getter(getter, out) {
            panic!("no value for {}::{getter}()", class.name);
        }
    }
    out.push('}');
}

fn write_error(out: &mut String, class_name: &str) {
    out.push_str("{\"error\":");
    write_str(out, class_name);
    out.push('}');
}

fn write_null(out: &mut String) {
    out.push_str("null");
}

fn write_bool(out: &mut String, value: bool) {
    out.push_str(if value { "true" } else { "false" });
}

fn write_int(out: &mut String, value: i64) {
    use std::fmt::Write;
    let _ = write!(out, "{value}");
}

fn write_option_int(out: &mut String, value: Option<i64>) {
    match value {
        Some(value) => write_int(out, value),
        None => write_null(out),
    }
}

fn write_option_str(out: &mut String, value: Option<&str>) {
    match value {
        Some(value) => write_str(out, value),
        None => write_null(out),
    }
}

fn write_ints(out: &mut String, values: &[i64]) {
    out.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        write_int(out, *value);
    }
    out.push(']');
}

fn write_bracketed_list(out: &mut String, values: &[BracketedValue<'_>]) -> bool {
    out.push('[');
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        match value {
            BracketedValue::Int(value) => write_int(out, *value),
            BracketedValue::String(value) => write_str(out, value),
            BracketedValue::List(values) => {
                write_bracketed_list(out, values);
            }
        }
    }
    out.push(']');
    true
}

/// The shortest decimal that round-trips, in plain notation; `-0` for negative zero, and the
/// strings `"NaN"`, `"inf"` and `"-inf"` where JSON has no number.
pub fn write_float(out: &mut String, value: f64) {
    use std::fmt::Write;
    if value.is_finite() {
        let _ = write!(out, "{value}");
    } else {
        let _ = write!(out, "\"{value}\"");
    }
}

/// A JSON string that escapes only `"`, `\` and the control characters, with lower-case hex
/// digits; `/`, non-ASCII characters and U+2028/U+2029 stay as they are.
pub fn write_str(out: &mut String, value: &str) {
    out.reserve(value.len() + 2);
    out.push('"');
    let mut start = 0;
    for (index, byte) in value.bytes().enumerate() {
        let escape = match byte {
            b'"' => "\\\"",
            b'\\' => "\\\\",
            0x08 => "\\b",
            0x0c => "\\f",
            b'\n' => "\\n",
            b'\r' => "\\r",
            b'\t' => "\\t",
            0x00..=0x1f => "",
            _ => continue,
        };
        out.push_str(&value[start..index]);
        if escape.is_empty() {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            out.push_str("\\u00");
            out.push(HEX[usize::from(byte >> 4)] as char);
            out.push(HEX[usize::from(byte & 0xf)] as char);
        } else {
            out.push_str(escape);
        }
        start = index + 1;
    }
    out.push_str(&value[start..]);
    out.push('"');
}

/// `{"raw":"<timestamp as logged>","iso":"YYYY-MM-DDTHH:MM:SS.mmm"}`; `iso` is `null` for a
/// timestamp without a year, which PHP completes with the current year.
fn write_timestamp(out: &mut String, timestamp: &Timestamp<'_>) {
    use std::fmt::Write;
    out.push_str("{\"raw\":");
    write_str(out, timestamp.raw());
    out.push_str(",\"iso\":");
    if timestamp.has_year() {
        let _ = write!(
            out,
            "\"{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}\"",
            timestamp.year(),
            timestamp.month(),
            timestamp.day(),
            timestamp.hour(),
            timestamp.minute(),
            timestamp.second(),
            timestamp.millisecond(),
        );
    } else {
        write_null(out);
    }
    out.push('}');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_float_given_edge_values_returns_plain_shortest_notation() {
        // Arrange
        let cases = [
            (1.0, "1"),
            (-3077.86, "-3077.86"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1e25, "10000000000000000000000000"),
            (1.5e-7, "0.00000015"),
            (-0.0, "-0"),
            (f64::NAN, "\"NaN\""),
            (f64::INFINITY, "\"inf\""),
            (f64::NEG_INFINITY, "\"-inf\""),
        ];

        for (value, expected) in cases {
            // Act
            let mut out = String::new();
            write_float(&mut out, value);

            // Assert
            assert_eq!(out, expected, "{value:?}");
        }
    }

    #[test]
    fn write_str_given_special_characters_escapes_only_quotes_backslashes_and_controls() {
        // Arrange
        let value = "a\"b\\c/d\u{1}\u{1f}\n\r\t\u{8}\u{c}é\u{2028}";

        // Act
        let mut out = String::new();
        write_str(&mut out, value);

        // Assert
        assert_eq!(
            out,
            "\"a\\\"b\\\\c/d\\u0001\\u001f\\n\\r\\t\\b\\fé\u{2028}\""
        );
    }

    #[test]
    fn split_lines_given_mixed_terminators_returns_php_lines() {
        // Arrange
        let contents = "a\r\nb\n\nc";

        // Act
        let lines: Vec<&str> = split_lines(contents).collect();

        // Assert
        assert_eq!(lines, ["a", "b", "", "c"]);
        assert_eq!(split_lines("").count(), 0);
        assert_eq!(split_lines("a\n").collect::<Vec<_>>(), ["a"]);
        assert_eq!(split_lines("\n").collect::<Vec<_>>(), [""]);
    }
}
