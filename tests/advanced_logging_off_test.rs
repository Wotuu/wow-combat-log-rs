//! Lines written with advanced logging off in the game's settings: without the advanced data block,
//! or with a block that holds zeros, which is what several Classic clients write.

use wow_combat_log::format::{AdvancedDataFormat, Format};
use wow_combat_log::suffix::Damage;
use wow_combat_log::{
    AdvancedData, CombatLogEntry, CombatLogEvent, CombatLogVersion, Error, Event, SuffixData,
};

const PLAYER_TO_CREATURE: &str = "Player-1234-0ABCDEF0,\"Somebody-Realm-EU\",0x511,0x0,Creature-0-1234-43-567-1001-00000ABCDE,\"Test Dummy\",0x10a48,0x0";

const SPELL: &str = "5176,\"Test Bolt\",0x8";

// A distinct value in every number, so reading one field from a neighbour's position cannot pass
const DAMAGE: &str = "40,53,12,8,3,4,5";

fn clients() -> [(&'static str, i64); 2] {
    [
        ("Forever", CombatLogVersion::FOREVER_1_60_1),
        ("Retail", CombatLogVersion::latest_retail()),
    ]
}

fn line(event_data: &str) -> String {
    format!("1/2/2026 12:00:01.000-5  {event_data}")
}

fn parse(line: &str, combat_log_version: i64) -> Result<Event<'_>, Error> {
    CombatLogEntry::new(line)
        .parse_event(&[], Some(combat_log_version))
        .map(|event| event.unwrap().clone())
}

/// Panics unless the line is an event without advanced data, between the units of
/// [`PLAYER_TO_CREATURE`].
fn parse_plain<'a>(line: &'a str, combat_log_version: i64) -> CombatLogEvent<'a> {
    let event = parse(line, combat_log_version).unwrap();
    let Event::CombatLogEvent(event) = event else {
        panic!("{combat_log_version} {line}: {}", event.class_name());
    };
    assert_eq!(
        event.generic_data.source_guid().unwrap().unwrap().guid(),
        "Player-1234-0ABCDEF0",
        "{line}"
    );
    assert_eq!(event.generic_data.dest_name(), "Test Dummy", "{line}");

    event
}

fn assert_damage(damage: &Damage, expected_flags: (bool, bool, bool), name: &str) {
    assert_eq!(damage.amount, 40, "{name}");
    assert_eq!(damage.raw_amount, 53, "{name}");
    assert_eq!(damage.over_kill, 12, "{name}");
    assert_eq!(damage.school, 8, "{name}");
    assert_eq!(damage.resisted, 3, "{name}");
    assert_eq!(damage.blocked, 4, "{name}");
    assert_eq!(damage.absorbed, 5, "{name}");
    assert_eq!(
        (damage.critical, damage.glancing, damage.crushing),
        expected_flags,
        "{name}"
    );
}

/// No unit, no power type and no position: only the map id is filled in.
fn advanced_data_of_zeros(combat_log_version: i64) -> String {
    let format = AdvancedDataFormat::resolve(combat_log_version).unwrap();
    let zeros_before_power_type = AdvancedData::parameter_count(format) - 11;

    format!(
        "0000000000000000,0000000000000000,{}-1,0,0,0,0.00,0.00,1414,0.0000,0",
        "0,".repeat(zeros_before_power_type)
    )
}

