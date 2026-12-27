//! The events of the WoW: Forever client, each parsed with the version its header line selects.

use wow_combat_log::format::{
    AdvancedDataFormat, DamageShieldFormat, EnergizeFormat, EnvironmentalDamageFormat, MissedFormat,
};
use wow_combat_log::{
    AdvancedCombatLogEvent, CombatLogEntry, CombatLogVersion, Event, Guid, Suffix, SuffixData,
};

const PLAYER_TO_CREATURE: &str = r#"Player-1234-0ABCDEF0,"Somebody-Realm-EU",0x511,0x0,Creature-0-1234-43-567-1001-00000ABCDE,"Test Dummy",0x10a48,0x0"#;

const PLAYER_TO_ITSELF: &str = r#"Player-1234-0ABCDEF0,"Somebody-Realm-EU",0x511,0x0,Player-1234-0ABCDEF0,"Somebody-Realm-EU",0x511,0x0"#;

/// A distinct value in every field, so reading one field from a neighbour's position cannot pass.
const ADVANCED_DATA: &str = "Pet-0-1234-43-567-1002-0100ABCDEF,Player-1234-0ABCDEF0,501,702,103,24,605,6,7,95,3|4,47|5,100|8,25|2,-101.25,202.50,1414,1.2345,13";

fn header(advanced_log_enabled: i64) -> String {
    format!(
        "1/2/2026 12:00:00.000-5  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,{advanced_log_enabled},BUILD_VERSION,1.60.1,PROJECT_ID,18"
    )
}

fn parse(line: &str, combat_log_version: Option<i64>) -> Event<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry
        .parse_event(&[], combat_log_version)
        .unwrap_or_else(|error| panic!("{line}: {error}"));

    entry.into_parsed_event().unwrap()
}

fn parse_after_header(line: &str, advanced_log_enabled: i64) -> Event<'_> {
    let header = header(advanced_log_enabled);
    let Event::CombatLogVersion(header) = parse(&header, None) else {
        panic!("{header}");
    };

    parse(line, Some(header.data.version_long))
}

/// The event, which must have advanced data in the `V22` format.
fn parse_advanced(line: &str) -> AdvancedCombatLogEvent<'_> {
    let Event::AdvancedCombatLogEvent(event) = parse_after_header(line, 1) else {
        panic!("not an advanced combat log event: {line}");
    };
    assert_eq!(
        event.advanced_data.format(),
        AdvancedDataFormat::V22,
        "{line}"
    );

    event
}

#[test]
fn parse_event_given_the_header_of_the_forever_client_returns_its_registered_version() {
    for (advanced_log_enabled, expected_advanced_log_enabled) in [(0, false), (1, true)] {
        // Arrange
        let header = header(advanced_log_enabled);

        // Act
        let event = parse(&header, None);

        // Assert
        let Event::CombatLogVersion(event) = event else {
            panic!("{header}");
        };
        assert_eq!(event.data.version_long, CombatLogVersion::FOREVER_1_60_1);
        assert!(CombatLogVersion::is_registered(event.data.version_long));
        assert_eq!(event.data.build_version, "1.60.1");
        assert_eq!(event.data.project_id, 18);
        assert_eq!(
            event.data.advanced_log_enabled,
            expected_advanced_log_enabled
        );
    }
}

/// The header's advanced logging flag does not choose the layout: a line with the advanced data is
/// an advanced event whatever the flag says.
#[test]
fn parse_event_given_a_spell_cast_success_returns_every_advanced_data_field() {
    // Arrange
    let line = format!(
        "1/2/2026 12:00:01.000-5  SPELL_CAST_SUCCESS,{PLAYER_TO_CREATURE},768,\"Test Form\",0x1,{ADVANCED_DATA}"
    );

    for advanced_log_enabled in [0, 1] {
        // Act
        let event = parse_after_header(&line, advanced_log_enabled);

        // Assert
        let Event::AdvancedCombatLogEvent(event) = event else {
            panic!("{event:?}");
        };
        assert_eq!(event.suffix.kind(), Suffix::CastSuccess);
        let advanced_data = &event.advanced_data;
        assert_eq!(advanced_data.format(), AdvancedDataFormat::V22);
        assert_eq!(
            advanced_data.info_guid().unwrap().unwrap().guid(),
            "Pet-0-1234-43-567-1002-0100ABCDEF"
        );
        assert_eq!(
            advanced_data.owner_guid().unwrap().unwrap().guid(),
            "Player-1234-0ABCDEF0"
        );
        assert_eq!(advanced_data.current_hp(), 501);
        assert_eq!(advanced_data.max_hp(), 702);
        assert_eq!(advanced_data.attack_power(), 103);
        assert_eq!(advanced_data.spell_power(), 24);
        assert_eq!(advanced_data.armor(), 605);
        assert_eq!(advanced_data.unknown1(), Some(6));
        assert_eq!(advanced_data.unknown2(), Some(7));
        assert_eq!(advanced_data.absorb(), 95);
        assert_eq!(advanced_data.power_type(), [3, 4]);
        assert_eq!(advanced_data.current_power(), [47, 5]);
        assert_eq!(advanced_data.max_power(), [100, 8]);
        assert_eq!(advanced_data.power_cost(), [25, 2]);
        assert_eq!(advanced_data.position_x(), -202.5);
        assert_eq!(advanced_data.position_y(), -101.25);
        assert_eq!(advanced_data.ui_map_id(), 1414);
        assert_eq!(advanced_data.facing(), 1.2345);
        assert_eq!(advanced_data.level(), 13);
    }
}

