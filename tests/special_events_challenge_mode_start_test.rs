use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

#[test]
fn parse_event_should_return_challenge_mode_start_event_given_challenge_mode_start_event() {
    let rows = [
        (
            "5/15 21:20:10.941  CHALLENGE_MODE_START,\"The Underrot\",1841,251,2,[9]",
            ("The Underrot", 1841, 251, 2),
            vec![9],
        ),
        (
            "5/15 21:53:59.958  CHALLENGE_MODE_START,\"Neltharus\",2519,404,4,[9]",
            ("Neltharus", 2519, 404, 4),
            vec![9],
        ),
        // A live key carries three affixes, all inside the one bracketed parameter
        (
            "8/21/2026 20:47:57.8652  CHALLENGE_MODE_START,\"Altar of Fangs\",2993,588,10,[162,10,9]",
            ("Altar of Fangs", 2993, 588, 10),
            vec![162, 10, 9],
        ),
        // A key below the level the seasonal affix unlocks at has two
        (
            "8/18/2026 20:08:29.5592  CHALLENGE_MODE_START,\"Voidscar Arena\",2923,585,7,[10,9]",
            ("Voidscar Arena", 2923, 585, 7),
            vec![10, 9],
        ),
    ];

    for (line, expected, expected_affix_ids) in rows {
        // Arrange
        let mut entry = CombatLogEntry::new(line);

        // Act
        entry
            .parse_event(&[], Some(CombatLogVersion::RETAIL_10_1_0))
            .unwrap();

        // Assert
        let Some(Event::ChallengeModeStart(event)) = entry.into_parsed_event() else {
            panic!("{line}");
        };
        let start = event.data;
        assert_eq!(
            (
                start.zone_name,
                start.instance_id,
                start.challenge_mode_id,
                start.keystone_level
            ),
            expected
        );
        assert_eq!(start.affix_ids, expected_affix_ids, "{line}");
    }
}
