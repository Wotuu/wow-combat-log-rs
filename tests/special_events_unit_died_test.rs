use wow_combat_log::special::UnitDied;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

const UNIT_DIED_EVENT: &str = "3/25/2026 10:38:49.5691  UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000,Creature-0-4241-2526-8814-197398-0002C3ACE6,\"Hungry Lasher\",0xa48,0x80000000,0";

fn parse(line: &str) -> UnitDied<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry
        .parse_event(&[], Some(CombatLogVersion::RETAIL_12_0_1))
        .unwrap();

    let Some(Event::UnitDied(event)) = entry.into_parsed_event() else {
        panic!("{line}");
    };

    event.data
}

#[test]
fn parse_event_given_unit_died_event_returns_unit_died_instance() {
    // Arrange
    let mut entry = CombatLogEntry::new(UNIT_DIED_EVENT);

    // Act
    entry
        .parse_event(&[], Some(CombatLogVersion::RETAIL_12_0_1))
        .unwrap();

    // Assert
    assert_eq!(
        entry.parsed_event().map(Event::class_name),
        Some("UnitDied")
    );
}

#[test]
fn parse_event_given_unit_died_event_returns_not_unconscious() {
    // Act
    let result = parse(UNIT_DIED_EVENT);

    // Assert
    assert!(!result.unconscious_on_death);
}

#[test]
fn parse_event_given_unit_died_event_returns_correct_destination_name() {
    // Act
    let result = parse(UNIT_DIED_EVENT);

    // Assert
    assert_eq!(result.generic_data.dest_name(), "Hungry Lasher");
}

#[test]
fn parse_event_given_unit_died_event_returns_null_source_guid() {
    // Act
    let result = parse(UNIT_DIED_EVENT);

    // Assert
    assert_eq!(result.generic_data.source_guid(), Ok(None));
}

#[test]
fn parse_event_given_a_unit_that_died_unconscious_returns_unconscious() {
    // Act
    let result = parse(
        "3/25/2026 10:38:49.5691  UNIT_DIED,0000000000000000,nil,0x80000000,0x80000000,Player-1303-09231FEC,\"Riptidewave-Aggra(Português)-EU\",0x512,0x80000000,1",
    );

    // Assert
    assert!(result.unconscious_on_death);
}
