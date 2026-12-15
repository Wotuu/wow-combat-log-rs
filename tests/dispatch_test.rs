use wow_combat_log::event::SPECIAL_EVENT_ALL;
use wow_combat_log::format::{DamageFormat, MissedFormat};
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Error, Event, Prefix, Suffix};

fn parse(line: &str, combat_log_version: i64) -> Result<Option<Event<'_>>, Error> {
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], Some(combat_log_version))?;

    Ok(entry.into_parsed_event())
}

#[test]
fn parse_event_given_a_special_event_name_dispatches_to_its_special_event() {
    let expected_class_names = [
        "CombatLogVersion",
        "ZoneChange",
        "MapChange",
        "ChallengeModeStart",
        "ChallengeModeEnd",
        "EncounterStartV20",
        "EncounterEndV20",
        "CombatantInfoV22",
        "PartyKill",
        "UnitDestroyed",
        "UnitDied",
        "UnitDissipates",
        "SpellAbsorbedSupportV20",
        "SpellAbsorbedV20",
        "EnvironmentalDamageV22",
        "DamageSplitV22",
        "DamageShieldMissedV20",
        "DamageShieldV22",
        "SpellResurrect",
        "Emote",
        "EnchantApplied",
        "EnchantRemoved",
        "WorldMarkerPlaced",
        "WorldMarkerRemoved",
        "StaggerClear",
        "StaggerPrevented",
        "RioLogVersion",
    ];

    for (event_name, expected_class_name) in SPECIAL_EVENT_ALL.into_iter().zip(expected_class_names)
    {
        let line = format!("3/25/2026 10:36:28.9051  {event_name},1,2");

        let event = parse(&line, CombatLogVersion::RETAIL_12_1_0)
            .unwrap_or_else(|error| panic!("{event_name}: {error}"))
            .unwrap();

        assert_eq!(event.class_name(), expected_class_name, "{event_name}");
        assert_eq!(event.base().event_name(), event_name);
    }
}

#[test]
fn parse_event_given_a_versioned_special_event_resolves_its_format_by_version() {
    // Act
    let classic = parse(
        "3/25/2026 10:36:28.9051  DAMAGE_SHIELD,1",
        CombatLogVersion::CLASSIC,
    )
    .unwrap();
    let retail = parse(
        "3/25/2026 10:36:28.9051  DAMAGE_SHIELD,1",
        CombatLogVersion::RETAIL_10_1_0,
    )
    .unwrap();

    // Assert
    assert_eq!(
        classic.map(|event| event.class_name()),
        Some("DamageShieldV9")
    );
    assert_eq!(
        retail.map(|event| event.class_name()),
        Some("DamageShieldV20")
    );
}

#[test]
fn parse_event_given_a_combat_event_dispatches_to_its_prefix_and_suffix() {
    // Act
    let event = parse(
        "3/25/2026 10:36:28.9051  SPELL_PERIODIC_DAMAGE,a,b,c",
        CombatLogVersion::RETAIL_10_1_0,
    )
    .unwrap()
    .unwrap();

    // Assert
    let Event::CombatLogEvent(event) = event else {
        panic!("{event:?}");
    };
    assert_eq!(event.prefix, Prefix::SpellPeriodic);
    assert_eq!(event.suffix, Suffix::Damage(DamageFormat::V20));
    assert_eq!(event.parameters, vec!["a", "b", "c"]);
}

#[test]
fn parse_event_given_more_than_23_parameters_dispatches_to_an_advanced_combat_event() {
    // Arrange
    let parameters = vec!["0"; 24].join(",");
    let advanced = format!("3/25/2026 10:36:28.9051  SWING_MISSED,{parameters}");
    let not_advanced = format!(
        "3/25/2026 10:36:28.9051  SWING_MISSED,{}",
        vec!["0"; 23].join(",")
    );

    // Act
    let advanced = parse(&advanced, CombatLogVersion::RETAIL_11_0_5)
        .unwrap()
        .unwrap();
    let not_advanced = parse(&not_advanced, CombatLogVersion::RETAIL_11_0_5)
        .unwrap()
        .unwrap();

    // Assert
    let Event::AdvancedCombatLogEvent(advanced) = advanced else {
        panic!("{advanced:?}");
    };
    assert_eq!(advanced.prefix, Prefix::Swing);
    assert_eq!(advanced.suffix, Suffix::Missed(MissedFormat::V22));
    assert_eq!(not_advanced.class_name(), "CombatLogEvent");
}

#[test]
fn parse_event_given_overlapping_prefixes_and_suffixes_picks_the_longest() {
    let cases = [
        (
            "SWING_DAMAGE_LANDED_SUPPORT",
            Prefix::SwingDamageLandedSupport,
            "DamageLandedSupportV22",
        ),
        ("SPELL_BUILDING_HEAL", Prefix::SpellBuilding, "Heal"),
        (
            "SPELL_DURABILITY_DAMAGE_ALL",
            Prefix::Spell,
            "DurabilityDamageAll",
        ),
        ("SPELL_DURABILITY_DAMAGE", Prefix::Spell, "DurabilityDamage"),
        ("SPELL_EMPOWER_INTERRUPT", Prefix::Spell, "EmpowerInterrupt"),
        ("SPELL_AURA_BROKEN_SPELL", Prefix::Spell, "AuraBrokenSpell"),
        ("RANGE_DAMAGE", Prefix::Range, "DamageV22"),
    ];

    for (event_name, expected_prefix, expected_suffix) in cases {
        let line = format!("3/25/2026 10:36:28.9051  {event_name},1");

        let Some(Event::CombatLogEvent(event)) =
            parse(&line, CombatLogVersion::RETAIL_12_1_0).unwrap()
        else {
            panic!("{event_name}");
        };

        assert_eq!(event.prefix, expected_prefix, "{event_name}");
        assert_eq!(event.suffix.class_name(), expected_suffix, "{event_name}");
    }
}

#[test]
fn parse_event_given_an_unknown_event_name_throws_exception() {
    let cases = [
        (
            "no prefix",
            "FOO_DAMAGE",
            Error::UnknownPrefix("FOO_DAMAGE".to_string()),
        ),
        (
            "no suffix",
            "SPELL_FOO",
            Error::UnknownSuffix("SPELL_FOO".to_string()),
        ),
    ];

    for (name, event_name, expected_error) in cases {
        let line = format!("3/25/2026 10:36:28.9051  {event_name},1");

        let error = parse(&line, CombatLogVersion::RETAIL_12_1_0).unwrap_err();

        assert_eq!(error, expected_error, "{name}");
        assert_eq!(error.php_class(), "Exception", "{name}");
    }
}

#[test]
fn parse_event_given_a_version_older_than_its_lineage_supports_throws_for_a_versioned_event() {
    let cases = [
        ("special event", "ENCOUNTER_END,1"),
        ("suffix", "SPELL_MISSED,1"),
    ];

    for (name, event_data) in cases {
        let line = format!("3/25/2026 10:36:28.9051  {event_data}");

        let error = parse(&line, 19_009_002_007).unwrap_err();

        assert!(
            matches!(error, Error::NoFormatForVersion { .. }),
            "{name}: {error:?}"
        );
    }
}
