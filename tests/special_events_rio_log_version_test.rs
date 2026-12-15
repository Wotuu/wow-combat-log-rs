use wow_combat_log::special::RioLogVersion;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

fn parse(line: &str, combat_log_version: i64) -> RioLogVersion<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], Some(combat_log_version)).unwrap();

    let Some(Event::RioLogVersion(event)) = entry.into_parsed_event() else {
        panic!("{line}");
    };

    event.data
}

#[test]
fn parse_event_given_rio_log_version_event_returns_correct_values() {
    let rows = [
        (
            "5/31/2026 22:14:06.7292  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,2811,DUNGEON_ID,558,SEGMENT_ID,1,CORRELATION_ID,2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121,CHALLENGE_MODE_STARTED_AT,1780258447159,TYPE,trash,CLIENT_SESSION_ID,ba6e8ff8-2496-4280-9aca-42ae0d94bb56,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
            (
                (1, "mplus_trash", "4.11.2", 1, "win32", 2811, 558, None, 1),
                (
                    "2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121",
                    1780258447159,
                    None,
                    "trash",
                    Some("ba6e8ff8-2496-4280-9aca-42ae0d94bb56"),
                    22,
                    true,
                    "12.0.5",
                    1,
                ),
            ),
        ),
        (
            "5/31/2026 22:17:12.4042  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_boss,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,2811,DUNGEON_ID,558,ENCOUNTER_ID,3071,SEGMENT_ID,2,CORRELATION_ID,2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121,CHALLENGE_MODE_STARTED_AT,1780258447159,ENCOUNTER_STARTED_AT,1780258632834,TYPE,boss,CLIENT_SESSION_ID,ba6e8ff8-2496-4280-9aca-42ae0d94bb56,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
            (
                (
                    1,
                    "mplus_boss",
                    "4.11.2",
                    1,
                    "win32",
                    2811,
                    558,
                    Some(3071),
                    2,
                ),
                (
                    "2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121",
                    1780258447159,
                    Some(1780258632834),
                    "boss",
                    Some("ba6e8ff8-2496-4280-9aca-42ae0d94bb56"),
                    22,
                    true,
                    "12.0.5",
                    1,
                ),
            ),
        ),
        (
            "7/16/2026 22:29:04.212-7  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.10.1,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,1209,DUNGEON_ID,161,SEGMENT_ID,1,CORRELATION_ID,1209-20-10-9-147-72964aca45c4e993224e17e79d5651347edabe58c01da724034db06d3f394097,CHALLENGE_MODE_STARTED_AT,1784266144964,TYPE,trash,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
            (
                (1, "mplus_trash", "4.10.1", 1, "win32", 1209, 161, None, 1),
                (
                    "1209-20-10-9-147-72964aca45c4e993224e17e79d5651347edabe58c01da724034db06d3f394097",
                    1784266144964,
                    None,
                    "trash",
                    None,
                    22,
                    true,
                    "12.0.5",
                    1,
                ),
            ),
        ),
        (
            "7/16/2026 22:31:04.212-7  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_boss,APP_VERSION,4.10.1,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,1209,DUNGEON_ID,161,ENCOUNTER_ID,3071,SEGMENT_ID,2,CORRELATION_ID,1209-20-10-9-147-72964aca45c4e993224e17e79d5651347edabe58c01da724034db06d3f394097,CHALLENGE_MODE_STARTED_AT,1784266144964,ENCOUNTER_STARTED_AT,1784266330000,TYPE,boss,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
            (
                (
                    1,
                    "mplus_boss",
                    "4.10.1",
                    1,
                    "win32",
                    1209,
                    161,
                    Some(3071),
                    2,
                ),
                (
                    "1209-20-10-9-147-72964aca45c4e993224e17e79d5651347edabe58c01da724034db06d3f394097",
                    1784266144964,
                    Some(1784266330000),
                    "boss",
                    None,
                    22,
                    true,
                    "12.0.5",
                    1,
                ),
            ),
        ),
        (
            "7/19/2026 22:55:47.9768  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,658,DUNGEON_ID,556,SEGMENT_ID,1,CORRELATION_ID,658-10-162-10-9-6fb3ec76b0ae89845ff190da15305ce6859fd382bdcc195dd164080a2cc30512,CHALLENGE_MODE_STARTED_AT,1784472947055,TYPE,trash,CLIENT_SESSION_ID,db371d19-50f4-4b1b-9316-ad6302db1f65",
            (
                (1, "mplus_trash", "4.11.2", 1, "win32", 658, 556, None, 1),
                (
                    "658-10-162-10-9-6fb3ec76b0ae89845ff190da15305ce6859fd382bdcc195dd164080a2cc30512",
                    1784472947055,
                    None,
                    "trash",
                    Some("db371d19-50f4-4b1b-9316-ad6302db1f65"),
                    22,
                    true,
                    "12.2.0",
                    1,
                ),
            ),
        ),
        (
            "7/19/2026 23:00:47.4688  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_boss,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,658,DUNGEON_ID,556,ENCOUNTER_ID,1999,SEGMENT_ID,2,CORRELATION_ID,658-10-162-10-9-6fb3ec76b0ae89845ff190da15305ce6859fd382bdcc195dd164080a2cc30512,CHALLENGE_MODE_STARTED_AT,1784472947055,ENCOUNTER_STARTED_AT,1784473246547,TYPE,boss,CLIENT_SESSION_ID,db371d19-50f4-4b1b-9316-ad6302db1f65",
            (
                (
                    1,
                    "mplus_boss",
                    "4.11.2",
                    1,
                    "win32",
                    658,
                    556,
                    Some(1999),
                    2,
                ),
                (
                    "658-10-162-10-9-6fb3ec76b0ae89845ff190da15305ce6859fd382bdcc195dd164080a2cc30512",
                    1784472947055,
                    Some(1784473246547),
                    "boss",
                    Some("db371d19-50f4-4b1b-9316-ad6302db1f65"),
                    22,
                    true,
                    "12.2.0",
                    1,
                ),
            ),
        ),
        (
            "5/31/2026 22:14:06.7292  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,2811,DUNGEON_ID,558,SEGMENT_ID,1,CORRELATION_ID,2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121,CHALLENGE_MODE_STARTED_AT,1780258447159,TYPE,trash,CLIENT_SESSION_ID,ba6e8ff8-2496-4280-9aca-42ae0d94bb56,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,0,BUILD_VERSION,12.0.5,PROJECT_ID,2",
            (
                (1, "mplus_trash", "4.11.2", 1, "win32", 2811, 558, None, 1),
                (
                    "2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121",
                    1780258447159,
                    None,
                    "trash",
                    Some("ba6e8ff8-2496-4280-9aca-42ae0d94bb56"),
                    22,
                    false,
                    "12.0.5",
                    2,
                ),
            ),
        ),
    ];

    for (line, expected) in rows {
        // Act
        let rio = parse(line, CombatLogVersion::RETAIL_12_0_5);

        // Assert
        assert_eq!(
            (
                (
                    rio.rio_log_version,
                    rio.segment_type,
                    rio.app_version,
                    rio.processor_version,
                    rio.platform,
                    rio.instance_id,
                    rio.dungeon_id,
                    rio.encounter_id,
                    rio.segment_id
                ),
                (
                    rio.correlation_id,
                    rio.challenge_mode_started_at,
                    rio.encounter_started_at,
                    rio.type_,
                    rio.client_session_id,
                    rio.embedded_combat_log_version,
                    rio.advanced_log_enabled,
                    rio.build_version.as_ref(),
                    rio.project_id
                )
            ),
            expected,
            "{line}"
        );
    }
}