#[test]
fn parse_event_given_a_damage_event_returns_every_damage_field() {
    let swing = |event_name: &str, flags: &str| {
        format!(
            "1/2/2026 12:00:01.000-5  {event_name},{PLAYER_TO_CREATURE},{ADVANCED_DATA},40,53,12,8,3,4,5,{flags}"
        )
    };
    let spell = |event_name: &str, flags: &str| {
        format!(
            "1/2/2026 12:00:01.000-5  {event_name},{PLAYER_TO_CREATURE},5176,\"Test Bolt\",0x8,{ADVANCED_DATA},40,53,12,8,3,4,5,{flags}"
        )
    };
    let rows = [
        (
            "SWING_DAMAGE glancing",
            swing("SWING_DAMAGE", "nil,1,nil"),
            "DamageV22",
            (false, true, false),
            None,
        ),
        (
            "SWING_DAMAGE_LANDED crushing",
            swing("SWING_DAMAGE_LANDED", "nil,nil,1"),
            "DamageLandedV22",
            (false, false, true),
            None,
        ),
        (
            "RANGE_DAMAGE single target",
            spell("RANGE_DAMAGE", "nil,nil,nil,ST"),
            "DamageV22",
            (false, false, false),
            Some("ST"),
        ),
        (
            "SPELL_DAMAGE area, critical",
            spell("SPELL_DAMAGE", "1,nil,nil,AOE"),
            "DamageV22",
            (true, false, false),
            Some("AOE"),
        ),
        (
            "SPELL_PERIODIC_DAMAGE",
            spell("SPELL_PERIODIC_DAMAGE", "nil,nil,nil,ST"),
            "DamageV22",
            (false, false, false),
            Some("ST"),
        ),
    ];

    for (name, line, expected_class_name, expected_flags, expected_damage_type) in rows {
        // Act
        let event = parse_advanced(&line);

        // Assert
        assert_eq!(event.suffix.class_name(), expected_class_name, "{name}");
        let damage = event.suffix.damage().unwrap();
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
        assert_eq!(damage.damage_type, expected_damage_type, "{name}");
    }
}

#[test]
fn parse_event_given_a_heal_event_returns_every_heal_field() {
    let rows = [
        ("SPELL_HEAL", "1", true),
        ("SPELL_PERIODIC_HEAL", "nil", false),
    ];

    for (event_name, critical, expected_critical) in rows {
        // Arrange
        let line = format!(
            "1/2/2026 12:00:01.000-5  {event_name},{PLAYER_TO_ITSELF},774,\"Test Heal\",0x8,{ADVANCED_DATA},61,72,13,4,{critical}"
        );

        // Act
        let event = parse_advanced(&line);

        // Assert
        let SuffixData::Heal(heal) = &event.suffix else {
            panic!("{event_name}: {:?}", event.suffix);
        };
        assert_eq!(heal.amount, 61, "{event_name}");
        assert_eq!(heal.base_amount, 72, "{event_name}");
        assert_eq!(heal.over_healing, 13, "{event_name}");
        assert_eq!(heal.absorbed, 4, "{event_name}");
        assert_eq!(heal.critical, expected_critical, "{event_name}");
    }
}

#[test]
fn parse_event_given_an_energize_event_returns_every_energize_field() {
    for event_name in ["SPELL_ENERGIZE", "SPELL_PERIODIC_ENERGIZE"] {
        // Arrange
        let line = format!(
            "1/2/2026 12:00:01.000-5  {event_name},{PLAYER_TO_ITSELF},2645,\"Test Energize\",0x1,{ADVANCED_DATA},2.0000,1.0000,4,5"
        );

        // Act
        let event = parse_advanced(&line);

        // Assert
        assert_eq!(
            event.suffix.kind(),
            Suffix::Energize(EnergizeFormat::V22),
            "{event_name}"
        );
        let SuffixData::Energize(_, energize) = &event.suffix else {
            panic!("{event_name}: {:?}", event.suffix);
        };
        assert_eq!(energize.amount, 2.0, "{event_name}");
        assert_eq!(energize.over_energize, 1.0, "{event_name}");
        assert_eq!(energize.power_type, 4, "{event_name}");
        assert_eq!(energize.max_power, Some(5), "{event_name}");
    }
}

