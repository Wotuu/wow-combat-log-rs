//! The typed data of the special events: the events that are not a prefix/suffix pair.

use std::borrow::Cow;

use crate::error::Error;
use crate::format::{
    CombatantInfoFormat, DamageShieldFormat, DamageShieldMissedFormat, DamageSplitFormat,
    EncounterEndFormat, EncounterStartFormat, EnvironmentalDamageFormat, Format,
    SpellAbsorbedFormat, SpellAbsorbedSupportFormat,
};
use crate::generic_data::GenericData;
use crate::guid::Guid;
use crate::php::{
    Number, Properties, array_sum_number, bool_cast, float_cast, int_cast, negate_to_float,
    validate_parameter_count,
};
use crate::string_parser::{BracketedValue, parse_bracketed_string, php_trim};
use crate::version::CombatLogVersion as Versions;

macro_rules! special_class {
    ($path:literal) => {
        concat!("Wotuu\\WowCombatLog\\SpecialEvents\\", $path)
    };
}

fn validate(
    class: &'static str,
    parameters: &[&str],
    parameter_count: usize,
    optional_parameter_count: usize,
) -> Result<(), Error> {
    validate_parameter_count(
        class,
        parameters.len(),
        parameter_count,
        optional_parameter_count,
    )
}

/// `ComputesVersionLong::getVersionLong()`: `<version><major:3><minor:3><patch:3>`, with the parts
/// of a build version that has fewer than three read as 0.
fn version_long(class: &'static str, version: i64, build_version: &str) -> Result<i64, Error> {
    let mut parts = build_version.split('.');
    let mut next = || parts.next().map_or(0, int_cast);
    let (major, minor, patch) = (next(), next(), next());

    Number::Int(version)
        .multiply(1_000_000_000)
        .add(Number::Int(major).multiply(1_000_000))
        .add(Number::Int(minor).multiply(1_000))
        .add(Number::Int(patch))
        .to_int_return()
        .ok_or_else(|| {
            Error::Type(format!(
                "{class}::getVersionLong(): Return value must be of type int, float returned"
            ))
        })
}

/// `COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CombatLogVersion<'a> {
    pub version: i64,
    pub advanced_log_enabled: bool,
    pub build_version: &'a str,
    pub project_id: i64,
    /// See [`crate::version::CombatLogVersion`] for the encoding.
    pub version_long: i64,
}

impl<'a> CombatLogVersion<'a> {
    pub const CLASS: &'static str = special_class!("CombatLogVersion");

    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 7, 0)?;
        let properties = Properties(Self::CLASS);

        let version = properties.int(Some(parameters[0]), "version")?;
        let advanced_log_enabled = bool_cast(parameters[2]);
        let build_version = parameters[4];
        let project_id = properties.int(Some(parameters[6]), "projectID")?;
        let version_long = version_long(Self::CLASS, version, build_version)?;
        if !Versions::is_supported(version_long) {
            return Err(Error::UnsupportedCombatLogVersion(version_long));
        }

        Ok(CombatLogVersion {
            version,
            advanced_log_enabled,
            build_version,
            project_id,
            version_long,
        })
    }
}

/// `ZONE_CHANGE,2526,"Algeth'ar Academy",23`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZoneChange<'a> {
    pub zone_id: i64,
    pub zone_name: &'a str,
    pub difficulty_id: &'a str,
}

impl<'a> ZoneChange<'a> {
    pub const CLASS: &'static str = special_class!("ZoneChange");

    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 3, 0)?;

        Ok(ZoneChange {
            zone_id: Properties(Self::CLASS).int(Some(parameters[0]), "zoneId")?,
            zone_name: parameters[1],
            difficulty_id: parameters[2],
        })
    }
}

/// `MAP_CHANGE,2097,"Algeth'ar Academy",2093.750000,1314.579956,-2429.169922,-3597.919922`
#[derive(Debug, Clone, PartialEq)]
pub struct MapChange<'a> {
    pub ui_map_id: i64,
    pub ui_map_name: &'a str,
    /// The fifth parameter, negated.
    pub x_max: f64,
    /// The sixth parameter, negated.
    pub x_min: f64,
    pub y_max: f64,
    pub y_min: f64,
}

impl<'a> MapChange<'a> {
    pub const CLASS: &'static str = special_class!("MapChange");

    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 6, 0)?;
        let properties = Properties(Self::CLASS);

        let ui_map_id = properties.int(Some(parameters[0]), "uiMapID")?;
        let x_max = negate_to_float(parameters[4])?;
        let x_min = negate_to_float(parameters[5])?;

        Ok(MapChange {
            ui_map_id,
            ui_map_name: parameters[1],
            x_max,
            x_min,
            y_max: properties.float(Some(parameters[2]), "yMax")?,
            y_min: properties.float(Some(parameters[3]), "yMin")?,
        })
    }
}

