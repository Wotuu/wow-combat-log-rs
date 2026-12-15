use wow_combat_log::{BaseEvent, CombatLogEntry, CombatLogVersion, Event, Timestamp};

/// `EncounterStartBuilder::create()`.
fn create(combat_log_version: i64, parameters: Vec<&str>) -> Event<'_> {
    let base = BaseEvent::new(
        combat_log_version,
        Timestamp::parse("3/25/2026 10:40:08.0111").unwrap(),
        "ENCOUNTER_START",
        "",
    );

    Event::create(base, parameters).unwrap()
}

#[test]
fn parse_event_given_encounter_start_event_returns_correct_values() {
    let rows = [
        (
            "3/25/2026 10:40:08.0111  ENCOUNTER_START,2563,\"Overgrown Ancient\",8,5,2526",
            (2563, "Overgrown Ancient", 8, 5, 2526),
        ),
        (
            "3/25/2026 10:44:35.3051  ENCOUNTER_START,2564,\"Crawth\",8,5,2526",
            (2564, "Crawth", 8, 5, 2526),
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
        assert_eq!(event.class_name(), "EncounterStartV20");
        let Event::EncounterStart(event) = event else {
            panic!("{line}");
        };
        let start = event.data;
        assert_eq!(
            (
                start.encounter_id,
                start.encounter_name,
                start.difficulty_id,
                start.group_size,
                start.instance_id
            ),
            expected
        );
    }
}

#[test]
fn create_given_classic_version_returns_encounter_start_v9() {
    // Act
    let result = create(
        CombatLogVersion::CLASSIC,
        vec!["665", "Gehennas", "226", "20", "409", "2"],
    );

    // Assert
    assert_eq!(result.class_name(), "EncounterStartV9");
}

#[test]
fn create_given_a_classic_version_returns_encounter_start_v9_with_each_field() {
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
            vec!["665", "Gehennas", "226", "20", "409", "2"],
        );

        // Assert
        assert_eq!(
            result.class_name(),
            "EncounterStartV9",
            "{combat_log_version}"
        );
        let Event::EncounterStart(event) = result else {
            panic!("{combat_log_version}");
        };
        let start = event.data;
        assert_eq!(
            (
                start.encounter_id,
                start.encounter_name,
                start.difficulty_id,
                start.group_size,
                start.instance_id
            ),
            (665, "Gehennas", 226, 20, 409),
            "{combat_log_version}"
        );
    }
}
