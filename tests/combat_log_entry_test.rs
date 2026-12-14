use wow_combat_log::timestamp::{DATE_FORMATS, matches_date_format};
use wow_combat_log::{CombatLogEntry, CombatLogVersion};

#[test]
fn parse_timestamp_should_match_at_most_one_date_format_given_timestamp_tail() {
    let suffixes = [
        "", "-1", "-2", "-9", "-10", "-14", "0", "1", "9", "10", "14",
    ];
    let ms_variants = ["9", "94", "941"];

    for ms_variant in ms_variants {
        for suffix in suffixes {
            let timestamp = format!("5/15/2024 21:20:10.{ms_variant}{suffix}");

            let matched_formats: Vec<usize> = DATE_FORMATS
                .iter()
                .enumerate()
                .filter(|(_, format)| matches_date_format(format, &timestamp))
                .map(|(index, _)| index)
                .collect();

            assert!(
                matched_formats.len() <= 1,
                "Timestamp {timestamp} matched multiple DATE_FORMATS entries ({matched_formats:?})"
            );
        }
    }
}

#[test]
fn parse_event_should_parse_timestamp_given_raw_log_line() {
    let cases = [
        (
            r#"5/15 21:20:10.941  CHALLENGE_MODE_START,"The Underrot",1841,251,2,[9]"#,
            15,
            5,
            21,
            20,
            10,
            941,
        ),
        (
            r#"5/15 21:53:59.958  CHALLENGE_MODE_START,"Neltharus",2519,404,4,[9]"#,
            15,
            5,
            21,
            53,
            59,
            958,
        ),
    ];

    for (raw_event, day, month, hour, minute, second, millisecond) in cases {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(raw_event);

        // Act
        combat_log_entry.parse_event(&[], None).expect(raw_event);

        // Assert
        let timestamp = combat_log_entry.parsed_timestamp().expect(raw_event);
        assert_eq!(
            (
                timestamp.day(),
                timestamp.month(),
                timestamp.hour(),
                timestamp.minute(),
                timestamp.second(),
                timestamp.millisecond()
            ),
            (day, month, hour, minute, second, millisecond),
            "{raw_event}"
        );
    }
}

#[test]
fn parse_event_given_a_line_without_a_timestamp_throws_invalid_argument_exception() {
    // Arrange
    let mut combat_log_entry = CombatLogEntry::new(r#"ZONE_CHANGE,2526,"Algeth'ar Academy",23"#);

    // Act
    let error = combat_log_entry.parse_event(&[], None).unwrap_err();

    // Assert
    assert_eq!(error.php_class(), "InvalidArgumentException");
    assert!(
        error
            .to_string()
            .starts_with("Unable to parse event ZONE_CHANGE"),
        "{error}"
    );
}

#[test]
fn parse_event_given_a_known_stray_line_without_a_timestamp_returns_null() {
    // Arrange
    let mut combat_log_entry = CombatLogEntry::new("Search the gold piles for magic items!\n");

    // Act
    let result = combat_log_entry
        .parse_event(&[], None)
        .map(|event| event.cloned());

    // Assert
    assert_eq!(result, Ok(None));
    assert!(combat_log_entry.parsed_event().is_none());
    assert!(combat_log_entry.parsed_timestamp().is_none());
}

#[test]
fn parse_event_given_an_event_white_list_only_parses_white_listed_events() {
    let cases: [(&str, &[&str], Option<&str>); 3] = [
        ("no white list parses every event", &[], Some("ZoneChange")),
        (
            "white-listed event",
            &["CHALLENGE_MODE_START", "ZONE_CHANGE"],
            Some("ZoneChange"),
        ),
        (
            "event outside the white list",
            &["CHALLENGE_MODE_START", "ENCOUNTER_START"],
            None,
        ),
    ];

    for (name, event_white_list, expected_event_class) in cases {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(
            r#"3/25/2026 10:36:28.9051  ZONE_CHANGE,2526,"Algeth'ar Academy",23"#,
        );

        // Act
        let result = combat_log_entry
            .parse_event(event_white_list, None)
            .expect(name)
            .map(|event| event.class_name());

        // Assert
        assert_eq!(result, expected_event_class, "{name}");
        assert_eq!(
            combat_log_entry
                .parsed_event()
                .map(|event| event.class_name()),
            result,
            "{name}"
        );
        assert_eq!(
            combat_log_entry
                .parsed_timestamp()
                .map(|timestamp| timestamp.day()),
            Some(25),
            "{name}"
        );
    }
}

#[test]
fn parse_event_given_no_combat_log_version_parses_with_the_latest_retail_version() {
    // Arrange
    let mut combat_log_entry =
        CombatLogEntry::new(r#"3/25/2026 10:36:28.9051  ZONE_CHANGE,2526,"Algeth'ar Academy",23"#);

    // Act
    let result = combat_log_entry
        .parse_event(&[], None)
        .unwrap()
        .map(|event| event.base().combat_log_version());

    // Assert
    assert_eq!(result, Some(CombatLogVersion::latest_retail()));
}

#[test]
fn parse_event_given_a_white_list_excluding_an_already_parsed_event_returns_the_earlier_event() {
    // Arrange
    let mut combat_log_entry =
        CombatLogEntry::new(r#"3/25/2026 10:36:28.9051  ZONE_CHANGE,2526,"Algeth'ar Academy",23"#);
    combat_log_entry.parse_event(&[], None).unwrap();

    // Act
    let result = combat_log_entry
        .parse_event(&["ENCOUNTER_START"], None)
        .unwrap()
        .map(|event| event.class_name());

    // Assert
    assert_eq!(result, Some("ZoneChange"));
    assert_eq!(
        combat_log_entry
            .parsed_event()
            .map(|event| event.class_name()),
        Some("ZoneChange")
    );
}
