use wow_combat_log::special::UnitDied;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, Guid};

const PARTY_KILL_EVENT: &str = "3/25/2026 10:38:49.5691  PARTY_KILL,Player-3674-0B71E4D2,\"Whisker-TwistingNether-EU\",0x512,0x80000000,Creature-0-4241-2526-8814-197398-0002C3ACE6,\"Hungry Lasher\",0xa48,0x80000000,0";

fn parse() -> Option<UnitDied<'static>> {
    let mut entry = CombatLogEntry::new(PARTY_KILL_EVENT);
    entry
        .parse_event(&[], Some(CombatLogVersion::RETAIL_12_0_1))
        .unwrap();

    match entry.into_parsed_event() {
        Some(Event::PartyKill(event)) => Some(event.data),
        _ => None,
    }
}

#[test]
fn parse_event_given_party_kill_event_returns_party_kill_instance() {
    // Act
    let result = parse();

    // Assert
    assert!(result.is_some());
}

#[test]
fn parse_event_given_party_kill_event_returns_correct_source_name() {
    // Act
    let result = parse().unwrap();

    // Assert
    assert_eq!(
        result.generic_data.source_name(),
        "Whisker-TwistingNether-EU"
    );
}

#[test]
fn parse_event_given_party_kill_event_returns_correct_dest_name() {
    // Act
    let result = parse().unwrap();

    // Assert
    assert_eq!(result.generic_data.dest_name(), "Hungry Lasher");
}

#[test]
fn parse_event_given_party_kill_event_source_guid_is_player() {
    // Act
    let result = parse().unwrap();

    // Assert
    assert!(matches!(
        result.generic_data.source_guid(),
        Ok(Some(Guid::Player(_)))
    ));
}

#[test]
fn parse_event_given_party_kill_event_is_not_unconscious() {
    // Act
    let result = parse().unwrap();

    // Assert
    assert!(!result.unconscious_on_death);
}
