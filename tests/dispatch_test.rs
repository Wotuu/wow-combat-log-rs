use wow_combat_log::event::SPECIAL_EVENT_ALL;
use wow_combat_log::format::{DamageFormat, MissedFormat};
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Error, Event, Prefix, Suffix};

/// Synthetic generic data: source and destination GUID, name, flags and raid flags.
const GENERIC_DATA: &str = "Player-1084-0A4BFB68,\"Source\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Dest\",0xa48,0x0";

fn parse(line: &str, combat_log_version: i64) -> Result<Option<Event<'_>>, Error> {
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], Some(combat_log_version))?;

    Ok(entry.into_parsed_event())
}

/// `count` parameters of `0`.
fn zeros(count: usize) -> String {
    vec!["0"; count].join(",")
}

#[test]
fn parse_event_given_a_special_event_name_dispatches_to_its_special_event() {
    let rows = [
        ("CombatLogVersion", "22,ADVANCED_LOG_ENABLED,1,BUILD_VERSION,12.1.0,PROJECT_ID,1".to_string()),
        ("ZoneChange", "2526,\"Zone\",23".to_string()),
        ("MapChange", "2097,\"Map\",1.5,2.5,-3.5,-4.5".to_string()),
        ("ChallengeModeStart", "\"Zone\",2526,402,10,[9]".to_string()),
        ("ChallengeModeEnd", "2526,1,10,1000,1.5,2.5".to_string()),
        ("EncounterStartV20", "2563,\"Boss\",8,5,2526".to_string()),
        ("EncounterEndV20", "2563,\"Boss\",8,5,1,1000".to_string()),
        ("CombatantInfoV22", format!("Player-1084-0A6C4CFA,{},[],(),[],[],0,0,0,0", zeros(24))),
        ("PartyKill", format!("{GENERIC_DATA},0")),
        ("UnitDestroyed", format!("{GENERIC_DATA},0")),
        ("UnitDied", format!("{GENERIC_DATA},0")),
        ("UnitDissipates", String::new()),
        ("SpellAbsorbedSupportV20", zeros(22)),
        ("SpellAbsorbedV20", zeros(21)),
        ("EnvironmentalDamageV22", zeros(38)),
        ("DamageSplitV22", zeros(41)),
        ("DamageShieldMissedV20", zeros(15)),
        ("DamageShieldV22", zeros(41)),
        ("SpellResurrect", format!("{GENERIC_DATA},7328,\"Redemption\",0x2")),
        ("Emote", "Creature-0-1-2-3-4-5,\"Name\",0000000000000000,nil,Text".to_string()),
        ("EnchantApplied", format!("{GENERIC_DATA},\"Rune\",195505,\"Item\"")),
        ("EnchantRemoved", format!("{GENERIC_DATA},\"Rune\",195505,\"Item\"")),
        ("WorldMarkerPlaced", "2526,1,1.5,2.5".to_string()),
        ("WorldMarkerRemoved", "1".to_string()),
        ("StaggerClear", "Player-1084-0A6C4CFA,1.5".to_string()),
        ("StaggerPrevented", "Player-1084-0A6C4CFA,1.5".to_string()),
        ("RioLogVersion", "1,SEGMENT_TYPE,mplus_trash,APP_VERSION,4.11.2,PROCESSOR_VERSION,1,PLATFORM,win32,INSTANCE_ID,2811,DUNGEON_ID,558,SEGMENT_ID,1,CORRELATION_ID,abc,CHALLENGE_MODE_STARTED_AT,1780258447159,TYPE,trash".to_string()),
    ];

    for (event_name, (expected_class_name, parameters)) in SPECIAL_EVENT_ALL.into_iter().zip(rows) {
        let line = if parameters.is_empty() {
            format!("3/25/2026 10:36:28.9051  {event_name}")
        } else {
            format!("3/25/2026 10:36:28.9051  {event_name},{parameters}")
        };

        let event = parse(&line, CombatLogVersion::RETAIL_12_1_0)
            .unwrap_or_else(|error| panic!("{event_name}: {error}"))
            .unwrap();

        assert_eq!(event.class_name(), expected_class_name, "{event_name}");
        assert_eq!(event.base().event_name(), event_name);
    }
}