/// `CHALLENGE_MODE_START,"The Underrot",1841,251,2,[9]`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChallengeModeStart<'a> {
    pub zone_name: &'a str,
    pub instance_id: i64,
    pub challenge_mode_id: i64,
    pub keystone_level: i64,
    /// Split out of the bracketed parameter, or of up to four parameters after the key level.
    pub affix_ids: Vec<i64>,
}

impl<'a> ChallengeModeStart<'a> {
    pub const CLASS: &'static str = special_class!("ChallengeModeStart");

    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 8, 3)?;
        let properties = Properties(Self::CLASS);

        let instance_id = properties.int(Some(parameters[1]), "instanceID")?;
        let challenge_mode_id = properties.int(Some(parameters[2]), "challengeModeID")?;
        let keystone_level = properties.int(Some(parameters[3]), "keystoneLevel")?;

        let affix_ids = parameters[4..]
            .iter()
            .flat_map(|parameter| {
                parameter
                    .replace(['[', ']'], "")
                    .split(',')
                    .map(php_trim)
                    .filter(|affix_id| !affix_id.is_empty())
                    .map(int_cast)
                    .collect::<Vec<_>>()
            })
            .collect();

        Ok(ChallengeModeStart {
            zone_name: parameters[0],
            instance_id,
            challenge_mode_id,
            keystone_level,
            affix_ids,
        })
    }
}

/// `CHALLENGE_MODE_END,1841,1,2,1423854,42.612125,63.918190`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChallengeModeEnd<'a> {
    pub instance_id: i64,
    pub success: i64,
    pub keystone_level: i64,
    pub total_time_ms: i64,
    pub unknown1: &'a str,
    pub unknown2: &'a str,
}

impl<'a> ChallengeModeEnd<'a> {
    pub const CLASS: &'static str = special_class!("ChallengeModeEnd");

    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 6, 0)?;
        let properties = Properties(Self::CLASS);

        Ok(ChallengeModeEnd {
            instance_id: properties.int(Some(parameters[0]), "instanceId")?,
            success: properties.int(Some(parameters[1]), "success")?,
            keystone_level: properties.int(Some(parameters[2]), "keystoneLevel")?,
            total_time_ms: properties.int(Some(parameters[3]), "totalTimeMS")?,
            unknown1: parameters[4],
            unknown2: parameters[5],
        })
    }
}

/// `UNIT_DIED`, `UNIT_DESTROYED` and `PARTY_KILL`:
/// `UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000,Creature-0-...,"Underrot Tick",0xa48,0x0,0`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitDied<'a> {
    pub generic_data: GenericData<'a>,
    pub unconscious_on_death: bool,
}

impl<'a> UnitDied<'a> {
    pub const CLASS: &'static str = special_class!("UnitDied");
    pub const UNIT_DESTROYED_CLASS: &'static str = special_class!("UnitDestroyed");
    pub const PARTY_KILL_CLASS: &'static str = special_class!("PartyKill");

    /// `class` is the PHP class the line parses into: [`UnitDied::CLASS`],
    /// [`UnitDied::UNIT_DESTROYED_CLASS`] or [`UnitDied::PARTY_KILL_CLASS`].
    pub fn from_parameters(class: &'static str, parameters: &[&'a str]) -> Result<Self, Error> {
        validate(class, parameters, 9, 0)?;

        Ok(UnitDied {
            generic_data: GenericData::from_parameters(
                &parameters[..GenericData::PARAMETER_COUNT],
            )?,
            unconscious_on_death: bool_cast(parameters[8]),
        })
    }
}

/// `UNIT_DISSIPATES`, which takes no parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitDissipates;

impl UnitDissipates {
    pub const CLASS: &'static str = special_class!("UnitDissipates");

    pub fn from_parameters(parameters: &[&str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 0, 0)?;

        Ok(UnitDissipates)
    }
}

/// `SPELL_RESURRECT,Player-3676-0E1A2816,"Dudeurdead-Area52",0x512,0x0,Player-63-0CD36083,"Bunnicula-Ysera",0x10512,0x0,7328,"Redemption",0x2`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellResurrect<'a> {
    pub generic_data: GenericData<'a>,
    pub spell_id: i64,
    pub spell_name: &'a str,
    pub spell_school: &'a str,
}

