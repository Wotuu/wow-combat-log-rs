use wow_combat_log::{BaseEvent, CombatLogEntry, CombatLogVersion, Event, Timestamp};

/// `EncounterEndBuilder::create()`.
fn create(combat_log_version: i64, parameters: Vec<&str>) -> Event<'_> {
    let base = BaseEvent::new(
        combat_log_version,
        Timestamp::parse("3/25/2026 10:41:20.1521").unwrap(),
        "ENCOUNTER_END",
        "",
    );

    Event::create(base, parameters).unwrap()
}

#[test]
fn parse_event_given_encounter_end_event_returns_correct_values() {
    let rows = [
        (
            "3/25/2026 10:41:20.1521  ENCOUNTER_END,2563,\"Overgrown Ancient\",8,5,1,72137",
            (2563, "Overgrown Ancient", 8, 5, 1, 72137),
        ),
        (
            "3/25/2026 10:46:48.8171  ENCOUNTER_END,2564,\"Crawth\",8,5,1,133503",
            (2564, "Crawth", 8, 5, 1, 133503),
        ),
        (
            "3/25/2026 10:45:48.8171  ENCOUNTER_END,2564,\"Crawth\",8,5,0,73503",
            (2564, "Crawth", 8, 5, 0, 73503),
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
        let Some(event) = entry.into_parsed_event() else {
            panic!("{line}");
        };
        assert_eq!(event.class_name(), "EncounterEndV20");
        let Event::EncounterEnd(event) = event else {
            panic!("{line}");
        };
        let end = event.data;
        assert_eq!(
            (
                end.encounter_id,
                end.encounter_name,
                end.difficulty_id,
                end.group_size,
                end.success,
                end.fight_time_ms
            ),
            expected
        );
    }
}

#[test]
fn create_given_classic_version_returns_encounter_end_v9() {
    // Act
    let result = create(
        CombatLogVersion::CLASSIC,
        vec!["665", "Gehennas", "226", "20", "1"],
    );

    // Assert
    assert_eq!(result.class_name(), "EncounterEndV9");
}

#[test]
fn create_given_a_classic_version_returns_encounter_end_v9_with_each_field() {
    let versions = [
        CombatLogVersion::CLASSIC,
        CombatLogVersion::CLASSIC_TBC_2_5_5,
        CombatLogVersion::CLASSIC_SOD_1_15_5,
        CombatLogVersion::CLASSIC_SOD_1_15_6,
        CombatLogVersion::CLASSIC_SOD_1_15_7,
    ];

    for combat_log_version in versions {
        // Act
        let result = create(
            combat_log_version,
            vec!["665", "Gehennas", "226", "20", "0"],
        );

        // Assert
        assert_eq!(
            result.class_name(),
            "EncounterEndV9",
            "{combat_log_version}"
        );
        let Event::EncounterEnd(event) = result else {
            panic!("{combat_log_version}");
        };
        let end = event.data;
        assert_eq!(
            (
                end.encounter_id,
                end.encounter_name,
                end.difficulty_id,
                end.group_size,
                end.success
            ),
            (665, "Gehennas", 226, 20, 0),
            "{combat_log_version}"
        );
    }
}
