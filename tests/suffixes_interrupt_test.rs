use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, SuffixData};

#[test]
fn parse_event_given_interrupt_event_returns_correct_values() {
    let rows = [
        (
            "rebuke-interrupts-surge",
            "3/25/2026 10:47:23.2961  SPELL_INTERRUPT,Player-580-0AE12FF4,\"Palatsch-Blackmoore-EU\",0x512,0x80000020,Creature-0-4241-2526-8814-196045-000343ACE6,\"Corrupted Manafiend\",0xa48,0x80000000,96231,\"Rebuke\",0x1,388862,\"Surge\",64",
            388862,
            "Surge",
            64,
        ),
        (
            "rebuke-second-interrupt",
            "3/25/2026 10:47:24.9421  SPELL_INTERRUPT,Player-3674-0AFCC88F,\"Legain-TwistingNether-EU\",0x512,0x80000000,Creature-0-4241-2526-8814-196045-0003C3ACE6,\"Corrupted Manafiend\",0x10a48,0x80000000,96231,\"Rebuke\",0x1,388862,\"Surge\",64",
            388862,
            "Surge",
            64,
        ),
    ];

    for (
        name,
        interrupt_event,
        expected_extra_spell_id,
        expected_extra_spell_name,
        expected_extra_school,
    ) in rows
    {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(interrupt_event);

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
        let SuffixData::Interrupt(suffix) = &result.suffix else {
            panic!("{name}: not an Interrupt");
        };
        assert_eq!(suffix.extra_spell_id, expected_extra_spell_id, "{name}");
        assert_eq!(suffix.extra_spell_name, expected_extra_spell_name, "{name}");
        assert_eq!(suffix.extra_school, expected_extra_school, "{name}");
    }
}
