use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, Prefix, SuffixData};

#[test]
fn parse_event_given_spell_periodic_leech_event_returns_amount_power_type_and_extra_amount() {
    let rows = [
        (
            "SoD 1.15.5",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "12/9/2024 19:10:41.2210  SPELL_PERIODIC_LEECH,Player-5827-02477156,\"Shineqt-LivingFlame-EU\",0x514,0x0,Creature-0-5208-531-679-15262-0001573C0B,\"Obsidian Eradicator\",0x10a48,0x0,3034,\"Viper Sting\",0x8,Creature-0-5208-531-679-15262-0001573C0B,0000000000000000,412300,459200,0,1250,0,0,0,0,24120,31500,0,-8540.21,2049.67,531,1.3086,63,254,0,127",
            3034,
            254,
            0,
            127,
        ),
        (
            "Retail 11.0.5",
            CombatLogVersion::RETAIL_11_0_5,
            "11/9/2024 23:14:02.1231  SPELL_PERIODIC_LEECH,Creature-0-4251-2662-13168-214761-00002FDE4F,\"Nightfall Ritualist\",0xa48,0x1,Player-1084-0B0A5965,\"Wolflocks-TarrenMill-EU\",0x512,0x0,431309,\"Ensnaring Shadows\",0x20,Player-1084-0B0A5965,0000000000000000,6841220,7826760,24210,83049,18722,1180,0,0,0,184200,250000,0,1433.26,-245.27,2359,5.4636,615,12500,0,1875",
            431309,
            12500,
            0,
            1875,
        ),
    ];

    for (
        name,
        combat_log_version,
        raw_event,
        expected_spell_id,
        expected_amount,
        expected_power_type,
        expected_extra_amount,
    ) in rows
    {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(raw_event);

        // Act
        combat_log_entry
            .parse_event(&[], Some(combat_log_version))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let parsed_event = combat_log_entry.into_parsed_event().unwrap();

        // Assert
        let Event::AdvancedCombatLogEvent(parsed_event) = parsed_event else {
            panic!("{name}: not an AdvancedCombatLogEvent");
        };

        let prefix = &parsed_event.prefix;
        assert_eq!(prefix.kind(), Prefix::SpellPeriodic, "{name}");
        assert_eq!(
            prefix.range().unwrap().spell_id(),
            expected_spell_id,
            "{name}"
        );

        let suffix = &parsed_event.suffix;
        assert_eq!(suffix.class_name(), "Leech", "{name}");
        let SuffixData::Leech(suffix) = suffix else {
            panic!("{name}: not a Leech");
        };
        assert_eq!(suffix.amount, expected_amount, "{name}");
        assert_eq!(suffix.power_type, expected_power_type, "{name}");
        assert_eq!(suffix.extra_amount, expected_extra_amount, "{name}");
    }
}