#[test]
fn parse_event_given_a_versioned_special_event_resolves_its_format_by_version() {
    // Arrange
    let classic_line = format!("3/25/2026 10:36:28.9051  DAMAGE_SHIELD,{}", zeros(37));
    let retail_line = format!("3/25/2026 10:36:28.9051  DAMAGE_SHIELD,{}", zeros(38));

    // Act
    let classic = parse(&classic_line, CombatLogVersion::CLASSIC).unwrap();
    let retail = parse(&retail_line, CombatLogVersion::RETAIL_10_1_0).unwrap();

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
    let line = format!(
        "3/25/2026 10:36:28.9051  SPELL_PERIODIC_DAMAGE,{GENERIC_DATA},589,\"Shadow Word: Pain\",0x20,100,90,-1,32,nil,nil,nil,nil,nil,nil"
    );

    let event = parse(&line, CombatLogVersion::RETAIL_10_1_0)
        .unwrap()
        .unwrap();

    // Assert
    let Event::CombatLogEvent(event) = event else {
        panic!("{event:?}");
    };
    assert_eq!(event.prefix.kind(), Prefix::SpellPeriodic);
    assert_eq!(event.suffix.kind(), Suffix::Damage(DamageFormat::V20));
    assert_eq!(event.generic_data.dest_name(), "Dest");
    assert_eq!(event.prefix.range().unwrap().spell_id(), 589);
    assert_eq!(event.suffix.damage().unwrap().amount, 100);
}

#[test]
fn parse_event_given_more_than_23_parameters_dispatches_to_an_advanced_combat_event() {
    // Arrange
    let advanced_data = vec!["0"; 19].join(",");
    let advanced = format!(
        "3/25/2026 10:36:28.9051  SWING_MISSED,{GENERIC_DATA},{advanced_data},ABSORB,nil,100,200"
    );
    let not_advanced =
        format!("3/25/2026 10:36:28.9051  SWING_MISSED,{GENERIC_DATA},ABSORB,nil,100,200");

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
    assert_eq!(advanced.prefix.kind(), Prefix::Swing);
    assert_eq!(advanced.suffix.kind(), Suffix::Missed(MissedFormat::V22));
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
        let prefix = Prefix::from_event_name(event_name).unwrap();
        let suffix = Suffix::from_event_name(CombatLogVersion::RETAIL_12_1_0, event_name).unwrap();

        assert_eq!(prefix, expected_prefix, "{event_name}");
        assert_eq!(suffix.class_name(), expected_suffix, "{event_name}");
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
        let line = format!("3/25/2026 10:36:28.9051  {event_name},{GENERIC_DATA},1,\"Spell\",0x1");

        let error = parse(&line, CombatLogVersion::RETAIL_12_1_0).unwrap_err();

        assert_eq!(error, expected_error, "{name}");
        assert_eq!(error.php_class(), "Exception", "{name}");
    }
}

#[test]
fn parse_event_given_a_version_older_than_its_lineage_supports_throws_for_a_versioned_event() {
    let cases = [
        ("special event", "ENCOUNTER_END,1".to_string()),
        (
            "suffix",
            format!("SPELL_MISSED,{GENERIC_DATA},1,\"Spell\",0x1,ABSORB,nil"),
        ),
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

#[test]
fn parse_event_given_fewer_than_eight_parameters_throws_for_the_generic_data_before_the_prefix_lookup()
 {
    // Act
    let error = parse(
        "3/25/2026 10:36:28.9051  FOO_DAMAGE,1",
        CombatLogVersion::RETAIL_12_1_0,
    )
    .unwrap_err();

    // Assert
    assert_eq!(
        error.to_string(),
        "Invalid parameter count for Wotuu\\WowCombatLog\\CombatEvents\\GenericData\\Versions\\All\\GenericDataAll - wanted 8-8, got 1"
    );
    assert_eq!(error.php_class(), "InvalidArgumentException");
}

#[test]
fn parse_event_given_too_many_suffix_parameters_throws_with_the_suffix_class_and_its_maximum() {
    // Arrange
    let line =
        format!("3/25/2026 10:36:28.9051  SPELL_CAST_SUCCESS,{GENERIC_DATA},1,\"Spell\",0x1,extra");

    // Act
    let error = parse(&line, CombatLogVersion::RETAIL_12_1_0).unwrap_err();

    // Assert
    assert_eq!(
        error.to_string(),
        "Invalid parameter count for Wotuu\\WowCombatLog\\CombatEvents\\Suffixes\\CastSuccess - wanted 0, got 1"
    );
}