impl<'a> SpellResurrect<'a> {
    pub const CLASS: &'static str = special_class!("SpellResurrect");

    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 11, 0)?;
        let generic_data =
            GenericData::from_parameters(&parameters[..GenericData::PARAMETER_COUNT])?;

        Ok(SpellResurrect {
            generic_data,
            spell_id: Properties(Self::CLASS).int(Some(parameters[8]), "spellId")?,
            spell_name: parameters[9],
            spell_school: parameters[10],
        })
    }
}

/// `EMOTE,Creature-0-...,"Elder Leaxa",0000000000000000,nil,<unquoted text>`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emote<'a> {
    pub source_guid: &'a str,
    pub source_name: &'a str,
    pub dest_guid: &'a str,
    /// The literal `nil` when the emote has no target.
    pub dest_name: &'a str,
    /// The text as logged, commas and spaces included. When the text cannot be recovered from the
    /// raw line, the parameters it was split into joined by commas, without the whitespace that
    /// followed each comma.
    pub emote_text: Cow<'a, str>,
}

impl<'a> Emote<'a> {
    pub const CLASS: &'static str = special_class!("Emote");
    const PARAMETER_COUNT: usize = 5;

    /// The text is unquoted, so every comma in it splits off another parameter: the parameters
    /// past the fifth are folded back into it before the count is validated.
    pub fn from_parameters(parameters: &[&'a str], raw_event: &'a str) -> Result<Self, Error> {
        let folded_count = parameters.len().min(Self::PARAMETER_COUNT);
        validate(Self::CLASS, &parameters[..folded_count], 5, 0)?;

        let folded_emote_text = if parameters.len() > Self::PARAMETER_COUNT {
            Cow::Owned(parameters[Self::PARAMETER_COUNT - 1..].join(","))
        } else {
            Cow::Borrowed(parameters[Self::PARAMETER_COUNT - 1])
        };

        Ok(Emote {
            source_guid: parameters[0],
            source_name: parameters[1],
            dest_guid: parameters[2],
            dest_name: parameters[3],
            emote_text: Self::resolve_emote_text(raw_event, folded_emote_text),
        })
    }

    /// The text from the raw line when it equals the folded text apart from spaces, else the
    /// folded text: the raw line's field boundaries are found without knowing escaped quotes.
    fn resolve_emote_text(raw_event: &'a str, folded_emote_text: Cow<'a, str>) -> Cow<'a, str> {
        let Some(raw_emote_text) = emote_text_from_raw_event(raw_event) else {
            return folded_emote_text;
        };
        let raw_emote_text = php_trim(raw_emote_text);

        if raw_emote_text.replace(' ', "") == folded_emote_text.replace(' ', "") {
            Cow::Borrowed(raw_emote_text)
        } else {
            folded_emote_text
        }
    }
}

/// The capture of PHP's `/(?:^|\s)EMOTE,(?:(?:"[^"]*"|[^,]*),){4}(.*)$/` on the raw line, with
/// PCRE's backtracking order.
fn emote_text_from_raw_event(raw_event: &str) -> Option<&str> {
    const NEEDLE: &[u8] = b"EMOTE,";
    let bytes = raw_event.as_bytes();

    (0..bytes.len())
        .filter(|&start| {
            bytes[start..].starts_with(NEEDLE)
                && (start == 0
                    || matches!(
                        bytes[start - 1],
                        b' ' | b'\t' | b'\n' | b'\x0B' | b'\x0C' | b'\r'
                    ))
        })
        .find_map(|start| match_emote_fields(bytes, start + NEEDLE.len(), 4))
        .map(|(start, end)| &raw_event[start..end])
}

/// Matches `fields_left` fields from `position`, each a quoted string or a run without commas
/// followed by a comma, then `(.*)$`; returns the capture's bounds.
fn match_emote_fields(bytes: &[u8], position: usize, fields_left: usize) -> Option<(usize, usize)> {
    if fields_left == 0 {
        let rest = &bytes[position..];
        return match rest.iter().position(|&byte| byte == b'\n') {
            None => Some((position, bytes.len())),
            Some(newline) if newline == rest.len() - 1 => Some((position, position + newline)),
            Some(_) => None,
        };
    }

    if bytes.get(position) == Some(&b'"')
        && let Some(close) = bytes[position + 1..].iter().position(|&byte| byte == b'"')
    {
        let after_quote = position + 1 + close + 1;
        if bytes.get(after_quote) == Some(&b',')
            && let Some(capture) = match_emote_fields(bytes, after_quote + 1, fields_left - 1)
        {
            return Some(capture);
        }
    }

    let comma = position + bytes[position..].iter().position(|&byte| byte == b',')?;
    match_emote_fields(bytes, comma + 1, fields_left - 1)
}

