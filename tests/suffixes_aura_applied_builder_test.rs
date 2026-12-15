use wow_combat_log::format::{AuraAppliedFormat, Format};
use wow_combat_log::{CombatLogVersion, Suffix, SuffixData};

type AuraAppliedRow = (
    &'static str,
    i64,
    &'static [&'static str],
    &'static str,
    Option<i64>,
    Option<i64>,
);

#[test]
fn create_given_classic_version_returns_aura_applied_v22() {
    // Act
    let result = AuraAppliedFormat::resolve(CombatLogVersion::CLASSIC);

    // Assert
    assert_eq!(result, Ok(AuraAppliedFormat::V22));
}

#[test]
fn create_given_retail11_1_7_version_returns_aura_applied_v22() {
    // Act
    let result = AuraAppliedFormat::resolve(CombatLogVersion::RETAIL_11_1_7);

    // Assert
    assert_eq!(result, Ok(AuraAppliedFormat::V22));
}

#[test]
fn create_given_retail12_0_1_version_returns_aura_applied_v22_1() {
    // Act
    let result = AuraAppliedFormat::resolve(CombatLogVersion::RETAIL_12_0_1);

    // Assert
    assert_eq!(result, Ok(AuraAppliedFormat::V22_1));
}

#[test]
fn create_given_retail12_0_5_version_returns_aura_applied_v22_1() {
    // Act
    let result = AuraAppliedFormat::resolve(CombatLogVersion::RETAIL_12_0_5);

    // Assert
    assert_eq!(result, Ok(AuraAppliedFormat::V22_1));
}

#[test]
fn create_given_a_version_before12_returns_aura_applied_v22() {
    let rows = [
        ("classic tbc 2.5.5", CombatLogVersion::CLASSIC_TBC_2_5_5),
        ("classic sod 1.15.5", CombatLogVersion::CLASSIC_SOD_1_15_5),
        ("classic sod 1.15.6", CombatLogVersion::CLASSIC_SOD_1_15_6),
        ("classic sod 1.15.7", CombatLogVersion::CLASSIC_SOD_1_15_7),
        ("retail 10.1.0", CombatLogVersion::RETAIL_10_1_0),
        ("retail 11.0.2", CombatLogVersion::RETAIL_11_0_2),
        ("retail 11.0.5", CombatLogVersion::RETAIL_11_0_5),
        ("retail 11.0.7", CombatLogVersion::RETAIL_11_0_7),
        ("retail 11.1.0", CombatLogVersion::RETAIL_11_1_0),
    ];

    for (name, combat_log_version) in rows {
        // Act
        let result = AuraAppliedFormat::resolve(combat_log_version).unwrap();

        // Assert
        assert_eq!(result.class_name(), "AuraAppliedV22", "{name}");
    }
}

#[test]
fn set_parameters_given_aura_applied_parameters_returns_each_field() {
    let rows: [AuraAppliedRow; 4] = [
        (
            "v22 type only",
            CombatLogVersion::RETAIL_11_1_7,
            &["BUFF"],
            "BUFF",
            None,
            None,
        ),
        (
            "v22 type and amount",
            CombatLogVersion::RETAIL_11_1_7,
            &["DEBUFF", "5"],
            "DEBUFF",
            Some(5),
            None,
        ),
        (
            "v22.1 type only",
            CombatLogVersion::RETAIL_12_0_5,
            &["BUFF"],
            "BUFF",
            None,
            None,
        ),
        (
            "v22.1 type, amount and unknown",
            CombatLogVersion::RETAIL_12_0_5,
            &["DEBUFF", "5", "7"],
            "DEBUFF",
            Some(5),
            Some(7),
        ),
    ];

    for (
        name,
        combat_log_version,
        parameters,
        expected_aura_type,
        expected_amount,
        expected_unknown,
    ) in rows
    {
        // Arrange
        let format = AuraAppliedFormat::resolve(combat_log_version).unwrap();

        // Act
        let aura_applied = SuffixData::from_parameters(Suffix::AuraApplied(format), parameters)
            .unwrap_or_else(|error| panic!("{name}: {error}"));

        // Assert
        let aura = aura_applied.aura().unwrap();
        assert_eq!(aura.aura_type, expected_aura_type, "{name}");
        assert_eq!(aura.amount, expected_amount, "{name}");
        assert_eq!(aura.unknown, expected_unknown, "{name}");
    }
}
