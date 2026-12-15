use wow_combat_log::format::AdvancedDataFormat;
use wow_combat_log::{AdvancedData, CombatLogEntry, CombatLogVersion, Event};

const RAW_ADVANCED_RANGE_DAMAGE_EVENT: &str = "5/15 21:20:23.861  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,980750,988005,0,0,5043,0,1,0,0,0,671.47,1235.72,1041,1.1845,70,7255,5182,-1,1,0,0,0,1,nil,nil";

const ADVANCED_RANGE_DAMAGE_EVENTS: [&str; 5] = [
    RAW_ADVANCED_RANGE_DAMAGE_EVENT,
    "5/15 21:20:26.262  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,888657,988005,0,0,5043,0,1,0,0,0,671.33,1247.24,1041,0.5010,70,3939,5625,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:28.934  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,538506,988005,0,0,5043,0,1,0,0,0,677.25,1255.20,1041,0.1093,70,4074,5819,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:31.318  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,383066,988005,0,0,5043,0,1,0,0,0,682.78,1255.25,1041,3.7709,70,4041,5774,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:36.010  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-131436-0000E285EA,\"Chosen Blood Matron\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-131436-0000E285EA,0000000000000000,1294007,1580808,0,0,5043,0,1,0,0,0,673.54,1254.75,1041,3.3024,71,5665,7357,-1,1,0,0,0,nil,nil,nil",
];

fn parse_advanced_data(line: &str, combat_log_version: i64) -> AdvancedData<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], Some(combat_log_version)).unwrap();

    match entry.into_parsed_event() {
        Some(Event::AdvancedCombatLogEvent(event)) => event.advanced_data,
        event => panic!("{event:?}"),
    }
}

#[test]
fn parse_event_should_return_advanced_data_given_advanced_range_damage_event() {
    for line in ADVANCED_RANGE_DAMAGE_EVENTS {
        let advanced_data = parse_advanced_data(line, CombatLogVersion::RETAIL_10_1_0);

        assert_eq!(advanced_data.format(), AdvancedDataFormat::V20, "{line}");
    }
}

#[test]
fn parse_event_should_return_valid_advanced_data_given_advanced_range_damage_event() {
    #[allow(clippy::type_complexity)]
    let cases: [(
        &str,
        &str,
        Option<&str>,
        [i64; 6],
        [Vec<i64>; 4],
        [f64; 2],
        i64,
        f64,
        i64,
    ); 3] = [
        (
            RAW_ADVANCED_RANGE_DAMAGE_EVENT,
            "Creature-0-4242-1841-14566-130909-00006285EA",
            None,
            [980750, 988005, 0, 0, 5043, 0],
            [vec![1], vec![0], vec![0], vec![0]],
            [-1235.72, 671.47],
            1041,
            1.1845,
            70,
        ),
        (
            ADVANCED_RANGE_DAMAGE_EVENTS[4],
            "Creature-0-4242-1841-14566-131436-0000E285EA",
            None,
            [1294007, 1580808, 0, 0, 5043, 0],
            [vec![1], vec![0], vec![0], vec![0]],
            [-1254.75, 673.54],
            1041,
            3.3024,
            71,
        ),
        (
            "5/15 21:20:24.467  SPELL_CAST_SUCCESS,Player-1084-0A6D63A6,\"Sadarøn-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-131436-0000E285EA,\"Chosen Blood Matron\",0x10a48,0x0,22568,\"Ferocious Bite\",0x1,Player-1084-0A6D63A6,0000000000000000,295296,370660,8542,2087,3228,4321,3|4,47|5,100|6,25|7,685.25,1257.08,1041,5.7142,407",
            "Player-1084-0A6D63A6",
            None,
            [295296, 370660, 8542, 2087, 3228, 4321],
            [vec![3, 4], vec![47, 5], vec![100, 6], vec![25, 7]],
            [-1257.08, 685.25],
            1041,
            5.7142,
            407,
        ),
    ];

    for (line, info_guid, owner_guid, stats, powers, position, ui_map_id, facing, level) in cases {
        let advanced_data = parse_advanced_data(line, CombatLogVersion::RETAIL_10_1_0);

        assert_eq!(
            advanced_data
                .info_guid()
                .unwrap()
                .map(|guid| guid.to_string()),
            Some(info_guid.to_string())
        );
        assert_eq!(
            advanced_data
                .owner_guid()
                .unwrap()
                .map(|guid| guid.to_string()),
            owner_guid.map(str::to_string)
        );
        assert_eq!(
            [
                advanced_data.current_hp(),
                advanced_data.max_hp(),
                advanced_data.attack_power(),
                advanced_data.spell_power(),
                advanced_data.armor(),
                advanced_data.absorb(),
            ],
            stats,
            "{line}"
        );
        assert_eq!(
            [
                advanced_data.power_type(),
                advanced_data.current_power(),
                advanced_data.max_power(),
                advanced_data.power_cost(),
            ],
            powers,
            "{line}"
        );
        assert_eq!(
            [advanced_data.position_x(), advanced_data.position_y()],
            position,
            "{line}"
        );
        assert_eq!(advanced_data.ui_map_id(), ui_map_id, "{line}");
        assert_eq!(advanced_data.facing(), facing, "{line}");
        assert_eq!(advanced_data.level(), level, "{line}");
    }
}