/// `ENCHANT_APPLIED` and `ENCHANT_REMOVED`:
/// `ENCHANT_APPLIED,Player-3684-0DE448BF,"Bunten-Mal'Ganis",0x511,0x8,Player-3684-0DE448BF,"Bunten-Mal'Ganis",0x511,0x8,"Howling Rune",195505,"Caustic Coldsteel Slicer"`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enchant<'a> {
    pub spell_name: &'a str,
    pub item_id: i64,
    pub item_name: &'a str,
}

impl<'a> Enchant<'a> {
    pub const APPLIED_CLASS: &'static str = special_class!("EnchantApplied");
    pub const REMOVED_CLASS: &'static str = special_class!("EnchantRemoved");

    /// `class` is [`Enchant::APPLIED_CLASS`] or [`Enchant::REMOVED_CLASS`]. The first eight
    /// parameters, the source and destination unit, are not kept.
    pub fn from_parameters(class: &'static str, parameters: &[&'a str]) -> Result<Self, Error> {
        validate(class, parameters, 11, 0)?;

        Ok(Enchant {
            spell_name: parameters[8],
            item_id: int_cast(parameters[9]),
            item_name: parameters[10],
        })
    }
}

/// `WORLD_MARKER_PLACED,<instance id>,<marker>,<x>,<y>`
#[derive(Debug, Clone, PartialEq)]
pub struct WorldMarkerPlaced {
    pub instance_id: i64,
    pub marker: i64,
    pub position_x: f64,
    pub position_y: f64,
}

impl WorldMarkerPlaced {
    pub const CLASS: &'static str = special_class!("WorldMarkerPlaced");

    pub fn from_parameters(parameters: &[&str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 4, 0)?;
        let properties = Properties(Self::CLASS);

        Ok(WorldMarkerPlaced {
            instance_id: properties.int(Some(parameters[0]), "instanceId")?,
            marker: properties.int(Some(parameters[1]), "marker")?,
            position_x: properties.float(Some(parameters[2]), "positionX")?,
            position_y: properties.float(Some(parameters[3]), "positionY")?,
        })
    }
}

/// `WORLD_MARKER_REMOVED,<marker>`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldMarkerRemoved {
    pub marker: i64,
}

impl WorldMarkerRemoved {
    pub const CLASS: &'static str = special_class!("WorldMarkerRemoved");

    pub fn from_parameters(parameters: &[&str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 1, 0)?;

        Ok(WorldMarkerRemoved {
            marker: Properties(Self::CLASS).int(Some(parameters[0]), "marker")?,
        })
    }
}

/// `STAGGER_CLEAR` and `STAGGER_PREVENTED`: `STAGGER_CLEAR,Player-4184-00C9CE4F,81892.343750`.
/// `STAGGER_PREVENTED` from 11.1.0 on writes an extra field before the amount.
#[derive(Debug, Clone, PartialEq)]
pub struct Stagger<'a> {
    pub source_guid: Option<Guid<'a>>,
    /// The last parameter.
    pub amount: f64,
}

impl<'a> Stagger<'a> {
    pub const CLEAR_CLASS: &'static str = special_class!("StaggerClear");
    pub const PREVENTED_CLASS: &'static str = special_class!("StaggerPrevented");

    pub fn from_clear_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        Self::from_parameters(Self::CLEAR_CLASS, parameters, 2, 0)
    }

    pub fn from_prevented_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        Self::from_parameters(Self::PREVENTED_CLASS, parameters, 3, 1)
    }

    fn from_parameters(
        class: &'static str,
        parameters: &[&'a str],
        parameter_count: usize,
        optional_parameter_count: usize,
    ) -> Result<Self, Error> {
        validate(class, parameters, parameter_count, optional_parameter_count)?;

        Ok(Stagger {
            source_guid: Guid::create_from_guid_string(parameters[0])?,
            amount: float_cast(parameters[parameters.len() - 1]),
        })
    }
}

