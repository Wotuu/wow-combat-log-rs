//! GUIDs: the unit, item and cast identifiers in a combat log, and the miss types that take a
//! GUID's place in some events.

use crate::error::Error;

const NIL_GUID: &str = "0000000000000000";

/// A parsed GUID. Every variant keeps the full GUID string; see [`Guid::guid`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Guid<'a> {
    BattlePet(&'a str),
    BNetAccount(&'a str),
    Cast(&'a str),
    ClientActor(&'a str),
    /// `Creature-`, `GameObject-`, `Pet-` and `Vehicle-` GUIDs.
    Creature(Creature<'a>),
    Follower(&'a str),
    Item(&'a str),
    Player(&'a str),
    Vignette(&'a str),
    Absorb(&'a str),
    Block(&'a str),
    Deflect(&'a str),
    Dodge(&'a str),
    Evade(&'a str),
    Immune(&'a str),
    Miss(&'a str),
    Parry(&'a str),
    Reflect(&'a str),
    Resist(&'a str),
}

/// The GUID type, the part before the first `-`, and what it parses into.
#[derive(Clone, Copy, PartialEq, Eq)]
enum GuidKind {
    BattlePet,
    BNetAccount,
    Cast,
    ClientActor,
    Creature,
    Follower,
    Item,
    Player,
    Vignette,
    Absorb,
    Block,
    Deflect,
    Dodge,
    Evade,
    Immune,
    Miss,
    Parry,
    Reflect,
    Resist,
}

impl GuidKind {
    fn from_guid_type(guid_type: &str) -> Option<Self> {
        Some(match guid_type {
            "BattlePet" => GuidKind::BattlePet,
            "BNetAccount" => GuidKind::BNetAccount,
            "Cast" => GuidKind::Cast,
            "ClientActor" => GuidKind::ClientActor,
            "Creature" | "GameObject" | "Pet" | "Vehicle" => GuidKind::Creature,
            "Follower" => GuidKind::Follower,
            "Item" => GuidKind::Item,
            "Player" => GuidKind::Player,
            "Vignette" => GuidKind::Vignette,
            "ABSORB" => GuidKind::Absorb,
            "BLOCK" => GuidKind::Block,
            "DEFLECT" => GuidKind::Deflect,
            "DODGE" => GuidKind::Dodge,
            "EVADE" => GuidKind::Evade,
            "IMMUNE" => GuidKind::Immune,
            "MISS" => GuidKind::Miss,
            "PARRY" => GuidKind::Parry,
            "REFLECT" => GuidKind::Reflect,
            "RESIST" => GuidKind::Resist,
            _ => return None,
        })
    }

    fn of(guid: &str) -> Option<Self> {
        if guid == NIL_GUID {
            return None;
        }

        Self::from_guid_type(guid.split('-').next().unwrap_or(guid))
    }
}

impl<'a> Guid<'a> {
    /// The miss types that can stand in a GUID's place, e.g. the InfoGUID of an evading enemy.
    pub const MISS_TYPES: [&'static str; 10] = [
        "ABSORB", "BLOCK", "DEFLECT", "DODGE", "EVADE", "IMMUNE", "MISS", "PARRY", "REFLECT",
        "RESIST",
    ];

    /// Parses a GUID string. The nil GUID and unknown GUID types are `Ok(None)`; a creature GUID
    /// with missing or non-integer parts is an [`Error::Type`].
    pub fn create_from_guid_string(guid: &'a str) -> Result<Option<Guid<'a>>, Error> {
        let Some(kind) = GuidKind::of(guid) else {
            return Ok(None);
        };

        Ok(Some(match kind {
            GuidKind::BattlePet => Guid::BattlePet(guid),
            GuidKind::BNetAccount => Guid::BNetAccount(guid),
            GuidKind::Cast => Guid::Cast(guid),
            GuidKind::ClientActor => Guid::ClientActor(guid),
            GuidKind::Creature => Guid::Creature(Creature::from_guid_string(guid)?),
            GuidKind::Follower => Guid::Follower(guid),
            GuidKind::Item => Guid::Item(guid),
            GuidKind::Player => Guid::Player(guid),
            GuidKind::Vignette => Guid::Vignette(guid),
            GuidKind::Absorb => Guid::Absorb(guid),
            GuidKind::Block => Guid::Block(guid),
            GuidKind::Deflect => Guid::Deflect(guid),
            GuidKind::Dodge => Guid::Dodge(guid),
            GuidKind::Evade => Guid::Evade(guid),
            GuidKind::Immune => Guid::Immune(guid),
            GuidKind::Miss => Guid::Miss(guid),
            GuidKind::Parry => Guid::Parry(guid),
            GuidKind::Reflect => Guid::Reflect(guid),
            GuidKind::Resist => Guid::Resist(guid),
        }))
    }

    /// Whether [`Guid::create_from_guid_string`] would return a [`Guid::Creature`], without
    /// parsing the GUID's parts.
    pub fn is_creature_guid_string(guid: &str) -> bool {
        GuidKind::of(guid) == Some(GuidKind::Creature)
    }

    /// Whether [`Guid::create_from_guid_string`] would return a [`Guid::Player`].
    pub fn is_player_guid_string(guid: &str) -> bool {
        GuidKind::of(guid) == Some(GuidKind::Player)
    }

    /// The full GUID string.
    pub fn guid(&self) -> &'a str {
        match self {
            Guid::Creature(creature) => creature.guid,
            Guid::BattlePet(guid)
            | Guid::BNetAccount(guid)
            | Guid::Cast(guid)
            | Guid::ClientActor(guid)
            | Guid::Follower(guid)
            | Guid::Item(guid)
            | Guid::Player(guid)
            | Guid::Vignette(guid)
            | Guid::Absorb(guid)
            | Guid::Block(guid)
            | Guid::Deflect(guid)
            | Guid::Dodge(guid)
            | Guid::Evade(guid)
            | Guid::Immune(guid)
            | Guid::Miss(guid)
            | Guid::Parry(guid)
            | Guid::Reflect(guid)
            | Guid::Resist(guid) => guid,
        }
    }

    /// The short PHP class name, e.g. `Creature` or `Absorb`.
    pub fn class_name(&self) -> &'static str {
        match self {
            Guid::BattlePet(_) => "BattlePet",
            Guid::BNetAccount(_) => "BNetAccount",
            Guid::Cast(_) => "Cast",
            Guid::ClientActor(_) => "ClientActor",
            Guid::Creature(_) => "Creature",
            Guid::Follower(_) => "Follower",
            Guid::Item(_) => "Item",
            Guid::Player(_) => "Player",
            Guid::Vignette(_) => "Vignette",
            Guid::Absorb(_) => "Absorb",
            Guid::Block(_) => "Block",
            Guid::Deflect(_) => "Deflect",
            Guid::Dodge(_) => "Dodge",
            Guid::Evade(_) => "Evade",
            Guid::Immune(_) => "Immune",
            Guid::Miss(_) => "Miss",
            Guid::Parry(_) => "Parry",
            Guid::Reflect(_) => "Reflect",
            Guid::Resist(_) => "Resist",
        }
    }
}

impl std::fmt::Display for Guid<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.guid())
    }
}

/// A creature, game object, pet or vehicle GUID:
/// `Creature-0-3778-2526-12117-196045-0003CA41E4`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Creature<'a> {
    guid: &'a str,
    unit_type: &'a str,
    unknown1: i64,
    server_id: i64,
    instance_id: i64,
    zone_uid: i64,
    id: i64,
    spawn_uid: &'a str,
}

impl<'a> Creature<'a> {
    pub const CREATURE_UNIT_TYPE_CREATURE: &'static str = "Creature";
    pub const CREATURE_UNIT_TYPE_PET: &'static str = "Pet";
    pub const CREATURE_UNIT_TYPE_GAME_OBJECT: &'static str = "GameObject";
    pub const CREATURE_UNIT_TYPE_VEHICLE: &'static str = "Vehicle";

    fn from_guid_string(guid: &'a str) -> Result<Self, Error> {
        let mut parts = guid.split('-');
        let mut next = || parts.next();
        let unit_type = next().unwrap_or_default();
        let unknown1 = int_property(next(), "unknown1")?;
        let server_id = int_property(next(), "serverId")?;
        let instance_id = int_property(next(), "instanceId")?;
        let zone_uid = int_property(next(), "zoneUID")?;
        let id = int_property(next(), "id")?;
        let spawn_uid = next().ok_or_else(|| type_error("null", "spawnUID", "string"))?;

        Ok(Creature {
            guid,
            unit_type,
            unknown1,
            server_id,
            instance_id,
            zone_uid,
            id,
            spawn_uid,
        })
    }

    pub fn guid(&self) -> &'a str {
        self.guid
    }

    pub fn unit_type(&self) -> &'a str {
        self.unit_type
    }

    pub fn unknown1(&self) -> i64 {
        self.unknown1
    }

    pub fn server_id(&self) -> i64 {
        self.server_id
    }

    pub fn instance_id(&self) -> i64 {
        self.instance_id
    }

    pub fn zone_uid(&self) -> i64 {
        self.zone_uid
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn spawn_uid(&self) -> &'a str {
        self.spawn_uid
    }
}

fn type_error(given: &str, property: &str, expected: &str) -> Error {
    Error::Type(format!(
        "Cannot assign {given} to property Wotuu\\WowCombatLog\\Guid\\Creature::${property} of type {expected}"
    ))
}

fn int_property(part: Option<&str>, property: &str) -> Result<i64, Error> {
    let part = part.ok_or_else(|| type_error("null", property, "int"))?;

    php_numeric_string_to_int(part).ok_or_else(|| type_error("string", property, "int"))
}

/// What PHP makes of a string assigned to an `int` property outside strict mode: a numeric string
/// (surrounding whitespace allowed) becomes an integer, a float string is truncated if it fits in
/// an `i64`, and anything else is a `TypeError` (`None`).
pub(crate) fn php_numeric_string_to_int(value: &str) -> Option<i64> {
    let is_whitespace = |c: char| matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0B' | '\x0C');
    let value = value
        .trim_start_matches(is_whitespace)
        .trim_end_matches(is_whitespace);
    let bytes = value.as_bytes();
    let digits_from = |mut index: usize| {
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        index
    };

    let mut index = 0;
    if matches!(bytes.first(), Some(b'+' | b'-')) {
        index += 1;
    }
    let integer_end = digits_from(index);
    let mut digit_count = integer_end - index;
    index = integer_end;
    let mut is_float = false;
    if bytes.get(index) == Some(&b'.') {
        is_float = true;
        let fraction_end = digits_from(index + 1);
        digit_count += fraction_end - index - 1;
        index = fraction_end;
    }
    if digit_count == 0 {
        return None;
    }
    if matches!(bytes.get(index), Some(b'e' | b'E')) {
        let mut exponent_start = index + 1;
        if matches!(bytes.get(exponent_start), Some(b'+' | b'-')) {
            exponent_start += 1;
        }
        let exponent_end = digits_from(exponent_start);
        if exponent_end > exponent_start {
            is_float = true;
            index = exponent_end;
        }
    }
    if index != bytes.len() {
        return None;
    }

    if !is_float && let Ok(integer) = value.parse::<i64>() {
        return Some(integer);
    }

    let float: f64 = value.parse().ok()?;
    if float.is_nan()
        || float >= 9_223_372_036_854_775_808.0
        || float < -9_223_372_036_854_775_808.0
    {
        return None;
    }

    Some(float as i64)
}
