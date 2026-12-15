use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

#[test]
fn parse_event_given_zone_change_event_returns_correct_values() {
    let rows = [
        (
            "3/25/2026 10:36:28.9051  ZONE_CHANGE,2526,\"Algeth'ar Academy\",23",
            (2526, "Algeth'ar Academy", "23"),
        ),
        (
            "3/25/2026 10:16:13.2761  ZONE_CHANGE,658,\"Pit of Saron\",23",
            (658, "Pit of Saron", "23"),
        ),
    ];

    for (line, expected) in rows {
        // Arrange
        let mut entry = CombatLogEntry::new(line);

        // Act
        entry
            .parse_event(&[], Some(CombatLogVersion::RETAIL_12_0_1))
            .unwrap();

        // Assert
        let Some(Event::ZoneChange(event)) = entry.into_parsed_event() else {
            panic!("{line}");
        };
        assert_eq!(
            (
                event.data.zone_id,
                event.data.zone_name,
                event.data.difficulty_id
            ),
            expected
        );
    }
}
