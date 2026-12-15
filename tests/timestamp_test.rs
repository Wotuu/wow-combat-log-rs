use wow_combat_log::timestamp::split_line;
use wow_combat_log::{CombatLogEntry, Timestamp};

fn fields(timestamp: &Timestamp) -> (i64, u32, u32, u32, u32, u32, u32) {
    (
        timestamp.year(),
        timestamp.month(),
        timestamp.day(),
        timestamp.hour(),
        timestamp.minute(),
        timestamp.second(),
        timestamp.millisecond(),
    )
}

#[test]
fn parse_given_out_of_range_fields_carries_them_over_like_php() {
    let cases = [
        (
            "day past the month",
            "2/30/2024 21:20:10.9411",
            (2024, 3, 1, 21, 20, 10, 941),
        ),
        (
            "month 13",
            "13/1/2024 21:20:10.9411",
            (2025, 1, 1, 21, 20, 10, 941),
        ),
        (
            "hour 24",
            "1/1/2024 24:20:10.9411",
            (2024, 1, 2, 0, 20, 10, 941),
        ),
        (
            "minute 60",
            "1/1/2024 23:60:10.9411",
            (2024, 1, 2, 0, 0, 10, 941),
        ),
        (
            "second 61",
            "1/1/2024 23:59:61.9411",
            (2024, 1, 2, 0, 0, 1, 941),
        ),
        (
            "day 0",
            "3/0/2024 1:02:03.1231",
            (2024, 2, 29, 1, 2, 3, 123),
        ),
        (
            "month 0",
            "0/1/2024 1:02:03.1231",
            (2023, 12, 1, 1, 2, 3, 123),
        ),
        (
            "two digit year",
            "1/1/24 23:59:59.9411",
            (24, 1, 1, 23, 59, 59, 941),
        ),
    ];

    for (name, raw, expected) in cases {
        let timestamp = Timestamp::parse(raw).unwrap_or_else(|| panic!("{name}"));

        assert_eq!(fields(&timestamp), expected, "{name}");
    }
}

#[test]
fn parse_given_fewer_than_three_millisecond_digits_scales_them() {
    let cases = [
        ("one digit", "1/1/2024 1:02:03.1-1", 100),
        ("two digits", "1/1/2024 1:02:03.12-1", 120),
    ];

    for (name, raw, expected_millisecond) in cases {
        let timestamp = Timestamp::parse(raw).unwrap_or_else(|| panic!("{name}"));

        assert_eq!(timestamp.millisecond(), expected_millisecond, "{name}");
    }
}

#[test]
fn parse_given_a_timestamp_no_date_format_accepts_returns_none() {
    let cases = [
        (
            "year without a fourth millisecond digit",
            "5/15/2024 21:20:10.941",
        ),
        ("one digit minute", "1/1/2024 23:5:10.9411"),
        ("five digit year", "1/1/12345 23:59:59.9411"),
        ("unregistered zone", "1/1/2024 1:02:03.1231-15"),
        ("comma before the milliseconds", "1/1/2024 1:02:03,1231"),
        ("no year with a zone", "5/15 21:20:10.9411"),
    ];

    for (name, raw) in cases {
        assert_eq!(Timestamp::parse(raw), None, "{name}");
    }
}

#[test]
fn parse_given_a_timestamp_without_a_year_uses_the_current_year() {
    // Act
    let timestamp = Timestamp::parse("5/15 21:20:10.941").unwrap();

    // Assert
    let control = Timestamp::parse("5/15/2024 21:20:10.9411").unwrap();
    assert!(!timestamp.has_year());
    assert!(control.has_year());
    assert!(timestamp.year() >= 2026, "{}", timestamp.year());
}

#[test]
fn split_line_given_a_line_returns_the_timestamp_and_the_event_data_up_to_a_newline() {
    let cases = [
        (
            "plain",
            "3/25/2026 10:36:28.9051  ZONE_CHANGE,1\r\n",
            Some(("3/25/2026 10:36:28.9051", "ZONE_CHANGE,1\r")),
        ),
        (
            "text before the timestamp",
            "ab 3/25/2026 10:36:28.9051  X",
            Some(("3/25/2026 10:36:28.9051", "X")),
        ),
        (
            "seconds give a digit back to the any-byte separator",
            "3/25/2026 10:36:28  X",
            Some(("3/25/2026 10:36:28", "X")),
        ),
        (
            "zone offset",
            "7/19/2026 19:31:59.774-6  X",
            Some(("7/19/2026 19:31:59.774-6", "X")),
        ),
        ("one space", "3/25/2026 10:36:28.9051 XY", None),
        ("no event data", "3/25/2026 10:36:28.9051  \n", None),
    ];

    for (name, line, expected) in cases {
        assert_eq!(split_line(line), expected, "{name}");
    }
}

#[test]
fn parse_event_given_an_unparsable_timestamp_throws_invalid_argument_exception() {
    // Arrange
    let mut combat_log_entry = CombatLogEntry::new("5/15/2024 21:20:10.941  ZONE_CHANGE,1");

    // Act
    let error = combat_log_entry.parse_event(&[], None).unwrap_err();

    // Assert
    assert_eq!(error.php_class(), "InvalidArgumentException");
    assert_eq!(
        error.to_string(),
        "Unable to parse datetime: 5/15/2024 21:20:10.941"
    );
}