#[test]
fn parse_event_given_a_damage_event_without_advanced_data_returns_every_damage_field() {
    let swing = |flags: &str| format!("SWING_DAMAGE,{PLAYER_TO_CREATURE},{DAMAGE},{flags}");
    let spell = |event_name: &str, flags: &str| {
        format!("{event_name},{PLAYER_TO_CREATURE},{SPELL},{DAMAGE},{flags}")
    };
    let glancing = (false, true, false);
    let crushing = (false, false, true);
    let critical = (true, false, false);
    let none = (false, false, false);

    let mut rows = Vec::new();
    for (_, version) in clients() {
        rows.extend([
            (version, swing("nil,1,nil"), "DamageV22", glancing, None),
            (
                version,
                spell("RANGE_DAMAGE", "nil,nil,1,ST"),
                "DamageV22",
                crushing,
                Some("ST"),
            ),
            (
                version,
                spell("SPELL_DAMAGE", "1,nil,nil,AOE"),
                "DamageV22",
                critical,
                Some("AOE"),
            ),
            (
                version,
                spell("SPELL_PERIODIC_DAMAGE", "nil,nil,nil,ST"),
                "DamageV22",
                none,
                Some("ST"),
            ),
        ]);
    }
    // This client writes no damage type
    let version = CombatLogVersion::CLASSIC;
    rows.extend([
        (version, swing("nil,1,nil"), "DamageV20", glancing, None),
        (
            version,
            spell("RANGE_DAMAGE", "nil,nil,1"),
            "DamageV20",
            crushing,
            None,
        ),
        (
            version,
            spell("SPELL_DAMAGE", "1,nil,nil"),
            "DamageV20",
            critical,
            None,
        ),
        (
            version,
            spell("SPELL_PERIODIC_DAMAGE", "nil,nil,nil"),
            "DamageV20",
            none,
            None,
        ),
    ]);

    for (version, event_data, expected_class_name, expected_flags, expected_damage_type) in rows {
        // Arrange
        let name = format!("{version} {event_data}");
        let line = line(&event_data);

        // Act
        let event = parse_plain(&line, version);

        // Assert
        assert_eq!(
            event.prefix.range().is_none(),
            event_data.starts_with("SWING_DAMAGE"),
            "{name}"
        );
        assert_eq!(event.suffix.class_name(), expected_class_name, "{name}");
        let damage = event.suffix.damage().unwrap();
        assert_damage(damage, expected_flags, &name);
        assert_eq!(damage.damage_type, expected_damage_type, "{name}");
    }
}

#[test]
fn parse_event_given_a_spell_damage_support_without_advanced_data_returns_every_damage_field() {
    // Arrange
    let line = line(&format!(
        "SPELL_DAMAGE_SUPPORT,{PLAYER_TO_CREATURE},{SPELL},{DAMAGE},1,nil,nil,Player-1234-0FEDCBA0"
    ));

    for (client, version) in clients() {
        // Act
        let event = parse_plain(&line, version);

        // Assert
        assert_eq!(event.suffix.class_name(), "DamageSupportV22", "{client}");
        let SuffixData::DamageSupport(_, support) = &event.suffix else {
            panic!("{client}: {:?}", event.suffix);
        };
        assert_damage(&support.damage, (true, false, false), client);
        assert_eq!(
            support.support_guid.as_ref().map(|guid| guid.guid()),
            Some("Player-1234-0FEDCBA0"),
            "{client}"
        );
    }
}

#[test]
fn parse_event_given_a_heal_event_without_advanced_data_returns_every_heal_field() {
    let rows = [
        ("SPELL_HEAL", "1", true),
        ("SPELL_PERIODIC_HEAL", "nil", false),
    ];

    for (client, version) in clients() {
        for (event_name, critical, expected_critical) in rows {
            // Arrange
            let line = line(&format!(
                "{event_name},{PLAYER_TO_CREATURE},{SPELL},61,72,13,4,{critical}"
            ));

            // Act
            let event = parse_plain(&line, version);

            // Assert
            let SuffixData::Heal(heal) = &event.suffix else {
                panic!("{client} {event_name}: {:?}", event.suffix);
            };
            assert_eq!(heal.amount, 61, "{client} {event_name}");
            assert_eq!(heal.base_amount, 72, "{client} {event_name}");
            assert_eq!(heal.over_healing, 13, "{client} {event_name}");
            assert_eq!(heal.absorbed, 4, "{client} {event_name}");
            assert_eq!(heal.critical, expected_critical, "{client} {event_name}");
        }
    }
}