/// The Raider.IO addon's segment header: `RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,...` with
/// key/value pairs after the version. Some keys are absent on some addon builds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RioLogVersion<'a> {
    pub rio_log_version: i64,
    pub segment_type: &'a str,
    pub app_version: &'a str,
    pub processor_version: i64,
    pub platform: &'a str,
    /// Only `RIO_LOG_VERSION` 2 logs it.
    pub utc_offset_minutes: Option<i64>,
    /// Only `RIO_LOG_VERSION` 2 logs it.
    pub server_time_offset_ms: Option<i64>,
    /// Unix timestamp in milliseconds of when the addon read the segment; only `RIO_LOG_VERSION`
    /// 2 logs it.
    pub read_at_ms: Option<i64>,
    pub instance_id: i64,
    pub dungeon_id: i64,
    /// Only boss segments log it.
    pub encounter_id: Option<i64>,
    pub segment_id: i64,
    pub correlation_id: &'a str,
    /// Unix timestamp in milliseconds.
    pub challenge_mode_started_at: i64,
    /// Unix timestamp in milliseconds; only boss segments log it.
    pub encounter_started_at: Option<i64>,
    pub type_: &'a str,
    pub client_session_id: Option<&'a str>,
    /// The newest registered Retail version's when the line has no `COMBAT_LOG_VERSION` and
    /// `BUILD_VERSION`.
    pub embedded_combat_log_version: i64,
    /// `true` when absent.
    pub advanced_log_enabled: bool,
    /// The newest registered Retail version's when the line has no `COMBAT_LOG_VERSION` and
    /// `BUILD_VERSION`.
    pub build_version: Cow<'a, str>,
    /// 1 when absent.
    pub project_id: i64,
}

impl<'a> RioLogVersion<'a> {
    pub const CLASS: &'static str = special_class!("RioLogVersion");

    pub fn from_parameters(parameters: &[&'a str]) -> Result<Self, Error> {
        validate(Self::CLASS, parameters, 41, 20)?;
        let properties = Properties(Self::CLASS);

        // The value of the last pair with this key; `None` for a missing key or a key without a
        // value, which PHP both reads as null.
        let value = |key: &str| -> Option<&'a str> {
            let mut found = None;
            for index in (1..parameters.len()).step_by(2) {
                if parameters[index] == key {
                    found = Some(parameters.get(index + 1).copied());
                }
            }
            found.flatten()
        };
        let int = |key: &str| value(key).map_or(0, int_cast);
        let nullable_int = |key: &str| value(key).map(int_cast);

        let rio_log_version = int_cast(parameters[0]);
        let segment_type = properties.string(value("SEGMENT_TYPE"), "segmentType")?;
        let app_version = properties.string(value("APP_VERSION"), "appVersion")?;
        let processor_version = int("PROCESSOR_VERSION");
        let platform = properties.string(value("PLATFORM"), "platform")?;
        let utc_offset_minutes = nullable_int("UTC_OFFSET_MINUTES");
        let server_time_offset_ms = nullable_int("SERVER_TIME_OFFSET_MS");
        let read_at_ms = nullable_int("READ_AT_MS");
        let instance_id = int("INSTANCE_ID");
        let dungeon_id = int("DUNGEON_ID");
        let encounter_id = nullable_int("ENCOUNTER_ID");
        let segment_id = int("SEGMENT_ID");
        let correlation_id = properties.string(value("CORRELATION_ID"), "correlationID")?;
        let challenge_mode_started_at = int("CHALLENGE_MODE_STARTED_AT");
        let encounter_started_at = nullable_int("ENCOUNTER_STARTED_AT");
        let type_ = properties.string(value("TYPE"), "type")?;
        let client_session_id = value("CLIENT_SESSION_ID");
        let advanced_log_enabled = value("ADVANCED_LOG_ENABLED").is_none_or(bool_cast);
        let project_id = value("PROJECT_ID").map_or(1, int_cast);

        let (embedded_combat_log_version, build_version) =
            match (value("COMBAT_LOG_VERSION"), value("BUILD_VERSION")) {
                (Some(combat_log_version), Some(build_version)) => {
                    (int_cast(combat_log_version), Cow::Borrowed(build_version))
                }
                _ => Self::newest_known_version_parts(),
            };

        Ok(RioLogVersion {
            rio_log_version,
            segment_type,
            app_version,
            processor_version,
            platform,
            utc_offset_minutes,
            server_time_offset_ms,
            read_at_ms,
            instance_id,
            dungeon_id,
            encounter_id,
            segment_id,
            correlation_id,
            challenge_mode_started_at,
            encounter_started_at,
            type_,
            client_session_id,
            embedded_combat_log_version,
            advanced_log_enabled,
            build_version,
            project_id,
        })
    }

    /// `getVersionLong()`, from the embedded combat log version and build version.
    pub fn version_long(&self) -> Result<i64, Error> {
        version_long(
            Self::CLASS,
            self.embedded_combat_log_version,
            &self.build_version,
        )
    }

