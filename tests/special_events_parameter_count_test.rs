use wow_combat_log::{CombatLogEntry, CombatLogVersion, Error};

const GENERIC_DATA: &str =
    "0000000000000000,nil,0x80000000,0x80000000,Player-1084-0A6C4CFA,\"Name\",0x512,0x0";

fn zeros(count: usize) -> String {
    vec!["0"; count].join(",")
}

#[test]
fn parse_event_given_a_wrong_parameter_count_throws_with_the_php_class_of_the_event() {
    let rows = [
        (
            format!("DAMAGE_SHIELD,{}", zeros(40)),
            "Invalid parameter count for Wotuu\\WowCombatLog\\SpecialEvents\\DamageShield\\Versions\\V22\\DamageShieldV22 - wanted 41-41, got 40",
        ),
        (
            format!("SPELL_ABSORBED,{}", zeros(17)),
            "Invalid parameter count for Wotuu\\WowCombatLog\\SpecialEvents\\SpellAbsorbed\\Versions\\V20\\SpellAbsorbedV20 - wanted 18-21, got 17",
        ),
        (
            format!("ENVIRONMENTAL_DAMAGE,{}", zeros(39)),
            "Invalid parameter count for Wotuu\\WowCombatLog\\SpecialEvents\\EnvironmentalDamage\\Versions\\V22\\EnvironmentalDamageV22 - wanted 38, got 39",
        ),
        (
            format!("PARTY_KILL,{GENERIC_DATA}"),
            "Invalid parameter count for Wotuu\\WowCombatLog\\SpecialEvents\\PartyKill - wanted 9-9, got 8",
        ),
        (
            "UNIT_DISSIPATES,1".to_string(),
            "Invalid parameter count for Wotuu\\WowCombatLog\\SpecialEvents\\UnitDissipates - wanted 0, got 1",
        ),
    ];

    for (event_data, expected_message) in rows {
        // Arrange
        let line = format!("3/25/2026 10:36:28.9051  {event_data}");
        let mut entry = CombatLogEntry::new(&line);

        // Act
        let result = entry
            .parse_event(&[], Some(CombatLogVersion::RETAIL_12_1_0))
            .map(|event| event.map(|event| event.class_name()));

        // Assert
        assert!(
            matches!(result, Err(Error::InvalidParameterCount { .. })),
            "{event_data}: {result:?}"
        );
        assert_eq!(result.unwrap_err().to_string(), expected_message);
    }
}
