use wow_combat_log::format::{EnergizeFormat, Format};
use wow_combat_log::{CombatLogVersion, Suffix, SuffixData};

#[test]
fn create_given_classic_tbc_version_should_return_v9() {
    // Act
    let result = EnergizeFormat::resolve(CombatLogVersion::CLASSIC_TBC_2_5_5);

    // Assert
    assert_eq!(result, Ok(EnergizeFormat::V9));
}

#[test]
fn create_given_classic_sod1157_version_should_return_v9() {
    // Act
    let result = EnergizeFormat::resolve(CombatLogVersion::CLASSIC_SOD_1_15_7);

    // Assert
    assert_eq!(result, Ok(EnergizeFormat::V9));
}

#[test]
fn create_given_classic_sod1156_version_should_return_v9() {
    // Act
    let result = EnergizeFormat::resolve(CombatLogVersion::CLASSIC_SOD_1_15_6);

    // Assert
    assert_eq!(result, Ok(EnergizeFormat::V9));
}

#[test]
fn create_given_classic_sod1155_version_should_return_v9() {
    // Act
    let result = EnergizeFormat::resolve(CombatLogVersion::CLASSIC_SOD_1_15_5);

    // Assert
    assert_eq!(result, Ok(EnergizeFormat::V9));
}

#[test]
fn create_given_retail_version_should_return_v22() {
    // Act
    let result = EnergizeFormat::resolve(CombatLogVersion::RETAIL_12_0_1);

    // Assert
    assert_eq!(result, Ok(EnergizeFormat::V22));
}

#[test]
fn set_parameters_given_v9_should_parse_correctly() {
    // Arrange
    // Parameters: amount, powerType, [overEnergize, maxPower]
    let parameters = ["100", "0", "20", "1000"];

    // Act
    let instance =
        SuffixData::from_parameters(Suffix::Energize(EnergizeFormat::V9), &parameters).unwrap();

    // Assert
    let SuffixData::Energize(EnergizeFormat::V9, instance) = instance else {
        panic!("not an EnergizeV9");
    };
    assert_eq!(instance.amount, 100.0);
    assert_eq!(instance.power_type, 0);
    assert_eq!(instance.over_energize, 20.0);
    assert_eq!(instance.max_power, Some(1000));
}

#[test]
fn set_parameters_given_v22_should_parse_correctly() {
    // Arrange
    // Parameters: amount, overEnergize, powerType, [maxPower]
    let parameters = ["100", "20", "0", "1000"];

    // Act
    let instance =
        SuffixData::from_parameters(Suffix::Energize(EnergizeFormat::V22), &parameters).unwrap();

    // Assert
    let SuffixData::Energize(EnergizeFormat::V22, instance) = instance else {
        panic!("not an EnergizeV22");
    };
    assert_eq!(instance.amount, 100.0);
    assert_eq!(instance.over_energize, 20.0);
    assert_eq!(instance.power_type, 0);
    assert_eq!(instance.max_power, Some(1000));
}
