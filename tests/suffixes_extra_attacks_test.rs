use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, SuffixData};

#[test]
fn parse_event_given_extra_attacks_event_returns_correct_values() {
    let rows = [
        (
            "skyfury-one-attack",
            "3/25/2026 10:38:38.5361  SPELL_EXTRA_ATTACKS,Player-580-0AE12FF4,\"Palatsch-Blackmoore-EU\",0x512,0x80000020,Player-580-0AE12FF4,\"Palatsch-Blackmoore-EU\",0x512,0x80000020,465660,\"Skyfury\",0x1,1",
            1,
        ),
        (
            "skyfury-second-player",
            "3/25/2026 10:38:39.1361  SPELL_EXTRA_ATTACKS,Player-3674-0AFCC88F,\"Legain-TwistingNether-EU\",0x512,0x80000000,Player-3674-0AFCC88F,\"Legain-TwistingNether-EU\",0x512,0x80000000,465660,\"Skyfury\",0x1,1",
            1,
        ),
        (
            "windfury-two-attacks",
            "3/25/2026 10:38:40.1361  SPELL_EXTRA_ATTACKS,Player-1303-09231FEC,\"Riptidewave-Aggra(Português)-EU\",0x512,0x80000000,Player-1303-09231FEC,\"Riptidewave-Aggra(Português)-EU\",0x512,0x80000000,25504,\"Windfury Attack\",0x1,2",
            2,
        ),
    ];

    for (name, extra_attacks_event, expected_amount) in rows {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(extra_attacks_event);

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
        let SuffixData::ExtraAttacks(suffix) = &result.suffix else {
            panic!("{name}: not an ExtraAttacks");
        };
        assert_eq!(suffix.amount, expected_amount, "{name}");
    }
}
