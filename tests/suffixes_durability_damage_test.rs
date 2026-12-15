use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, SuffixData};

#[test]
fn parse_event_given_spell_durability_damage_event_returns_damaged_item() {
    let rows = [
        (
            "SoD, advanced logging off",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "8/6 19:41:38.542  SPELL_DURABILITY_DAMAGE,Creature-0-5208-409-13456-228438-000032600F,\"Ragnaros\",0x10a48,0x0,Player-5827-02611E00,\"Thickd-LivingFlame\",0x514,0x0,21388,\"Melt Weapon\",0x4,227833,\"Glaive of Obsidian Fury\"",
            "CombatLogEvent",
        ),
        (
            "SoD, advanced logging on",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "8/6 19:41:38.542  SPELL_DURABILITY_DAMAGE,Creature-0-5208-409-13456-228438-000032600F,\"Ragnaros\",0x10a48,0x0,Player-5827-02611E00,\"Thickd-LivingFlame\",0x514,0x0,21388,\"Melt Weapon\",0x4,Creature-0-5208-409-13456-228438-000032600F,0000000000000000,3812400,4396500,0,4691,0,0,0,0,10000,10000,0,844.93,-1034.67,232,5.1913,63,227833,\"Glaive of Obsidian Fury\"",
            "AdvancedCombatLogEvent",
        ),
    ];

    for (name, combat_log_version, raw_event, expected_event_class) in rows {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(raw_event);

        // Act
        combat_log_entry
            .parse_event(&[], Some(combat_log_version))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let parsed_event = combat_log_entry.into_parsed_event().unwrap();

        // Assert
        assert_eq!(parsed_event.class_name(), expected_event_class, "{name}");
        let (generic_data, prefix, suffix) = match &parsed_event {
            Event::CombatLogEvent(event) => (&event.generic_data, &event.prefix, &event.suffix),
            Event::AdvancedCombatLogEvent(event) => {
                (&event.generic_data, &event.prefix, &event.suffix)
            }
            _ => panic!("{name}: not a CombatLogEvent"),
        };
        assert_eq!(generic_data.source_name(), "Ragnaros", "{name}");
        assert_eq!(
            generic_data.dest_guid().unwrap().map(|guid| guid.guid()),
            Some("Player-5827-02611E00"),
            "{name}"
        );

        assert!(prefix.is_spell(), "{name}");
        let range = prefix.range().unwrap();
        assert_eq!(range.spell_id(), 21388, "{name}");
        assert_eq!(range.spell_name(), "Melt Weapon", "{name}");

        assert_eq!(suffix.class_name(), "DurabilityDamage", "{name}");
        let SuffixData::DurabilityDamage(suffix) = suffix else {
            panic!("{name}: not a DurabilityDamage");
        };
        assert_eq!(suffix.item_id, 227833, "{name}");
        assert_eq!(suffix.item_name, "Glaive of Obsidian Fury", "{name}");
    }
}
