use wow_combat_log::format::MissedFormat;
use wow_combat_log::suffix::SuffixData;
use wow_combat_log::{Error, Suffix};

#[test]
fn from_parameters_given_a_v22_miss_with_an_amount_but_no_critical_flag_returns_critical_like_php()
{
    // Act
    let suffix = SuffixData::from_parameters(
        Suffix::Missed(MissedFormat::V22),
        &["ABSORB", "nil", "100", "200"],
    )
    .unwrap();

    // Assert
    let SuffixData::Missed(_, missed) = suffix else {
        panic!("{suffix:?}");
    };
    assert_eq!(missed.amount_missed, 100);
    assert_eq!(missed.amount_total, 200);
    assert!(missed.critical);
    assert_eq!(missed.damage_type, None);
}

#[test]
fn from_parameters_given_a_v20_miss_with_an_amount_but_no_critical_flag_returns_not_critical() {
    // Act
    let suffix = SuffixData::from_parameters(
        Suffix::Missed(MissedFormat::V20),
        &["ABSORB", "nil", "100", "200"],
    )
    .unwrap();

    // Assert
    let SuffixData::Missed(_, missed) = suffix else {
        panic!("{suffix:?}");
    };
    assert!(!missed.critical);
}

#[test]
fn from_parameters_given_a_v22_miss_with_an_amount_but_no_total_throws_type_error_like_php() {
    // Act
    let result =
        SuffixData::from_parameters(Suffix::Missed(MissedFormat::V22), &["ABSORB", "nil", "100"]);

    // Assert
    assert_eq!(
        result,
        Err(Error::Type(
            "Cannot assign null to property Wotuu\\WowCombatLog\\CombatEvents\\Suffixes\\Missed\\V22\\MissedV22::$amountTotal of type int"
                .to_string()
        ))
    );
}
