use wow_combat_log::{CombatLogVersion, Suffix};

#[test]
fn create_from_event_name_given_combat_log_version_returns_correct_suffix() {
    let rows = [
        (CombatLogVersion::CLASSIC, "DamageLandedV20"),
        (CombatLogVersion::RETAIL_10_1_0, "DamageLandedV20"),
        (CombatLogVersion::RETAIL_11_0_2, "DamageLandedV20"),
        (CombatLogVersion::RETAIL_11_0_5, "DamageLandedV22"),
        (CombatLogVersion::CLASSIC_TBC_2_5_5, "DamageLandedV20"),
        (CombatLogVersion::CLASSIC_SOD_1_15_5, "DamageLandedV20"),
        (CombatLogVersion::CLASSIC_SOD_1_15_6, "DamageLandedV20"),
        (CombatLogVersion::CLASSIC_SOD_1_15_7, "DamageLandedV20"),
        (CombatLogVersion::RETAIL_12_0_5, "DamageLandedV22"),
    ];

    for (combat_log_version, expected_class_name) in rows {
        // Arrange

        // Act
        let suffix = Suffix::from_event_name(combat_log_version, "DAMAGE_LANDED").unwrap();

        // Assert
        assert_eq!(
            suffix.class_name(),
            expected_class_name,
            "{combat_log_version}"
        );
        assert!(
            matches!(suffix, Suffix::DamageLanded(_)),
            "{combat_log_version}"
        );
    }
}
