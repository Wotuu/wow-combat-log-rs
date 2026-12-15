use wow_combat_log::special::CombatantInfo;
use wow_combat_log::{CombatLogEntry, Error, Event};

/// A synthetic V22 line with the given equipped items.
fn parse_with_equipped_items(equipped_items: &str) -> CombatantInfo<'static> {
    let line: &'static str = Box::leak(
        format!(
            "3/25/2026 10:36:28.9051  COMBATANT_INFO,Player-1084-0A6C4CFA,1,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,253,[],(),{equipped_items},[],129,130,131,132"
        )
        .into_boxed_str(),
    );
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], None).unwrap();

    let Some(Event::CombatantInfo(event)) = entry.into_parsed_event() else {
        panic!("{line}");
    };

    event.data
}

#[test]
fn average_item_level_given_equipped_items_returns_the_item_levels_summed_divided_by_the_count_minus_two()
 {
    // Arrange
    let info = parse_with_equipped_items(
        "[(1,600),(2,\"610x\"),(3,1),(4,620),(5,0),(6,0),(7,0),(8,0),(9,0),(10,0),(11,0),(12,0),(13,0),(14,0),(15,0),(16,500),(17,0),(18,1)]",
    );

    // Act
    let average_item_level = info.average_item_level();

    // Assert
    assert_eq!(average_item_level, Ok(2332.0 / 16.0));
}

#[test]
fn average_item_level_given_an_unequipped_main_hand_divides_by_the_count_minus_one() {
    // Arrange
    let info = parse_with_equipped_items(
        "[(1,600),(2,610),(3,1),(4,620),(5,0),(6,0),(7,0),(8,0),(9,0),(10,0),(11,0),(12,0),(13,0),(14,0),(15,0),(16,0),(17,0),(18,1)]",
    );

    // Act
    let average_item_level = info.average_item_level();

    // Assert
    assert_eq!(average_item_level, Ok(1832.0 / 17.0));
}

#[test]
fn average_item_level_given_two_equipped_items_throws_division_by_zero() {
    // Arrange
    let info = parse_with_equipped_items("[(1,600),(2,610)]");

    // Act
    let result = info.average_item_level();

    // Assert
    assert_eq!(result, Err(Error::DivisionByZero));
    let error = result.unwrap_err();
    assert_eq!(error.to_string(), "Division by zero");
    assert_eq!(error.php_class(), "DivisionByZeroError");
}
