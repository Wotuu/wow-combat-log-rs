use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event};

#[test]
fn parse_event_given_enchant_event_returns_spell_and_item() {
    let rows = [
        (
            "5/9 23:17:05.088  ENCHANT_APPLIED,Player-3684-0DE448BF,\"Bunten-Mal'Ganis\",0x511,0x8,Player-3684-0DE448BF,\"Bunten-Mal'Ganis\",0x511,0x8,\"Howling Rune\",195505,\"Caustic Coldsteel Slicer\"",
            "EnchantApplied",
            ("Howling Rune", 195505, "Caustic Coldsteel Slicer"),
        ),
        (
            "7/12 17:38:57.816  ENCHANT_REMOVED,0000000000000000,nil,0x80000000,0x80000000,Player-3674-0B1B4578,\"Granticles-TwistingNether\",0x511,0x0,\"Hissing Rune\",190506,\"Primal Molten Spellblade\"",
            "EnchantRemoved",
            ("Hissing Rune", 190506, "Primal Molten Spellblade"),
        ),
    ];

    for (line, expected_class, expected) in rows {
        // Arrange
        let mut entry = CombatLogEntry::new(line);

        // Act
        let event = entry
            .parse_event(&[], Some(CombatLogVersion::RETAIL_10_1_0))
            .unwrap()
            .unwrap();

        // Assert
        assert_eq!(event.class_name(), expected_class);
        let (Event::EnchantApplied(event) | Event::EnchantRemoved(event)) = event else {
            panic!("{line}");
        };
        assert_eq!(
            (
                event.data.spell_name,
                event.data.item_id,
                event.data.item_name
            ),
            expected
        );
    }
}