#[test]
fn get_info_guid_called_twice_returns_equal_guids() {
    // Arrange
    let advanced_data = parse_advanced_data(
        RAW_ADVANCED_RANGE_DAMAGE_EVENT,
        CombatLogVersion::RETAIL_10_1_0,
    );

    // Act
    let first = advanced_data.info_guid().unwrap();
    let second = advanced_data.info_guid().unwrap();

    // Assert
    assert!(first.is_some());
    assert_eq!(first, second);
}

#[test]
fn get_info_guid_raw_called_before_and_after_guid_parsing_returns_the_same_raw_guid_string() {
    // Arrange
    let advanced_data = parse_advanced_data(
        RAW_ADVANCED_RANGE_DAMAGE_EVENT,
        CombatLogVersion::RETAIL_10_1_0,
    );

    // Act
    let raw_before_parsing = advanced_data.info_guid_raw();
    advanced_data.info_guid().unwrap();
    let raw_after_parsing = advanced_data.info_guid_raw();

    // Assert
    assert_eq!(
        raw_before_parsing,
        "Creature-0-4242-1841-14566-130909-00006285EA"
    );
    assert_eq!(raw_before_parsing, raw_after_parsing);
}

#[test]
fn parse_event_given_a_v22_line_with_a_distinct_value_per_field_returns_each_field_from_its_own_position()
 {
    // Act
    let advanced_data = parse_advanced_data(
        "3/25/2026 10:38:29.4491  SWING_DAMAGE,Pet-0-4241-2526-8814-165189-0203C3ACE6,\"Devilsaur\",0x1112,0x80000000,Creature-0-4241-2526-8814-197398-000343ACE6,\"Hungry Lasher\",0xa48,0x80000000,Pet-0-4241-2526-8814-165189-0203C3ACE6,Player-1303-09231FEC,291718,446020,2494,698,4052,414,77,1234,2|3,50|60,100|120,5|6,1801.07,-3077.86,2097,5.2480,247,3001,3002,-1,1,0,0,0,nil,nil,nil",
        CombatLogVersion::RETAIL_12_0_1,
    );

    // Assert
    assert_eq!(advanced_data.format(), AdvancedDataFormat::V22);
    assert_eq!(
        advanced_data.info_guid().unwrap().map(|guid| guid.guid()),
        Some("Pet-0-4241-2526-8814-165189-0203C3ACE6")
    );
    assert_eq!(
        advanced_data.owner_guid().unwrap().map(|guid| guid.guid()),
        Some("Player-1303-09231FEC")
    );
    assert_eq!(advanced_data.current_hp(), 291718);
    assert_eq!(advanced_data.max_hp(), 446020);
    assert_eq!(advanced_data.attack_power(), 2494);
    assert_eq!(advanced_data.spell_power(), 698);
    assert_eq!(advanced_data.armor(), 4052);
    assert_eq!(advanced_data.unknown1(), Some(414));
    assert_eq!(advanced_data.unknown2(), Some(77));
    assert_eq!(advanced_data.absorb(), 1234);
    assert_eq!(advanced_data.power_type(), vec![2, 3]);
    assert_eq!(advanced_data.current_power(), vec![50, 60]);
    assert_eq!(advanced_data.max_power(), vec![100, 120]);
    assert_eq!(advanced_data.power_cost(), vec![5, 6]);
    assert_eq!(advanced_data.position_x(), 3077.86);
    assert_eq!(advanced_data.position_y(), 1801.07);
    assert_eq!(advanced_data.ui_map_id(), 2097);
    assert_eq!(advanced_data.facing(), 5.2480);
    assert_eq!(advanced_data.level(), 247);
}
