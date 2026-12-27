use wow_combat_log::special::CombatLogVersion as CombatLogVersionEvent;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Error, Event};

fn parse(line: &str, combat_log_version: i64) -> Event<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], Some(combat_log_version)).unwrap();

    entry.into_parsed_event().unwrap()
}

#[test]
fn get_version_long_given_combat_log_version_event_returns_correct_version_long() {
    let rows = [
        (
            "5/15 21:20:10.941  COMBAT_LOG_VERSION,20,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,10.1.0,PROJECT_ID,1",
            CombatLogVersion::RETAIL_10_1_0,
        ),
        (
            "5/31/2026 22:00:00.0000  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
            CombatLogVersion::RETAIL_12_0_5,
        ),
        (
            "7/19/2026 19:31:59.774-6  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.7,PROJECT_ID,1",
            CombatLogVersion::RETAIL_12_0_7,
        ),
        (
            "7/19/2026 19:31:59.774-6  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.0,PROJECT_ID,1",
            CombatLogVersion::RETAIL_12_1_0,
        ),
        (
            "10/13/2026 20:07:54.148-3  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.5,PROJECT_ID,1",
            CombatLogVersion::RETAIL_12_1_5,
        ),
        (
            "12/2/2026 13:36:42.59012  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.7,PROJECT_ID,1",
            CombatLogVersion::RETAIL_12_1_7,
        ),
        (
            "12/6/2026 19:04:46.7780  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.2.0,PROJECT_ID,1",
            CombatLogVersion::RETAIL_12_2_0,
        ),
        (
            "1/2/2026 12:00:00.000-5  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,1.60.1,PROJECT_ID,18",
            CombatLogVersion::FOREVER_1_60_1,
        ),
    ];

    for (line, expected_version_long) in rows {
        // Act
        let event = parse(line, expected_version_long);

        // Assert
        let Event::CombatLogVersion(event) = event else {
            panic!("{line}");
        };
        assert_eq!(event.data.version_long, expected_version_long);
    }
}

#[test]
fn set_parameters_given_a_supported_build_version_that_is_not_registered_parses() {
    // Arrange
    let parameters = [
        "22",
        "ADVANCED_LOG_ENABLED",
        "1",
        "BUILD_VERSION",
        "12.9.9",
        "PROJECT_ID",
        "1",
    ];

    // Act
    let result = CombatLogVersionEvent::from_parameters(&parameters).unwrap();

    // Assert
    assert!(!CombatLogVersion::is_registered(result.version_long));
    assert_eq!(result.version_long, 22_012_009_009);
}

#[test]
fn set_parameters_given_a_version_older_than_its_lineage_supports_throws_exception() {
    // Arrange
    let parameters = [
        "19",
        "ADVANCED_LOG_ENABLED",
        "1",
        "BUILD_VERSION",
        "9.2.7",
        "PROJECT_ID",
        "1",
    ];

    // Act
    let result = CombatLogVersionEvent::from_parameters(&parameters);

    // Assert
    assert_eq!(
        result,
        Err(Error::UnsupportedCombatLogVersion(19_009_002_007))
    );
    let error = result.unwrap_err();
    assert_eq!(
        error.to_string(),
        "Unable to find combat log version 19009002007!"
    );
    assert_eq!(error.php_class(), "Exception");
}

#[test]
fn parse_event_given_an_advanced_log_enabled_flag_returns_whether_advanced_logging_is_enabled() {
    let rows = [
        (
            "5/31/2026 22:00:00.0000  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
            true,
        ),
        (
            "5/31/2026 22:00:00.0000  COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,0,BUILD_VERSION,12.0.5,PROJECT_ID,1",
            false,
        ),
    ];

    for (line, expected_advanced_log_enabled) in rows {
        // Act
        let event = parse(line, CombatLogVersion::RETAIL_12_0_5);

        // Assert
        let Event::CombatLogVersion(event) = event else {
            panic!("{line}");
        };
        assert_eq!(
            event.data.advanced_log_enabled,
            expected_advanced_log_enabled
        );
        assert_eq!(event.data.version, 22);
        assert_eq!(event.data.build_version, "12.0.5");
        assert_eq!(event.data.project_id, 1);
    }
}
