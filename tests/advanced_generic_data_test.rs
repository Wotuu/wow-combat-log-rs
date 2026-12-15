use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, GenericData};

const RAW_ADVANCED_RANGE_DAMAGE_EVENT: &str = "5/15 21:20:23.861  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,980750,988005,0,0,5043,0,1,0,0,0,671.47,1235.72,1041,1.1845,70,7255,5182,-1,1,0,0,0,1,nil,nil";

const ADVANCED_RANGE_DAMAGE_EVENTS: [&str; 5] = [
    RAW_ADVANCED_RANGE_DAMAGE_EVENT,
    "5/15 21:20:26.262  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,888657,988005,0,0,5043,0,1,0,0,0,671.33,1247.24,1041,0.5010,70,3939,5625,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:28.934  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,538506,988005,0,0,5043,0,1,0,0,0,677.25,1255.20,1041,0.1093,70,4074,5819,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:31.318  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,383066,988005,0,0,5043,0,1,0,0,0,682.78,1255.25,1041,3.7709,70,4041,5774,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:36.010  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-131436-0000E285EA,\"Chosen Blood Matron\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-131436-0000E285EA,0000000000000000,1294007,1580808,0,0,5043,0,1,0,0,0,673.54,1254.75,1041,3.3024,71,5665,7357,-1,1,0,0,0,nil,nil,nil",
];

fn parse_generic_data(line: &str, combat_log_version: i64) -> (&'static str, GenericData<'_>) {
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], Some(combat_log_version)).unwrap();

    match entry.into_parsed_event() {
        Some(Event::AdvancedCombatLogEvent(event)) => {
            ("AdvancedCombatLogEvent", event.generic_data)
        }
        Some(Event::CombatLogEvent(event)) => ("CombatLogEvent", event.generic_data),
        event => panic!("{event:?}"),
    }
}

#[test]
fn parse_event_should_return_generic_data_given_advanced_range_damage_event() {
    for line in ADVANCED_RANGE_DAMAGE_EVENTS {
        let (class_name, _) = parse_generic_data(line, CombatLogVersion::RETAIL_10_1_0);

        assert_eq!(class_name, "AdvancedCombatLogEvent", "{line}");
    }
}

#[test]
fn parse_event_should_return_valid_generic_data_given_advanced_range_damage_event() {
    let cases = [
        (
            RAW_ADVANCED_RANGE_DAMAGE_EVENT,
            [
                "Player-1084-0A4BFB68",
                "Ooteeny-TarrenMill",
                "0x512",
                "0x0",
                "Creature-0-4242-1841-14566-130909-00006285EA",
                "Fetid Maggot",
                "0xa48",
                "0x0",
            ],
        ),
        (
            ADVANCED_RANGE_DAMAGE_EVENTS[4],
            [
                "Player-1084-0A4BFB68",
                "Ooteeny-TarrenMill",
                "0x512",
                "0x0",
                "Creature-0-4242-1841-14566-131436-0000E285EA",
                "Chosen Blood Matron",
                "0xa48",
                "0x0",
            ],
        ),
    ];

    for (line, expected) in cases {
        let (_, generic_data) = parse_generic_data(line, CombatLogVersion::RETAIL_10_1_0);

        let guid = |guid: Option<wow_combat_log::Guid>| guid.unwrap().to_string();
        assert_eq!(
            [
                guid(generic_data.source_guid().unwrap()).as_str(),
                generic_data.source_name(),
                generic_data.source_flags(),
                generic_data.source_raid_flags(),
                guid(generic_data.dest_guid().unwrap()).as_str(),
                generic_data.dest_name(),
                generic_data.dest_flags(),
                generic_data.dest_raid_flags(),
            ],
            expected,
            "{line}"
        );
    }
}

