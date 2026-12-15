use wow_combat_log::suffix::Heal;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, Prefix, Suffix, SuffixData};

/// Real 10.1.0 (COMBAT_LOG_VERSION 20) and 12.0.1 (COMBAT_LOG_VERSION 22) heal lines; their advanced
/// data blocks differ in length, so each is parsed under the versions sharing its advanced data
/// layout.
const LINE_V20_PREFIX: &str = "5/10 16:05:17.318  SPELL_PERIODIC_HEAL,Player-3684-0C47A8E2,\"Laililina-Mal'Ganis\",0x512,0x1,Player-86-09D1DAEB,\"Malachi-Terenas\",0x512,0x2,774,\"Rejuvenation\",0x8,Player-86-09D1DAEB,0000000000000000,693560,693560,11777,2172,14050,0,0,50000,50000,0,636.72,1253.03,1041,6.2321,423,";

const LINE_V22_PREFIX: &str = "3/25/2026 10:38:29.4491  SPELL_HEAL,Player-1303-09231FEC,\"Riptidewave-Aggra(Português)-EU\",0x512,0x80000000,Player-580-0AE12FF4,\"Palatsch-Blackmoore-EU\",0x512,0x80000020,61295,\"Riptide\",0x8,Player-580-0AE12FF4,0000000000000000,291718,446020,2494,698,4052,414,0,0,0,250000,250000,0,1801.07,-3077.86,2097,5.2480,247,";

const VERSIONS_V20: [i64; 2] = [
    CombatLogVersion::RETAIL_10_1_0,
    CombatLogVersion::RETAIL_11_0_2,
];

#[test]
fn parse_event_given_heal_event_returns_every_field() {
    let versions_v22 = CombatLogVersion::RETAIL_ALL
        .iter()
        .map(|&(version, _)| version)
        .filter(|version| !VERSIONS_V20.contains(version));

    let mut rows: Vec<(String, i64, String, Prefix, Heal)> = Vec::new();
    for version in VERSIONS_V20 {
        // Every suffix field differs, so a field read from the wrong position cannot pass
        rows.push((
            format!("{version}: distinct fields, critical"),
            version,
            format!("{LINE_V20_PREFIX}5729,6100,1200,371,1"),
            Prefix::SpellPeriodic,
            Heal {
                amount: 5729,
                base_amount: 6100,
                over_healing: 1200,
                absorbed: 371,
                critical: true,
            },
        ));
        // Unmodified real line: Rejuvenation on a target at full health, so all of it is overhealing
        rows.push((
            format!("{version}: real full overheal"),
            version,
            format!("{LINE_V20_PREFIX}5729,5729,5729,0,nil"),
            Prefix::SpellPeriodic,
            Heal {
                amount: 5729,
                base_amount: 5729,
                over_healing: 5729,
                absorbed: 0,
                critical: false,
            },
        ));
    }

    for version in versions_v22 {
        rows.push((
            format!("{version}: distinct fields, critical"),
            version,
            format!("{LINE_V22_PREFIX}19428,21370,4108,512,1"),
            Prefix::Spell,
            Heal {
                amount: 19428,
                base_amount: 21370,
                over_healing: 4108,
                absorbed: 512,
                critical: true,
            },
        ));
        // Unmodified real line: the target ends below full health, so there is no overhealing
        rows.push((
            format!("{version}: real no overheal"),
            version,
            format!("{LINE_V22_PREFIX}19428,19428,0,0,nil"),
            Prefix::Spell,
            Heal {
                amount: 19428,
                base_amount: 19428,
                over_healing: 0,
                absorbed: 0,
                critical: false,
            },
        ));
    }

    for (name, combat_log_version, heal_event, expected_prefix, expected) in &rows {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(heal_event);

        // Act
        combat_log_entry
            .parse_event(&[], Some(*combat_log_version))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let result = combat_log_entry.into_parsed_event().unwrap();

        // Assert
        let Event::AdvancedCombatLogEvent(result) = result else {
            panic!("{name}: not an AdvancedCombatLogEvent");
        };
        assert_eq!(result.prefix.kind(), *expected_prefix, "{name}");
        let SuffixData::Heal(suffix) = &result.suffix else {
            panic!("{name}: not a Heal");
        };
        assert_eq!(suffix.amount, expected.amount, "{name}: amount");
        assert_eq!(
            suffix.base_amount, expected.base_amount,
            "{name}: baseAmount"
        );
        assert_eq!(
            suffix.over_healing, expected.over_healing,
            "{name}: overhealing"
        );
        assert_eq!(suffix.absorbed, expected.absorbed, "{name}: absorbed");
        assert_eq!(suffix.critical, expected.critical, "{name}: critical");
    }
}

#[test]
fn set_parameters_given_combat_log_version_maps_every_field() {
    for &(combat_log_version, _) in CombatLogVersion::ALL {
        // Arrange
        let suffix = Suffix::from_event_name(combat_log_version, "SPELL_HEAL").unwrap();

        // Act
        let suffix =
            SuffixData::from_parameters(suffix, &["19428", "21370", "4108", "512", "1"]).unwrap();

        // Assert
        let SuffixData::Heal(suffix) = suffix else {
            panic!("{combat_log_version}: not a Heal");
        };
        assert_eq!(suffix.amount, 19428, "{combat_log_version}: amount");
        assert_eq!(
            suffix.base_amount, 21370,
            "{combat_log_version}: baseAmount"
        );
        assert_eq!(
            suffix.over_healing, 4108,
            "{combat_log_version}: overhealing"
        );
        assert_eq!(suffix.absorbed, 512, "{combat_log_version}: absorbed");
        assert!(suffix.critical, "{combat_log_version}: critical");
    }
}

#[test]
fn set_parameters_given_nil_critical_flag_returns_not_critical() {
    // Arrange
    let suffix = Suffix::from_event_name(CombatLogVersion::RETAIL_12_0_1, "SPELL_HEAL").unwrap();

    // Act
    let suffix =
        SuffixData::from_parameters(suffix, &["19428", "21370", "4108", "512", "nil"]).unwrap();

    // Assert
    let SuffixData::Heal(suffix) = suffix else {
        panic!("not a Heal");
    };
    assert!(!suffix.critical);
}