#[test]
fn parse_event_given_a_spell_periodic_drain_without_advanced_data_returns_every_drain_field() {
    // Arrange
    let line = line(&format!(
        "SPELL_PERIODIC_DRAIN,{PLAYER_TO_CREATURE},{SPELL},50,27,3,1000"
    ));

    for (client, version) in clients() {
        // Act
        let event = parse_plain(&line, version);

        // Assert
        let SuffixData::Drain(drain) = &event.suffix else {
            panic!("{client}: {:?}", event.suffix);
        };
        assert_eq!(drain.leech.amount, 50, "{client}");
        assert_eq!(drain.leech.power_type, 27, "{client}");
        assert_eq!(drain.leech.extra_amount, 3, "{client}");
        assert_eq!(drain.max_power, Some(1000), "{client}");
    }
}

#[test]
fn parse_event_given_a_spell_periodic_leech_without_advanced_data_returns_every_leech_field() {
    // Arrange
    let line = line(&format!(
        "SPELL_PERIODIC_LEECH,{PLAYER_TO_CREATURE},{SPELL},51,28,4,1000"
    ));

    for (client, version) in clients() {
        // Act
        let event = parse_plain(&line, version);

        // Assert
        let SuffixData::Leech(leech) = &event.suffix else {
            panic!("{client}: {:?}", event.suffix);
        };
        assert_eq!(leech.amount, 51, "{client}");
        assert_eq!(leech.power_type, 28, "{client}");
        assert_eq!(leech.extra_amount, 4, "{client}");
    }
}

#[test]
fn parse_event_given_a_spell_cast_success_without_advanced_data_returns_the_spell() {
    // Arrange
    let line = line(&format!("SPELL_CAST_SUCCESS,{PLAYER_TO_CREATURE},{SPELL}"));

    for (client, version) in clients() {
        // Act
        let event = parse_plain(&line, version);

        // Assert
        assert_eq!(event.suffix, SuffixData::CastSuccess, "{client}");
        let spell = event.prefix.range().unwrap();
        assert_eq!(spell.spell_id(), 5176, "{client}");
        assert_eq!(spell.spell_name(), "Test Bolt", "{client}");
        assert_eq!(spell.spell_school(), "0x8", "{client}");
    }
}

/// Per special damage event: the version, the event name, the parameters before and after the
/// advanced data block, and the class name.
fn special_damage_events() -> Vec<(i64, &'static str, String, String, &'static str)> {
    let retail = CombatLogVersion::latest_retail();
    let forever = CombatLogVersion::FOREVER_1_60_1;
    let retail_10_1_0 = CombatLogVersion::RETAIL_10_1_0;
    let classic = CombatLogVersion::CLASSIC;
    let sod = CombatLogVersion::CLASSIC_SOD_1_15_5;
    let damage = format!("{DAMAGE},nil,nil,nil");
    let typed_damage = format!("{damage},AOE");

    let mut rows = Vec::new();
    for (version, event_name, after, class_name) in [
        (forever, "DAMAGE_SPLIT", &typed_damage, "DamageSplitV22"),
        (retail, "DAMAGE_SPLIT", &typed_damage, "DamageSplitV22"),
        (retail_10_1_0, "DAMAGE_SPLIT", &damage, "DamageSplitV20"),
        (classic, "DAMAGE_SPLIT", &damage, "DamageSplitV20"),
        (sod, "DAMAGE_SPLIT", &typed_damage, "DamageSplitV9SoD"),
        (forever, "DAMAGE_SHIELD", &typed_damage, "DamageShieldV22"),
        (retail, "DAMAGE_SHIELD", &typed_damage, "DamageShieldV22"),
        (retail_10_1_0, "DAMAGE_SHIELD", &damage, "DamageShieldV20"),
        (classic, "DAMAGE_SHIELD", &damage, "DamageShieldV9"),
        (sod, "DAMAGE_SHIELD", &typed_damage, "DamageShieldV9SoD"),
    ] {
        let before = format!("{PLAYER_TO_CREATURE},{SPELL}");
        rows.push((version, event_name, before, after.clone(), class_name));
    }
    for (version, class_name) in [
        (forever, "EnvironmentalDamageV22"),
        (retail, "EnvironmentalDamageV22"),
        (retail_10_1_0, "EnvironmentalDamageV20"),
        (classic, "EnvironmentalDamageV9"),
        (sod, "EnvironmentalDamageV9SoD"),
    ] {
        let before = PLAYER_TO_CREATURE.to_string();
        let after = format!("Falling,{damage}");
        rows.push((version, "ENVIRONMENTAL_DAMAGE", before, after, class_name));
    }

    rows
}