    /// The newest registered Retail version split back into its combat log version and build
    /// version.
    fn newest_known_version_parts() -> (i64, Cow<'a, str>) {
        let newest = Versions::latest_retail();
        let remainder = newest % 1_000_000_000;

        (
            newest / 1_000_000_000,
            Cow::Owned(format!(
                "{}.{}.{}",
                remainder / 1_000_000,
                remainder % 1_000_000 / 1_000,
                remainder % 1_000
            )),
        )
    }
}

/// A versioned special event's PHP class and parameter count per format.
pub trait SpecialEventFormat: Format {
    /// The fully qualified PHP class name.
    fn php_class(self) -> &'static str;

    /// The most parameters the format takes, and how many of those are optional.
    fn parameter_count(self) -> (usize, usize);

    /// The parameter count of a line without the advanced data block, which is how a line is
    /// written with advanced logging off in the game's settings. `None` when the event never has
    /// that block.
    fn parameter_count_without_advanced_data(self) -> Option<usize> {
        None
    }
}

macro_rules! special_event_formats {
    ($($format:ident, $directory:literal {
        $($variant:ident => (
            $version:literal, $parameter_count:literal, $optional:literal
            $(, without_advanced_data: $without_advanced_data:literal)?
        )),+ $(,)?
    })+) => {
        $(
            impl SpecialEventFormat for $format {
                fn php_class(self) -> &'static str {
                    match self {
                        $($format::$variant => concat!(
                            "Wotuu\\WowCombatLog\\SpecialEvents\\", $directory, "\\Versions\\",
                            $version, "\\", $directory, $version
                        )),+
                    }
                }

                fn parameter_count(self) -> (usize, usize) {
                    match self {
                        $($format::$variant => ($parameter_count, $optional)),+
                    }
                }

                fn parameter_count_without_advanced_data(self) -> Option<usize> {
                    match self {
                        $($format::$variant => None$(.or(Some($without_advanced_data)))?),+
                    }
                }
            }
        )+
    };
}

special_event_formats! {
    CombatantInfoFormat, "CombatantInfo" {
        V9SoD => ("V9SoD", 31, 0),
        V21 => ("V21", 32, 0),
        V22 => ("V22", 33, 0),
        V22Forever => ("V22Forever", 33, 0),
    }
    DamageShieldFormat, "DamageShield" {
        V9 => ("V9", 37, 0, without_advanced_data: 21),
        V9SoD => ("V9SoD", 40, 0, without_advanced_data: 22),
        V20 => ("V20", 38, 0, without_advanced_data: 21),
        V22 => ("V22", 41, 0, without_advanced_data: 22),
    }
    DamageShieldMissedFormat, "DamageShieldMissed" {
        V9 => ("V9", 14, 0),
        V20 => ("V20", 15, 1),
    }
    DamageSplitFormat, "DamageSplit" {
        V9SoD => ("V9SoD", 40, 0, without_advanced_data: 22),
        V20 => ("V20", 38, 0, without_advanced_data: 21),
        V22 => ("V22", 41, 0, without_advanced_data: 22),
    }
    EncounterEndFormat, "EncounterEnd" {
        V9 => ("V9", 5, 0),
        V20 => ("V20", 6, 0),
    }
    EncounterStartFormat, "EncounterStart" {
        V9 => ("V9", 6, 0),
        V20 => ("V20", 5, 0),
    }
    EnvironmentalDamageFormat, "EnvironmentalDamage" {
        V9 => ("V9", 35, 0, without_advanced_data: 19),
        V9SoD => ("V9SoD", 37, 0, without_advanced_data: 19),
        V20 => ("V20", 36, 0, without_advanced_data: 19),
        V22 => ("V22", 38, 0, without_advanced_data: 19),
    }
    SpellAbsorbedFormat, "SpellAbsorbed" {
        V9 => ("V9", 20, 3),
        V20 => ("V20", 21, 3),
    }
    SpellAbsorbedSupportFormat, "SpellAbsorbedSupport" {
        V9 => ("V9", 21, 3),
        V20 => ("V20", 22, 3),
    }
}

fn validate_format<F: SpecialEventFormat>(format: F, parameters: &[&str]) -> Result<(), Error> {
    if format.parameter_count_without_advanced_data() == Some(parameters.len()) {
        return Ok(());
    }

    let (parameter_count, optional_parameter_count) = format.parameter_count();

    validate(
        format.php_class(),
        parameters,
        parameter_count,
        optional_parameter_count,
    )
}

