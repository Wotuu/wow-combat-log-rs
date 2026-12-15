use wow_combat_log::special::MapChange;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

const MAP_CHANGE_EVENT: &str = "3/25/2026 10:36:28.9051  MAP_CHANGE,2097,\"Algeth'ar Academy\",2093.750000,1314.579956,-2429.169922,-3597.919922";

fn parse(line: &str) -> Option<MapChange<'_>> {
    let mut entry = CombatLogEntry::new(line);
    entry
        .parse_event(&[], Some(CombatLogVersion::RETAIL_12_0_1))
        .unwrap();

    match entry.into_parsed_event() {
        Some(Event::MapChange(event)) => Some(event.data),
        _ => None,
    }
}

#[test]
fn parse_event_given_map_change_event_returns_map_change_instance() {
    // Act
    let result = parse(MAP_CHANGE_EVENT);

    // Assert
    assert!(result.is_some());
}

#[test]
fn parse_event_given_map_change_event_returns_correct_ui_map_id() {
    // Act
    let result = parse(MAP_CHANGE_EVENT).unwrap();

    // Assert
    assert_eq!(result.ui_map_id, 2097);
    assert_eq!(result.ui_map_name, "Algeth'ar Academy");
}

#[test]
fn parse_event_given_map_change_event_returns_correct_coordinates() {
    // Arrange
    // yMax = parameters[2], yMin = parameters[3], xMax = parameters[4] * -1, xMin = parameters[5] * -1

    // Act
    let result = parse(MAP_CHANGE_EVENT).unwrap();

    // Assert
    assert!(
        (result.y_max - 2093.750000).abs() < 0.001,
        "{}",
        result.y_max
    );
    assert!(
        (result.y_min - 1314.579956).abs() < 0.001,
        "{}",
        result.y_min
    );
    assert!(
        (result.x_max - 2429.169922).abs() < 0.001,
        "{}",
        result.x_max
    );
    assert!(
        (result.x_min - 3597.919922).abs() < 0.001,
        "{}",
        result.x_min
    );
}