#[test]
fn get_source_guid_called_twice_returns_equal_guids() {
    // Arrange
    let (_, generic_data) = parse_generic_data(
        RAW_ADVANCED_RANGE_DAMAGE_EVENT,
        CombatLogVersion::RETAIL_10_1_0,
    );

    // Act
    let first = generic_data.source_guid().unwrap();
    let second = generic_data.source_guid().unwrap();

    // Assert
    assert!(first.is_some());
    assert_eq!(first, second);
}

#[test]
fn get_dest_guid_called_on_its_own_returns_the_dest_guid() {
    // Arrange
    let (_, generic_data) = parse_generic_data(
        RAW_ADVANCED_RANGE_DAMAGE_EVENT,
        CombatLogVersion::RETAIL_10_1_0,
    );

    // Act
    let dest_guid = generic_data.dest_guid().unwrap();

    // Assert
    assert_eq!(
        dest_guid.map(|guid| guid.guid()),
        Some("Creature-0-4242-1841-14566-130909-00006285EA")
    );
}

#[test]
fn get_dest_guid_given_an_empty_guid_parses_to_null() {
    // Arrange
    let (_, generic_data) = parse_generic_data(
        "5/15 21:20:23.861  SPELL_CAST_SUCCESS,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,0000000000000000,nil,0x80000000,0x0,75,\"Auto Shot\",0x1",
        CombatLogVersion::RETAIL_10_1_0,
    );

    // Act
    let dest_guid = generic_data.dest_guid().unwrap();

    // Assert
    assert_eq!(dest_guid, None);
    assert_eq!(generic_data.dest_guid().unwrap(), None);
}

#[test]
fn get_source_guid_raw_called_before_and_after_guid_parsing_returns_the_same_raw_guid_string() {
    // Arrange
    let (_, generic_data) = parse_generic_data(
        RAW_ADVANCED_RANGE_DAMAGE_EVENT,
        CombatLogVersion::RETAIL_10_1_0,
    );

    // Act
    let raw_before_parsing = generic_data.source_guid_raw();
    generic_data.source_guid().unwrap();
    let raw_after_parsing = generic_data.source_guid_raw();

    // Assert
    assert_eq!(raw_before_parsing, "Player-1084-0A4BFB68");
    assert_eq!(raw_before_parsing, raw_after_parsing);
}

#[test]
fn get_dest_guid_raw_called_before_any_parsing_returns_the_raw_guid_string() {
    // Arrange
    let (_, generic_data) = parse_generic_data(
        RAW_ADVANCED_RANGE_DAMAGE_EVENT,
        CombatLogVersion::RETAIL_10_1_0,
    );

    // Act
    let raw = generic_data.dest_guid_raw();

    // Assert
    assert_eq!(raw, "Creature-0-4242-1841-14566-130909-00006285EA");
}

#[test]
fn parse_event_given_different_source_and_destination_raid_flags_returns_each_sides_own_flags() {
    // Act
    let (_, generic_data) = parse_generic_data(
        "3/25/2026 10:47:23.2961  SPELL_INTERRUPT,Player-580-0AE12FF4,\"Palatsch-Blackmoore-EU\",0x512,0x80000020,Creature-0-4241-2526-8814-196045-000343ACE6,\"Corrupted Manafiend\",0xa48,0x80000000,96231,\"Rebuke\",0x1,388862,\"Surge\",64",
        CombatLogVersion::RETAIL_12_0_1,
    );

    // Assert
    assert_eq!(generic_data.source_guid_raw(), "Player-580-0AE12FF4");
    assert_eq!(generic_data.source_name(), "Palatsch-Blackmoore-EU");
    assert_eq!(generic_data.source_flags(), "0x512");
    assert_eq!(generic_data.source_raid_flags(), "0x80000020");
    assert_eq!(
        generic_data.dest_guid_raw(),
        "Creature-0-4241-2526-8814-196045-000343ACE6"
    );
    assert_eq!(generic_data.dest_name(), "Corrupted Manafiend");
    assert_eq!(generic_data.dest_flags(), "0xa48");
    assert_eq!(generic_data.dest_raid_flags(), "0x80000000");
}