/// A versioned special event whose PHP class validates the parameter count and keeps none of
/// them: `DAMAGE_SHIELD`, `DAMAGE_SHIELD_MISSED`, `DAMAGE_SPLIT`, `ENVIRONMENTAL_DAMAGE`,
/// `SPELL_ABSORBED` and `SPELL_ABSORBED_SUPPORT`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unparsed<'a, F> {
    pub format: F,
    /// The parameters after the event name, as split.
    pub parameters: Vec<&'a str>,
}

impl<'a, F: SpecialEventFormat> Unparsed<'a, F> {
    pub fn from_parameters(format: F, parameters: Vec<&'a str>) -> Result<Self, Error> {
        validate_format(format, &parameters)?;

        Ok(Unparsed { format, parameters })
    }
}

/// `ENCOUNTER_START,2111,"Elder Leaxa",8,5,1841`; the `V9` format logs a sixth parameter that is
/// not kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncounterStart<'a> {
    pub format: EncounterStartFormat,
    pub encounter_id: i64,
    pub encounter_name: &'a str,
    pub difficulty_id: i64,
    pub group_size: i64,
    pub instance_id: i64,
}

impl<'a> EncounterStart<'a> {
    pub fn from_parameters(
        format: EncounterStartFormat,
        parameters: &[&'a str],
    ) -> Result<Self, Error> {
        validate_format(format, parameters)?;
        let properties = Properties(format.php_class());

        let encounter_id = properties.int(Some(parameters[0]), "encounterId")?;
        let difficulty_id = properties.int(Some(parameters[2]), "difficultyId")?;
        let group_size = properties.int(Some(parameters[3]), "groupSize")?;
        let instance_id = properties.int(Some(parameters[4]), "instanceID")?;

        Ok(EncounterStart {
            format,
            encounter_id,
            encounter_name: parameters[1],
            difficulty_id,
            group_size,
            instance_id,
        })
    }
}

/// `ENCOUNTER_END,2100,"Viq'Goth",8,5,1,227927`; the `V9` format has no fight time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncounterEnd<'a> {
    pub format: EncounterEndFormat,
    pub encounter_id: i64,
    pub encounter_name: &'a str,
    pub difficulty_id: i64,
    pub group_size: i64,
    pub success: i64,
    /// 0 in the `V9` format.
    pub fight_time_ms: i64,
}

impl<'a> EncounterEnd<'a> {
    pub fn from_parameters(
        format: EncounterEndFormat,
        parameters: &[&'a str],
    ) -> Result<Self, Error> {
        validate_format(format, parameters)?;
        let properties = Properties(format.php_class());

        let encounter_id = properties.int(Some(parameters[0]), "encounterId")?;
        let difficulty_id = properties.int(Some(parameters[2]), "difficultyId")?;
        let group_size = properties.int(Some(parameters[3]), "groupSize")?;
        let success = properties.int(Some(parameters[4]), "success")?;
        let fight_time_ms = match format {
            EncounterEndFormat::V9 => 0,
            EncounterEndFormat::V20 => properties.int(Some(parameters[5]), "fightTimeMS")?,
        };

        Ok(EncounterEnd {
            format,
            encounter_id,
            encounter_name: parameters[1],
            difficulty_id,
            group_size,
            success,
            fight_time_ms,
        })
    }
}

/// `COMBATANT_INFO`: a player's stats, talents, gear and auras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CombatantInfo<'a> {
    pub format: CombatantInfoFormat,
    /// Always a [`Guid::Player`].
    pub player_guid: Guid<'a>,
    pub faction: i64,
    pub strength: i64,
    pub agility: i64,
    pub stamina: i64,
    pub intellect: i64,
    /// Only the `V9SoD` and `V22Forever` formats log it; 0 otherwise.
    pub spirit: i64,
    pub dodge: i64,
    pub parry: i64,
    pub block: i64,
    /// Only the `V22` format logs it; 0 otherwise.
    pub unknown1: i64,
    pub crit_melee: i64,
    pub crit_ranged: i64,
    pub crit_spell: i64,
    pub speed: i64,
    pub lifesteal: i64,
    pub haste_melee: i64,
    pub haste_ranged: i64,
    pub haste_spell: i64,
    pub avoidance: i64,
    /// The `V9SoD` format does not log it; 0 there.
    pub mastery: i64,
    pub versatility_damage_done: i64,
    pub versatility_healing_done: i64,
    pub versatility_damage_taken: i64,
    pub armor: i64,
    pub current_spec_id: i64,
    pub talents: Vec<BracketedValue<'a>>,
    pub pvp_talents: Vec<BracketedValue<'a>>,
    pub equipped_items: Vec<BracketedValue<'a>>,
    pub interesting_auras: Vec<BracketedValue<'a>>,
    pub honor_level: i64,
    pub season: i64,
    pub rating: i64,
    /// The `V9SoD` format does not log it; 0 there.
    pub tier: i64,
}

