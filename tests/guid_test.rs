use wow_combat_log::{Creature, Guid};

fn creature(guid: &str) -> Creature<'_> {
    match Guid::create_from_guid_string(guid) {
        Ok(Some(Guid::Creature(creature))) => creature,
        other => panic!("{guid} is not a creature: {other:?}"),
    }
}

#[test]
fn create_from_guid_string_given_zero_guid_returns_null() {
    // Act
    let result = Guid::create_from_guid_string("0000000000000000");

    // Assert
    assert_eq!(result, Ok(None));
}

#[test]
fn create_from_guid_string_given_player_guid_returns_player_instance() {
    // Arrange
    let guid_string = "Player-580-0AE12FF4";

    // Act
    let result = Guid::create_from_guid_string(guid_string).unwrap().unwrap();

    // Assert
    assert_eq!(result, Guid::Player(guid_string));
    assert_eq!(result.guid(), guid_string);
    assert_eq!(result.to_string(), guid_string);
}

#[test]
fn create_from_guid_string_given_creature_guid_returns_creature_instance_with_correct_fields() {
    // Arrange
    let guid_string = "Creature-0-4241-2526-8814-197219-000043ACE6";

    // Act
    let result = creature(guid_string);

    // Assert
    assert_eq!(result.guid(), guid_string);
    assert_eq!(result.unit_type(), Creature::CREATURE_UNIT_TYPE_CREATURE);
    assert_eq!(result.unknown1(), 0);
    assert_eq!(result.server_id(), 4241);
    assert_eq!(result.instance_id(), 2526);
    assert_eq!(result.zone_uid(), 8814);
    assert_eq!(result.id(), 197219);
    assert_eq!(result.spawn_uid(), "000043ACE6");
}

#[test]
fn create_from_guid_string_given_a_creature_mapped_guid_type_returns_a_creature_with_that_unit_type()
 {
    let cases = [
        (
            "Pet",
            "Pet-0-4241-2526-8814-165189-0203C3ACE6",
            Creature::CREATURE_UNIT_TYPE_PET,
        ),
        (
            "GameObject",
            "GameObject-0-4241-2526-8814-165189-0203C3ACE6",
            Creature::CREATURE_UNIT_TYPE_GAME_OBJECT,
        ),
        (
            "Vehicle",
            "Vehicle-0-4241-2526-8814-165189-0203C3ACE6",
            Creature::CREATURE_UNIT_TYPE_VEHICLE,
        ),
    ];

    for (name, guid_string, expected_unit_type) in cases {
        let result = creature(guid_string);

        assert_eq!(result.unit_type(), expected_unit_type, "{name}");
        assert_eq!(result.id(), 165189, "{name}");
    }
}

#[test]
fn create_from_guid_string_given_an_unknown_guid_type_returns_null() {
    // Act
    let result =
        Guid::create_from_guid_string("SomeUnknownPrefix-0-4241-2526-8814-197219-000043ACE6");

    // Assert
    assert_eq!(result, Ok(None));
}

#[test]
fn create_from_guid_string_given_absorb_miss_type_returns_absorb_instance() {
    // Act
    let result = Guid::create_from_guid_string("ABSORB");

    // Assert
    assert_eq!(result, Ok(Some(Guid::Absorb("ABSORB"))));
}

#[test]
fn create_from_guid_string_given_miss_miss_type_returns_miss_instance() {
    // Act
    let result = Guid::create_from_guid_string("MISS");

    // Assert
    assert_eq!(result, Ok(Some(Guid::Miss("MISS"))));
}

#[test]
fn is_creature_guid_string_given_a_creature_mapped_prefix_returns_true() {
    let cases = [
        ("Creature", "Creature-0-4241-2526-8814-197219-000043ACE6"),
        (
            "GameObject",
            "GameObject-0-4241-2526-8814-197219-000043ACE6",
        ),
        ("Pet", "Pet-0-4241-2526-8814-197219-000043ACE6"),
        ("Vehicle", "Vehicle-0-4241-2526-8814-197219-000043ACE6"),
    ];

    for (name, guid_string) in cases {
        assert!(Guid::is_creature_guid_string(guid_string), "{name}");
    }
}

#[test]
fn is_creature_guid_string_given_a_non_creature_mapped_guid_returns_false() {
    let cases = [
        ("Player", "Player-580-0AE12FF4"),
        ("Item", "Item-0-0-0-0-197219-000043ACE6"),
        ("nil GUID", "0000000000000000"),
        ("MISS type", "MISS"),
        (
            "unknown prefix",
            "SomeUnknownPrefix-0-4241-2526-8814-197219-000043ACE6",
        ),
        ("empty string", ""),
    ];

    for (name, guid_string) in cases {
        assert!(!Guid::is_creature_guid_string(guid_string), "{name}");
    }
}

#[test]
fn is_player_guid_string_given_a_player_guid_returns_true() {
    // Act
    let result = Guid::is_player_guid_string("Player-580-0AE12FF4");

    // Assert
    assert!(result);
}

#[test]
fn is_player_guid_string_given_a_non_player_guid_returns_false() {
    let cases = [
        ("Creature", "Creature-0-4241-2526-8814-197219-000043ACE6"),
        (
            "GameObject",
            "GameObject-0-4241-2526-8814-197219-000043ACE6",
        ),
        ("Item", "Item-0-0-0-0-197219-000043ACE6"),
        ("nil GUID", "0000000000000000"),
        ("MISS type", "MISS"),
        (
            "unknown prefix",
            "SomeUnknownPrefix-0-4241-2526-8814-197219-000043ACE6",
        ),
        ("empty string", ""),
    ];

    for (name, guid_string) in cases {
        assert!(!Guid::is_player_guid_string(guid_string), "{name}");
    }
}

#[test]
fn create_from_guid_string_given_numeric_creature_parts_coerces_them_like_php() {
    let cases = [
        ("surrounding whitespace", "Creature- 12 -1-2-3-4-5", 12),
        ("plus sign", "Creature-+5-1-2-3-4-5", 5),
        ("fraction truncated", "Creature-1.9-1-2-3-4-5", 1),
        ("exponent", "Creature-1e3-1-2-3-4-5", 1000),
        ("leading zeros", "Creature-0007-1-2-3-4-5", 7),
        (
            "i64 max",
            "Creature-9223372036854775807-1-2-3-4-5",
            i64::MAX,
        ),
    ];

    for (name, guid_string, expected_unknown1) in cases {
        assert_eq!(
            creature(guid_string).unknown1(),
            expected_unknown1,
            "{name}"
        );
    }
}

#[test]
fn create_from_guid_string_given_a_creature_part_that_is_not_an_integer_throws_type_error() {
    let cases = [
        ("missing part", "Creature-0-1-2-3-4"),
        ("empty part", "Creature--1-2-3-4-5"),
        ("letters", "Creature-a-1-2-3-4-5"),
        ("leading numeric", "Creature-12abc-1-2-3-4-5"),
        ("hexadecimal", "Creature-0x1A-1-2-3-4-5"),
        ("beyond i64", "Creature-9223372036854775808-1-2-3-4-5"),
        ("infinite", "Creature-1e400-1-2-3-4-5"),
    ];

    for (name, guid_string) in cases {
        let error = Guid::create_from_guid_string(guid_string).unwrap_err();

        assert_eq!(error.php_class(), "TypeError", "{name}");
    }
}

#[test]
fn create_from_guid_string_given_extra_creature_parts_ignores_them() {
    // Act
    let result = creature("Creature-0-1-2-3-4-5-6-7");

    // Assert
    assert_eq!(result.spawn_uid(), "5");
}