#[test]
fn parse_event_given_a_spell_drain_returns_every_drain_field() {
    // Arrange
    let line = format!(
        "1/2/2026 12:00:01.000-5  SPELL_DRAIN,{PLAYER_TO_CREATURE},5138,\"Test Drain\",0x20,{ADVANCED_DATA},50,27,3,1000"
    );

    // Act
    let event = parse_advanced(&line);

    // Assert
    let SuffixData::Drain(drain) = &event.suffix else {
        panic!("{:?}", event.suffix);
    };
    assert_eq!(drain.leech.amount, 50);
    assert_eq!(drain.leech.power_type, 27);
    assert_eq!(drain.leech.extra_amount, 3);
    assert_eq!(drain.max_power, Some(1000));
}

#[test]
fn parse_event_given_a_missed_event_returns_every_missed_field() {
    let rows = [
        ("SPELL_MISSED", "PARRY,nil,ST", "PARRY", 0, 0, "ST"),
        ("SPELL_MISSED", "BLOCK,nil,14,ST", "BLOCK", 14, 0, "ST"),
        ("SPELL_MISSED", "RESIST,nil,15,ST", "RESIST", 15, 0, "ST"),
        (
            "SPELL_MISSED",
            "ABSORB,nil,16,27,nil,AOE",
            "ABSORB",
            16,
            27,
            "AOE",
        ),
        (
            "SPELL_PERIODIC_MISSED",
            "IMMUNE,nil,ST",
            "IMMUNE",
            0,
            0,
            "ST",
        ),
    ];

    for (
        event_name,
        suffix_parameters,
        expected_miss_type,
        expected_amount_missed,
        expected_amount_total,
        expected_damage_type,
    ) in rows
    {
        // Arrange
        let line = format!(
            "1/2/2026 12:00:01.000-5  {event_name},{PLAYER_TO_CREATURE},5176,\"Test Bolt\",0x8,{suffix_parameters}"
        );

        // Act
        let event = parse_after_header(&line, 1);

        // Assert
        let Event::CombatLogEvent(event) = event else {
            panic!("{line}");
        };
        assert_eq!(
            event.suffix.kind(),
            Suffix::Missed(MissedFormat::V22),
            "{line}"
        );
        let SuffixData::Missed(_, missed) = &event.suffix else {
            panic!("{line}");
        };
        assert_eq!(
            Some(&missed.miss_type),
            Guid::create_from_guid_string(expected_miss_type)
                .unwrap()
                .as_ref(),
            "{line}"
        );
        assert!(!missed.off_hand, "{line}");
        assert_eq!(missed.amount_missed, expected_amount_missed, "{line}");
        assert_eq!(missed.amount_total, expected_amount_total, "{line}");
        assert!(!missed.critical, "{line}");
        assert_eq!(missed.damage_type, Some(expected_damage_type), "{line}");
    }
}

#[test]
fn parse_event_given_a_damage_shield_returns_damage_shield_v22() {
    // Arrange
    let line = format!(
        "1/2/2026 12:00:01.000-5  DAMAGE_SHIELD,{PLAYER_TO_CREATURE},467,\"Test Thorns\",0x8,{ADVANCED_DATA},3,3,-1,8,0,0,0,nil,nil,nil,AOE"
    );

    // Act
    let event = parse_after_header(&line, 1);

    // Assert
    let Event::DamageShield(event) = event else {
        panic!("{event:?}");
    };
    assert_eq!(event.data.format, DamageShieldFormat::V22);
}

#[test]
fn parse_event_given_environmental_damage_returns_environmental_damage_v22() {
    // Arrange
    let line = format!(
        "1/2/2026 12:00:01.000-5  ENVIRONMENTAL_DAMAGE,0000000000000000,nil,0x80000000,0x80000000,Player-1234-0ABCDEF0,\"Somebody-Realm-EU\",0x511,0x0,{ADVANCED_DATA},Falling,31,31,0,1,0,0,0,nil,nil,nil"
    );

    // Act
    let event = parse_after_header(&line, 1);

    // Assert
    let Event::EnvironmentalDamage(event) = event else {
        panic!("{event:?}");
    };
    assert_eq!(event.data.format, EnvironmentalDamageFormat::V22);
}
