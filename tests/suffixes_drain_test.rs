use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, SuffixData};

#[test]
fn parse_event_given_spell_drain_event_returns_amount_power_type_extra_amount_and_max_power() {
    let rows = [
        (
            "SoD 1.15.5, periodic with maxPower",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "12/9/2024 19:11:03.4410  SPELL_PERIODIC_DRAIN,Player-5827-02477156,\"Shineqt-LivingFlame-EU\",0x514,0x0,Creature-0-5208-531-679-15262-0001573C0B,\"Obsidian Eradicator\",0x10a48,0x0,5138,\"Drain Mana\",0x20,Creature-0-5208-531-679-15262-0001573C0B,0000000000000000,412300,459200,0,1250,0,0,0,0,24120,31500,0,-8540.21,2049.67,531,1.3086,63,412,0,206,31500",
            5138,
            412,
            0,
            206,
            Some(31500),
        ),
        (
            "SoD 1.15.5, periodic without maxPower",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "12/9/2024 19:11:03.4410  SPELL_PERIODIC_DRAIN,Player-5827-02477156,\"Shineqt-LivingFlame-EU\",0x514,0x0,Creature-0-5208-531-679-15262-0001573C0B,\"Obsidian Eradicator\",0x10a48,0x0,5138,\"Drain Mana\",0x20,Creature-0-5208-531-679-15262-0001573C0B,0000000000000000,412300,459200,0,1250,0,0,0,0,24120,31500,0,-8540.21,2049.67,531,1.3086,63,412,0,206",
            5138,
            412,
            0,
            206,
            None,
        ),
        (
            "Retail 11.0.5",
            CombatLogVersion::RETAIL_11_0_5,
            "11/9/2024 23:14:05.2210  SPELL_DRAIN,Creature-0-4251-2662-13168-214761-00002FDE4F,\"Nightfall Ritualist\",0xa48,0x1,Player-1084-0B0A5965,\"Wolflocks-TarrenMill-EU\",0x512,0x0,431309,\"Ensnaring Shadows\",0x20,Player-1084-0B0A5965,0000000000000000,6841220,7826760,24210,83049,18722,1180,0,0,0,184200,250000,0,1433.26,-245.27,2359,5.4636,615,15800,0,7900,250000",
            431309,
            15800,
            0,
            7900,
            Some(250000),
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
        expected_max_power,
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
        assert!(prefix.is_spell(), "{name}");
        assert_eq!(
            prefix.range().unwrap().spell_id(),
            expected_spell_id,
            "{name}"
        );

        let suffix = &parsed_event.suffix;
        assert_eq!(suffix.class_name(), "Drain", "{name}");
        let SuffixData::Drain(suffix) = suffix else {
            panic!("{name}: not a Drain");
        };
        assert_eq!(suffix.leech.amount, expected_amount, "{name}");
        assert_eq!(suffix.leech.power_type, expected_power_type, "{name}");
        assert_eq!(suffix.leech.extra_amount, expected_extra_amount, "{name}");
        assert_eq!(suffix.max_power, expected_max_power, "{name}");
    }
}
