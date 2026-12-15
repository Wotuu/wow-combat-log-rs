use wow_combat_log::format::DamageSupportFormat;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, Suffix, SuffixData};

#[test]
fn create_from_event_name_given_combat_log_version_returns_correct_suffix() {
    let rows = [
        (CombatLogVersion::CLASSIC, "DamageSupportV20"),
        (CombatLogVersion::RETAIL_10_1_0, "DamageSupportV20"),
        (CombatLogVersion::RETAIL_11_0_2, "DamageSupportV20"),
        (CombatLogVersion::RETAIL_11_0_5, "DamageSupportV22"),
        (CombatLogVersion::CLASSIC_TBC_2_5_5, "DamageSupportV20"),
        (CombatLogVersion::CLASSIC_SOD_1_15_5, "DamageSupportV20"),
        (CombatLogVersion::CLASSIC_SOD_1_15_6, "DamageSupportV20"),
        (CombatLogVersion::CLASSIC_SOD_1_15_7, "DamageSupportV20"),
        (CombatLogVersion::RETAIL_12_0_5, "DamageSupportV22"),
    ];

    for (combat_log_version, expected_class_name) in rows {
        // Arrange

        // Act
        let suffix = Suffix::from_event_name(combat_log_version, "DAMAGE_SUPPORT").unwrap();

        // Assert
        assert_eq!(
            suffix.class_name(),
            expected_class_name,
            "{combat_log_version}"
        );
        assert!(
            matches!(suffix, Suffix::DamageSupport(_)),
            "{combat_log_version}"
        );
    }
}

#[test]
fn set_parameters_given_valid_event_should_return_correct_values() {
    let rows = [(
        CombatLogVersion::RETAIL_11_0_5,
        "11/24/2024 13:01:06.0290  SPELL_DAMAGE_SUPPORT,Player-1084-0A2CAD7D,\"Krabix-TarrenMill-EU\",0x511,0x0,Creature-0-4247-2290-7331-165111-000143237F,\"Drust Spiteclaw\",0xa48,0x0,360828,\"Blistering Scales\",0xc,Creature-0-4247-2290-7331-165111-000143237F,0000000000000000,49136123,49467365,0,0,42857,0,0,0,1,0,0,0,-6979.75,1878.09,1669,0.9612,80,43331,21240,-1,12,0,0,0,1,nil,nil,Player-1401-0A4CFE3A",
        "Player-1401-0A4CFE3A",
    )];

    for (combat_log_version, raw_event, expected_support_guid) in rows {
        // Arrange

        // Act
        let mut entry = CombatLogEntry::new(raw_event);
        entry
            .parse_event(&[], Some(combat_log_version))
            .unwrap_or_else(|error| panic!("{combat_log_version}: {error}"));
        let advanced_combat_log_event = entry.into_parsed_event().unwrap();
        let Event::AdvancedCombatLogEvent(advanced_combat_log_event) = advanced_combat_log_event
        else {
            panic!("{combat_log_version}: not an AdvancedCombatLogEvent");
        };
        let suffix = &advanced_combat_log_event.suffix;

        // Assert
        let SuffixData::DamageSupport(DamageSupportFormat::V22, suffix) = suffix else {
            panic!("{combat_log_version}: not a DamageSupportV22");
        };
        assert_eq!(
            suffix
                .support_guid
                .as_ref()
                .map(ToString::to_string)
                .as_deref(),
            Some(expected_support_guid),
            "{combat_log_version}"
        );
    }
}
