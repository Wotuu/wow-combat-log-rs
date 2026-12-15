use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, SuffixData};

#[test]
fn parse_event_given_aura_broken_spell_event_returns_correct_values() {
    let rows = [
        (
            "blinding-light-breaks-debuff",
            "3/25/2026 10:38:49.5041  SPELL_AURA_BROKEN_SPELL,Player-3674-0B71E4D2,\"Whisker-TwistingNether-EU\",0x512,0x80000000,Creature-0-4241-2526-8814-197406-0000C3ACE6,\"Aggravated Skitterfly\",0xa48,0x80000000,105421,\"Blinding Light\",0x2,153640,\"Arcane Orb\",64,DEBUFF",
            153640,
            "Arcane Orb",
            64,
            "DEBUFF",
        ),
        (
            "blinding-light-breaks-second-debuff",
            "3/25/2026 10:38:49.5251  SPELL_AURA_BROKEN_SPELL,Player-1084-0B4087DE,\"Panglong-TarrenMill-EU\",0x511,0x80000000,Creature-0-4241-2526-8814-197398-000343ACE6,\"Hungry Lasher\",0xa48,0x80000000,105421,\"Blinding Light\",0x2,450617,\"Flurry Strike\",1,DEBUFF",
            450617,
            "Flurry Strike",
            1,
            "DEBUFF",
        ),
    ];

    for (
        name,
        aura_broken_spell_event,
        expected_extra_spell_id,
        expected_extra_spell_name,
        expected_extra_school,
        expected_aura_type,
    ) in rows
    {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(aura_broken_spell_event);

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
        let SuffixData::AuraBrokenSpell(suffix) = &result.suffix else {
            panic!("{name}: not an AuraBrokenSpell");
        };
        assert_eq!(
            suffix.extra_spell.extra_spell_id, expected_extra_spell_id,
            "{name}"
        );
        assert_eq!(
            suffix.extra_spell.extra_spell_name, expected_extra_spell_name,
            "{name}"
        );
        assert_eq!(
            suffix.extra_spell.extra_school, expected_extra_school,
            "{name}"
        );
        assert_eq!(suffix.aura_type, expected_aura_type, "{name}");
    }
}
