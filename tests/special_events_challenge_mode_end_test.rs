use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

#[test]
fn parse_event_given_challenge_mode_end_event_returns_correct_values() {
    let rows = [
        (
            "3/25/2026 10:58:19.7931  CHALLENGE_MODE_END,2526,1,7,1233683,270.912018,470.912018",
            (2526, 1, 7, 1233683, "270.912018", "470.912018"),
        ),
        (
            "3/25/2026 10:34:12.8031  CHALLENGE_MODE_END,658,1,4,950634,200.000000,200.000000",
            (658, 1, 4, 950634, "200.000000", "200.000000"),
        ),
        (
            "3/25/2026 11:14:12.8031  CHALLENGE_MODE_END,658,0,5,2150634,0.000000,0.000000",
            (658, 0, 5, 2150634, "0.000000", "0.000000"),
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
        let Some(Event::ChallengeModeEnd(event)) = entry.into_parsed_event() else {
            panic!("{line}");
        };
        let end = event.data;
        assert_eq!(
            (
                end.instance_id,
                end.success,
                end.keystone_level,
                end.total_time_ms,
                end.unknown1,
                end.unknown2
            ),
            expected
        );
    }
}
