use wow_combat_log::{CombatLogVersion, Suffix};

#[test]
fn create_from_event_name_given_combat_log_version_returns_correct_suffix() {
    let rows = [
        (CombatLogVersion::CLASSIC, "DamageLandedSupportV20"),
        (CombatLogVersion::RETAIL_10_1_0, "DamageLandedSupportV20"),
        (CombatLogVersion::RETAIL_11_0_2, "DamageLandedSupportV20"),
        (CombatLogVersion::RETAIL_11_0_5, "DamageLandedSupportV22"),
        (
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            "DamageLandedSupportV20",
        ),
        (
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            "DamageLandedSupportV20",
        ),
        (
            CombatLogVersion::CLASSIC_SOD_1_15_6,
            "DamageLandedSupportV20",
        ),
        (
            CombatLogVersion::CLASSIC_SOD_1_15_7,
            "DamageLandedSupportV20",
        ),
        (CombatLogVersion::RETAIL_12_0_5, "DamageLandedSupportV22"),
    ];

    for (combat_log_version, expected_class_name) in rows {
        // Arrange

        // Act
        let suffix = Suffix::from_event_name(combat_log_version, "DAMAGE_LANDED_SUPPORT").unwrap();

        // Assert
        assert_eq!(
            suffix.class_name(),
            expected_class_name,
            "{combat_log_version}"
        );
        assert!(
            matches!(suffix, Suffix::DamageLandedSupport(_)),
            "{combat_log_version}"
        );
    }
}
