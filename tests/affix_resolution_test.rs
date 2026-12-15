use wow_combat_log::{CombatLogVersion, Error, Prefix, Suffix};

#[test]
fn create_from_event_name_given_repeated_calls_returns_the_same_class_each_time() {
    // Arrange
    let version = CombatLogVersion::RETAIL_12_0_5;
    let event_name = "SPELL_DAMAGE";

    // Act
    let first_suffix = Suffix::from_event_name(version, event_name).unwrap();
    let second_suffix = Suffix::from_event_name(version, event_name).unwrap();
    let first_prefix = Prefix::from_event_name(event_name).unwrap();
    let second_prefix = Prefix::from_event_name(event_name).unwrap();

    // Assert
    assert_eq!(first_suffix.class_name(), second_suffix.class_name());
    assert_eq!(first_prefix.class_name(), second_prefix.class_name());
}

#[test]
fn create_from_event_name_given_interleaved_combat_log_versions_resolves_per_version() {
    // Arrange
    let event_name = "SPELL_DAMAGE";
    let mut resolved_11_0_2 = vec![];
    let mut resolved_12_0_7 = vec![];

    // Act
    for _ in 0..3 {
        resolved_11_0_2.push(
            Suffix::from_event_name(CombatLogVersion::RETAIL_11_0_2, event_name)
                .unwrap()
                .class_name(),
        );
        resolved_12_0_7.push(
            Suffix::from_event_name(CombatLogVersion::RETAIL_12_0_7, event_name)
                .unwrap()
                .class_name(),
        );
    }

    // Assert
    assert_eq!(resolved_11_0_2, vec!["DamageV20"; 3]);
    assert_eq!(resolved_12_0_7, vec!["DamageV22"; 3]);
}

#[test]
fn create_from_event_name_given_event_name_resolves_to_class() {
    let cases = [
        ("Spell prefix", "SPELL_DAMAGE", "Spell"),
        ("Swing prefix", "SWING_DAMAGE", "Swing"),
    ];

    for (name, event_name, expected) in cases {
        let first_prefix = Prefix::from_event_name(event_name).unwrap();
        let second_prefix = Prefix::from_event_name(event_name).unwrap();

        assert_eq!(first_prefix.class_name(), expected, "{name}");
        assert_eq!(second_prefix.class_name(), expected, "{name}");
    }
}

#[test]
fn create_from_event_name_given_a_non_builder_suffix_resolves_to_class() {
    let cases = [
        ("Heal", "SPELL_HEAL", "Heal"),
        ("Absorbed", "SPELL_ABSORBED", "Absorbed"),
        ("Cast success", "SPELL_CAST_SUCCESS", "CastSuccess"),
        (
            "Longest match wins over a shorter one it ends with",
            "SPELL_AURA_BROKEN_SPELL",
            "AuraBrokenSpell",
        ),
    ];

    for (name, event_name, expected) in cases {
        let version = CombatLogVersion::RETAIL_12_0_5;
        let first_suffix = Suffix::from_event_name(version, event_name).unwrap();
        let second_suffix = Suffix::from_event_name(version, event_name).unwrap();

        assert_eq!(first_suffix.class_name(), expected, "{name}");
        assert_eq!(second_suffix.class_name(), expected, "{name}");
    }
}

#[test]
fn create_from_event_name_given_unresolvable_event_name_throws_every_time() {
    let version = CombatLogVersion::RETAIL_12_0_5;
    let event_name = "DEFINITELY_NOT_A_REAL_EVENT";

    for _ in 0..2 {
        let prefix_error = Prefix::from_event_name(event_name).unwrap_err();
        let suffix_error = Suffix::from_event_name(version, event_name).unwrap_err();

        assert!(matches!(prefix_error, Error::UnknownPrefix(_)));
        assert!(prefix_error.to_string().contains("Unable to find prefix"));
        assert!(matches!(suffix_error, Error::UnknownSuffix(_)));
        assert!(suffix_error.to_string().contains("Unable to find suffix"));
    }
}