#[test]
fn get_version_long_given_rio_log_version_event_returns_retail12_0_5_version_long() {
    // Act
    let rio = parse(
        "5/31/2026 22:14:06.7292  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,2811,DUNGEON_ID,558,SEGMENT_ID,1,CORRELATION_ID,2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121,CHALLENGE_MODE_STARTED_AT,1780258447159,TYPE,trash,CLIENT_SESSION_ID,ba6e8ff8-2496-4280-9aca-42ae0d94bb56,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
        CombatLogVersion::RETAIL_12_0_5,
    );

    // Assert
    assert_eq!(rio.version_long(), Ok(CombatLogVersion::RETAIL_12_0_5));
}

#[test]
fn get_version_long_given_rio_log_version_event_missing_version_quad_falls_back_to_newest_known_version()
 {
    // Act
    let rio = parse(
        "7/19/2026 22:55:47.9768  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,658,DUNGEON_ID,556,SEGMENT_ID,1,CORRELATION_ID,658-10-162-10-9-6fb3ec76b0ae89845ff190da15305ce6859fd382bdcc195dd164080a2cc30512,CHALLENGE_MODE_STARTED_AT,1784472947055,TYPE,trash,CLIENT_SESSION_ID,db371d19-50f4-4b1b-9316-ad6302db1f65",
        CombatLogVersion::RETAIL_12_0_5,
    );

    // Assert
    assert_eq!(rio.version_long(), Ok(CombatLogVersion::latest_retail()));
}