#[test]
fn parse_event_given_a_special_damage_event_without_advanced_data_returns_the_event() {
    for (version, event_name, before, after, expected_class_name) in special_damage_events() {
        // Arrange
        let line = line(&format!("{event_name},{before},{after}"));

        // Act
        let result = parse(&line, version).map(|event| event.class_name());

        // Assert
        assert_eq!(result, Ok(expected_class_name), "{version} {event_name}");
    }
}

#[test]
fn parse_event_given_a_special_damage_event_with_part_of_the_advanced_data_throws() {
    for (version, event_name, before, after, expected_class_name) in special_damage_events() {
        // Arrange
        let line = line(&format!("{event_name},{before},0,{after}"));

        // Act
        let result = parse(&line, version).map(|event| event.class_name());

        // Assert
        let Err(Error::InvalidParameterCount { class, .. }) = result else {
            panic!("{version} {event_name}: {result:?}");
        };
        assert!(class.ends_with(expected_class_name), "{class}");
    }
}

#[test]
fn parse_event_given_the_most_parameters_an_event_has_without_advanced_data_returns_a_plain_event()
{
    // Arrange
    let line = line(&format!(
        "SPELL_DAMAGE_SUPPORT,{PLAYER_TO_CREATURE},{SPELL},{DAMAGE},nil,nil,nil,Player-1234-0FEDCBA0"
    ));

    for &(version, _) in CombatLogVersion::ALL {
        // Act
        let event = parse(&line, version).unwrap();

        // Assert
        assert_eq!(event.class_name(), "CombatLogEvent", "{version}");
    }
}

#[test]
fn parse_event_given_the_fewest_parameters_an_event_has_with_advanced_data_returns_an_advanced_event()
 {
    for &(version, _) in CombatLogVersion::ALL {
        // Arrange
        let line = line(&format!(
            "SPELL_CAST_SUCCESS,{PLAYER_TO_CREATURE},{SPELL},{}",
            advanced_data_of_zeros(version)
        ));

        // Act
        let event = parse(&line, version).unwrap();

        // Assert
        assert_eq!(event.class_name(), "AdvancedCombatLogEvent", "{version}");
    }
}

#[test]
fn parse_event_given_advanced_data_of_zeros_returns_no_unit_and_every_damage_field() {
    for &(version, _) in CombatLogVersion::ALL {
        // Arrange
        let name = version.to_string();
        let line = line(&format!(
            "SPELL_DAMAGE,{PLAYER_TO_CREATURE},{SPELL},{},{DAMAGE},1,nil,nil",
            advanced_data_of_zeros(version)
        ));

        // Act
        let event = parse(&line, version).unwrap();

        // Assert
        let Event::AdvancedCombatLogEvent(event) = event else {
            panic!("{version}: {}", event.class_name());
        };
        let advanced_data = &event.advanced_data;
        assert_eq!(advanced_data.info_guid(), Ok(None), "{version}");
        assert_eq!(advanced_data.owner_guid(), Ok(None), "{version}");
        assert_eq!(advanced_data.max_hp(), 0, "{version}");
        assert_eq!(advanced_data.power_type(), [-1], "{version}");
        assert_eq!(advanced_data.ui_map_id(), 1414, "{version}");
        assert_eq!(advanced_data.level(), 0, "{version}");
        assert_damage(event.suffix.damage().unwrap(), (true, false, false), &name);
    }
}