impl<'a> CombatantInfo<'a> {
    pub fn from_parameters(
        format: CombatantInfoFormat,
        parameters: &[&'a str],
    ) -> Result<Self, Error> {
        validate_format(format, parameters)?;

        let player_guid = match Guid::create_from_guid_string(parameters[0])? {
            Some(guid @ Guid::Player(_)) => guid,
            _ => return Err(Error::PlayerGuidNotAPlayer),
        };

        let mut next_index = 1;
        let mut next = || {
            let parameter = parameters[next_index];
            next_index += 1;
            parameter
        };
        let mut int = || int_cast(next());
        let (faction, strength, agility, stamina, intellect) = (int(), int(), int(), int(), int());
        let spirit = match format {
            CombatantInfoFormat::V9SoD | CombatantInfoFormat::V22Forever => int(),
            CombatantInfoFormat::V21 | CombatantInfoFormat::V22 => 0,
        };
        let (dodge, parry, block) = (int(), int(), int());
        let unknown1 = match format {
            CombatantInfoFormat::V22 => int(),
            CombatantInfoFormat::V9SoD
            | CombatantInfoFormat::V21
            | CombatantInfoFormat::V22Forever => 0,
        };
        let (crit_melee, crit_ranged, crit_spell, speed, lifesteal) =
            (int(), int(), int(), int(), int());
        let (haste_melee, haste_ranged, haste_spell, avoidance) = (int(), int(), int(), int());
        let mastery = match format {
            CombatantInfoFormat::V9SoD => 0,
            CombatantInfoFormat::V21
            | CombatantInfoFormat::V22
            | CombatantInfoFormat::V22Forever => int(),
        };
        let (versatility_damage_done, versatility_healing_done, versatility_damage_taken) =
            (int(), int(), int());
        let (armor, current_spec_id) = (int(), int());

        let bracketed_start = next_index;
        let bracketed =
            |offset: usize| parse_bracketed_string(parameters[bracketed_start + offset]);
        let (talents, pvp_talents, equipped_items, interesting_auras) =
            (bracketed(0), bracketed(1), bracketed(2), bracketed(3));
        let trailing = |offset: usize| int_cast(parameters[bracketed_start + 4 + offset]);
        let tier = match format {
            CombatantInfoFormat::V9SoD => 0,
            CombatantInfoFormat::V21
            | CombatantInfoFormat::V22
            | CombatantInfoFormat::V22Forever => trailing(3),
        };

        Ok(CombatantInfo {
            format,
            player_guid,
            faction,
            strength,
            agility,
            stamina,
            intellect,
            spirit,
            dodge,
            parry,
            block,
            unknown1,
            crit_melee,
            crit_ranged,
            crit_spell,
            speed,
            lifesteal,
            haste_melee,
            haste_ranged,
            haste_spell,
            avoidance,
            mastery,
            versatility_damage_done,
            versatility_healing_done,
            versatility_damage_taken,
            armor,
            current_spec_id,
            talents,
            pvp_talents,
            equipped_items,
            interesting_auras,
            honor_level: trailing(0),
            season: trailing(1),
            rating: trailing(2),
            tier,
        })
    }

    /// `getAverageItemLevel()`: the item levels (second column) summed, divided by the item count
    /// minus 3 (shirt and tabard are not counted), plus 2 when the main hand's (item 16) item
    /// level is 0, else plus 1.
    pub fn average_item_level(&self) -> Result<f64, Error> {
        let sum = self
            .equipped_items
            .iter()
            .filter_map(|item| match item {
                BracketedValue::List(columns) => columns.get(1),
                _ => None,
            })
            .fold(Number::Int(0), |sum, item_level| match item_level {
                BracketedValue::Int(item_level) => sum.add(Number::Int(*item_level)),
                BracketedValue::String(item_level) => sum.add(array_sum_number(item_level)),
                BracketedValue::List(_) => sum,
            });

        let main_hand_unequipped = matches!(
            self.equipped_items.get(15),
            Some(BracketedValue::List(columns)) if columns.get(1) == Some(&BracketedValue::Int(0))
        );
        let divisor =
            self.equipped_items.len() as i64 - 3 + if main_hand_unequipped { 2 } else { 1 };

        Ok(sum.divide(divisor)?.as_float())
    }
}
