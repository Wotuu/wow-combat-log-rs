use wow_combat_log::prefix::PrefixData;
use wow_combat_log::{Error, Prefix};

#[test]
fn create_from_event_name_given_an_event_name_returns_the_most_specific_prefix() {
    let cases = [
        ("swing", "SWING_DAMAGE", Prefix::Swing),
        ("swing missed", "SWING_MISSED", Prefix::Swing),
        (
            "swing damage landed support",
            "SWING_DAMAGE_LANDED_SUPPORT",
            Prefix::SwingDamageLandedSupport,
        ),
        ("range", "RANGE_DAMAGE", Prefix::Range),
        ("spell", "SPELL_DAMAGE", Prefix::Spell),
        ("spell cast success", "SPELL_CAST_SUCCESS", Prefix::Spell),
        ("spell aura applied", "SPELL_AURA_APPLIED", Prefix::Spell),
        (
            "spell periodic damage",
            "SPELL_PERIODIC_DAMAGE",
            Prefix::SpellPeriodic,
        ),
        (
            "spell periodic heal",
            "SPELL_PERIODIC_HEAL",
            Prefix::SpellPeriodic,
        ),
        (
            "spell periodic energize",
            "SPELL_PERIODIC_ENERGIZE",
            Prefix::SpellPeriodic,
        ),
        (
            "spell periodic missed",
            "SPELL_PERIODIC_MISSED",
            Prefix::SpellPeriodic,
        ),
        (
            "spell building damage",
            "SPELL_BUILDING_DAMAGE",
            Prefix::SpellBuilding,
        ),
        (
            "spell building heal",
            "SPELL_BUILDING_HEAL",
            Prefix::SpellBuilding,
        ),
    ];

    for (name, event_name, expected) in cases {
        let prefix = Prefix::from_event_name(event_name).unwrap();

        assert_eq!(prefix, expected, "{name}");
    }
}

#[test]
fn create_from_event_name_given_an_unknown_event_name_throws_exception() {
    // Act
    let error = Prefix::from_event_name("ENCOUNTER_START").unwrap_err();

    // Assert
    assert_eq!(error.php_class(), "Exception");
    assert_eq!(
        error.to_string(),
        "Unable to find prefix for ENCOUNTER_START!"
    );
}

#[test]
fn create_from_event_name_given_the_declared_mapping_order_returns_every_mapped_prefix_class() {
    let prefixes = Prefix::ALL_NAMES;
    let mut unreachable = vec![];

    for (index, prefix) in prefixes.iter().enumerate() {
        for earlier_prefix in &prefixes[..index] {
            if prefix.starts_with(earlier_prefix) {
                unreachable.push(format!(
                    "{prefix} is unreachable: {earlier_prefix} is listed above it"
                ));
            }
        }
    }

    assert_eq!(unreachable, Vec::<String>::new());
}

#[test]
fn create_from_event_name_given_a_periodic_or_building_event_returns_a_prefix_that_is_also_a_spell_and_a_range()
 {
    let cases = [
        "SPELL_PERIODIC_DAMAGE",
        "SPELL_PERIODIC_HEAL",
        "SPELL_BUILDING_DAMAGE",
    ];

    for event_name in cases {
        let prefix = Prefix::from_event_name(event_name).unwrap();
        let prefix_data =
            PrefixData::from_parameters(prefix, &["12345", "Test Spell", "0x1"]).unwrap();

        assert!(prefix.is_spell(), "{event_name}");
        assert!(prefix_data.is_spell(), "{event_name}");
        assert!(prefix_data.range().is_some(), "{event_name}");
    }
}

#[test]
fn from_parameters_given_a_spell_id_that_is_not_an_integer_throws_type_error() {
    // Act
    let result = PrefixData::from_parameters(Prefix::SpellPeriodic, &["abc", "Test Spell", "0x1"]);

    // Assert
    assert_eq!(
        result,
        Err(Error::Type(
            "Cannot assign string to property Wotuu\\WowCombatLog\\CombatEvents\\Prefixes\\Range::$spellId of type int"
                .to_string()
        ))
    );
}

#[test]
fn from_parameters_given_a_swing_ignores_its_parameters() {
    // Act
    let prefix_data = PrefixData::from_parameters(Prefix::Swing, &["1", "2"]);

    // Assert
    assert_eq!(prefix_data, Ok(PrefixData::Swing));
}