#[test]
fn parse_event_given_rio_log_version2_event_returns_timing_values() {
    let rows = [
        (
            "11/4/2026 22:30:00.990-5  RIO_LOG_VERSION,2,SEGMENT_TYPE,mplus_trash,APP_VERSION,6.0.1,PROCESSOR_VERSION,1,PLATFORM,win32,UTC_OFFSET_MINUTES,-300,SERVER_TIME_OFFSET_MS,-2800,READ_AT_MS,1793849652121,INSTANCE_ID,2859,DUNGEON_ID,584,SEGMENT_ID,1,CORRELATION_ID,2859-12-9-10-147-0000000000000000000000000000000000000000000000000000000000000000,CHALLENGE_MODE_STARTED_AT,1793849398189,TYPE,trash,CLIENT_SESSION_ID,00000000-0000-0000-0000-000000000000,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.5,PROJECT_ID,1",
            None,
            1,
        ),
        (
            "11/4/2026 22:34:11.624-5  RIO_LOG_VERSION,2,SEGMENT_TYPE,mplus_boss,APP_VERSION,6.0.1,PROCESSOR_VERSION,1,PLATFORM,win32,UTC_OFFSET_MINUTES,-300,SERVER_TIME_OFFSET_MS,-2800,READ_AT_MS,1793849652121,INSTANCE_ID,2859,DUNGEON_ID,584,ENCOUNTER_ID,3199,SEGMENT_ID,2,CORRELATION_ID,2859-12-9-10-147-0000000000000000000000000000000000000000000000000000000000000000,CHALLENGE_MODE_STARTED_AT,1793849398189,ENCOUNTER_STARTED_AT,1793849648823,TYPE,boss,CLIENT_SESSION_ID,00000000-0000-0000-0000-000000000000,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.5,PROJECT_ID,1",
            Some(3199),
            2,
        ),
        (
            "11/4/2026 22:55:13.719-5  RIO_LOG_VERSION,2,SEGMENT_TYPE,mplus_trash,APP_VERSION,6.0.1,PROCESSOR_VERSION,1,PLATFORM,win32,UTC_OFFSET_MINUTES,-300,SERVER_TIME_OFFSET_MS,-2800,READ_AT_MS,1793849652121,CORRELATION_ID,2859-12-9-10-147-0000000000000000000000000000000000000000000000000000000000000000,INSTANCE_ID,2859,DUNGEON_ID,584,CHALLENGE_MODE_STARTED_AT,1793849398189,SEGMENT_ID,9,TYPE,trash,CLIENT_SESSION_ID,00000000-0000-0000-0000-000000000000,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.5,PROJECT_ID,1",
            None,
            9,
        ),
    ];

    for (line, expected_encounter_id, expected_segment_id) in rows {
        // Act
        let rio = parse(line, CombatLogVersion::RETAIL_12_1_5);

        // Assert
        assert_eq!(rio.rio_log_version, 2);
        assert_eq!(rio.app_version, "6.0.1");
        assert_eq!(rio.utc_offset_minutes, Some(-300));
        assert_eq!(rio.server_time_offset_ms, Some(-2800));
        assert_eq!(rio.read_at_ms, Some(1793849652121));
        assert_eq!(rio.instance_id, 2859);
        assert_eq!(rio.dungeon_id, 584);
        assert_eq!(rio.encounter_id, expected_encounter_id);
        assert_eq!(rio.segment_id, expected_segment_id);
        assert_eq!(
            rio.correlation_id,
            "2859-12-9-10-147-0000000000000000000000000000000000000000000000000000000000000000"
        );
        assert_eq!(
            rio.client_session_id,
            Some("00000000-0000-0000-0000-000000000000")
        );
        assert_eq!(rio.version_long(), Ok(CombatLogVersion::RETAIL_12_1_5));
    }
}

#[test]
fn parse_event_given_a_repeated_key_returns_the_value_of_its_last_pair() {
    // Act
    let rio = parse(
        "3/25/2026 10:36:28.9051  RIO_LOG_VERSION,1,SEGMENT_TYPE,a,APP_VERSION,b,PROCESSOR_VERSION,7,PLATFORM,c,INSTANCE_ID,1,DUNGEON_ID,2,CORRELATION_ID,d,TYPE,e,SEGMENT_ID,3,SEGMENT_ID,4,ADVANCED_LOG_ENABLED,0",
        CombatLogVersion::RETAIL_12_0_5,
    );

    // Assert
    assert_eq!(rio.segment_id, 4);
}

#[test]
fn parse_event_given_a_last_key_without_a_value_reads_it_as_absent() {
    // Act
    let rio = parse(
        "3/25/2026 10:36:28.9051  RIO_LOG_VERSION,1,SEGMENT_TYPE,a,APP_VERSION,b,PROCESSOR_VERSION,7,PLATFORM,c,INSTANCE_ID,1,DUNGEON_ID,2,CORRELATION_ID,d,TYPE,e,SEGMENT_ID,3,ADVANCED_LOG_ENABLED,0,PROJECT_ID",
        CombatLogVersion::RETAIL_12_0_5,
    );

    // Assert
    assert_eq!(rio.project_id, 1);
}

#[test]
fn parse_event_given_rio_log_version1_event_returns_null_timing_values() {
    // Act
    let rio = parse(
        "5/31/2026 22:14:06.7292  RIO_LOG_VERSION,1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,2811,DUNGEON_ID,558,SEGMENT_ID,1,CORRELATION_ID,2811-10-158-9-10-ae253ffcf1bff14c79f9bd407eb657e49852d3ce529730155977c8b809ba4121,CHALLENGE_MODE_STARTED_AT,1780258447159,TYPE,trash,CLIENT_SESSION_ID,ba6e8ff8-2496-4280-9aca-42ae0d94bb56,COMBAT_LOG_VERSION,22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.0.5,PROJECT_ID,1",
        CombatLogVersion::RETAIL_12_0_5,
    );

    // Assert
    assert_eq!(rio.utc_offset_minutes, None);
    assert_eq!(rio.server_time_offset_ms, None);
    assert_eq!(rio.read_at_ms, None);
}
