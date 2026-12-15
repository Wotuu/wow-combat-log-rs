use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, SuffixData};

#[test]
fn parse_event_given_cast_failed_event_returns_correct_values() {
    let rows = [
        (
            "item-not-ready",
            "3/25/2026 10:38:35.5361  SPELL_CAST_FAILED,Player-1084-0B4087DE,\"Panglong-TarrenMill-EU\",0x511,0x80000000,0000000000000000,nil,0x80000000,0x80000000,383781,\"Algeth'ar Puzzle\",0x1,\"Item is not ready yet\"",
            "Item is not ready yet",
        ),
        (
            "not-yet-recovered",
            "3/25/2026 10:38:42.2041  SPELL_CAST_FAILED,Player-1084-0B4087DE,\"Panglong-TarrenMill-EU\",0x511,0x80000000,0000000000000000,nil,0x80000000,0x80000000,107428,\"Rising Sun Kick\",0x1,\"Not yet recovered\"",
            "Not yet recovered",
        ),
    ];

    for (name, cast_failed_event, expected_failed_type) in rows {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(cast_failed_event);

        // Act
        combat_log_entry
            .parse_event(&[], Some(CombatLogVersion::RETAIL_12_0_1))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let result = combat_log_entry.into_parsed_event().unwrap();

        // Assert
        let Event::CombatLogEvent(result) = result else {
            panic!("{name}: not a CombatLogEvent");
        };
        assert!(result.prefix.is_spell(), "{name}");
        let SuffixData::CastFailed(suffix) = &result.suffix else {
            panic!("{name}: not a CastFailed");
        };
        assert_eq!(suffix.failed_type, expected_failed_type, "{name}");
    }
}
