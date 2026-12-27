use wow_combat_log::{CombatLogLineage, CombatLogVersion};

#[test]
fn from_combat_log_version_given_a_combat_log_version_returns_its_lineage() {
    let cases = [
        (
            "classic",
            CombatLogVersion::CLASSIC,
            CombatLogLineage::Classic,
        ),
        (
            "sod 1.15.5",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            CombatLogLineage::Classic,
        ),
        (
            "tbc 2.5.5",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            CombatLogLineage::Classic,
        ),
        (
            "unregistered classic",
            9_005_005_000,
            CombatLogLineage::Classic,
        ),
        (
            "retail 10.1.0",
            CombatLogVersion::RETAIL_10_1_0,
            CombatLogLineage::Retail,
        ),
        (
            "retail 12.1.0",
            CombatLogVersion::RETAIL_12_1_0,
            CombatLogLineage::Retail,
        ),
        (
            "unregistered old retail",
            19_009_002_007,
            CombatLogLineage::Retail,
        ),
        (
            "forever 1.60.1",
            CombatLogVersion::FOREVER_1_60_1,
            CombatLogLineage::Forever,
        ),
        (
            "unregistered forever",
            23_001_061_000,
            CombatLogLineage::Forever,
        ),
        (
            "classic era 1.60.1",
            9_001_060_001,
            CombatLogLineage::Classic,
        ),
    ];

    for (name, combat_log_version, expected_lineage) in cases {
        assert_eq!(
            CombatLogLineage::from_combat_log_version(combat_log_version),
            expected_lineage,
            "{name}"
        );
    }
}

#[test]
fn is_supported_given_a_combat_log_version_returns_whether_its_lineage_can_parse_it() {
    let cases = [
        ("oldest classic", CombatLogVersion::CLASSIC, true),
        ("unregistered classic", 9_005_005_000, true),
        ("oldest retail", CombatLogVersion::RETAIL_10_1_0, true),
        ("unregistered newer retail", 22_012_009_009, true),
        (
            "retail older than supported",
            CombatLogVersion::RETAIL_10_1_0 - 1,
            false,
        ),
        ("shadowlands retail", 19_009_002_007, false),
        ("oldest forever", CombatLogVersion::FOREVER_1_60_1, true),
        ("unregistered newer forever", 22_001_061_000, true),
        (
            "forever too old to support",
            CombatLogVersion::FOREVER_1_60_1 - 1,
            false,
        ),
    ];

    for (name, combat_log_version, expected_supported) in cases {
        assert_eq!(
            CombatLogVersion::is_supported(combat_log_version),
            expected_supported,
            "{name}"
        );
    }
}

#[test]
fn is_registered_given_a_registered_and_an_unregistered_version_returns_only_the_registered_one() {
    // Act
    let registered = CombatLogVersion::is_registered(CombatLogVersion::RETAIL_12_1_0);
    let unregistered = CombatLogVersion::is_registered(22_012_009_009);

    // Assert
    assert!(registered);
    assert!(!unregistered);
}

#[test]
fn get_latest_retail_given_the_registry_returns_the_newest_registered_retail_version() {
    // Act
    let result = CombatLogVersion::latest_retail();

    // Assert
    let newest = CombatLogVersion::RETAIL_ALL
        .iter()
        .map(|&(version, _)| version)
        .max();
    assert_eq!(Some(result), newest);
}
