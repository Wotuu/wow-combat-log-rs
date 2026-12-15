use wow_combat_log::format::AdvancedDataFormat;
use wow_combat_log::{AdvancedData, CombatLogEntry, CombatLogVersion, Event};

fn parse_advanced_data(line: &str, combat_log_version: i64) -> AdvancedData<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry.parse_event(&[], Some(combat_log_version)).unwrap();

    match entry.into_parsed_event() {
        Some(Event::AdvancedCombatLogEvent(event)) => event.advanced_data,
        event => panic!("{event:?}"),
    }
}

struct Expected {
    info_guid: &'static str,
    owner_guid: Option<&'static str>,
    current_hp: i64,
    max_hp: i64,
    power: i64,
    armor: i64,
    unknown: Option<(i64, i64)>,
    absorb: i64,
    power_type: Vec<i64>,
    current_power: Vec<i64>,
    max_power: Vec<i64>,
    power_cost: Vec<i64>,
    position_x: f64,
    position_y: f64,
    ui_map_id: i64,
    facing: f64,
    level: i64,
}

fn assert_advanced_data(name: &str, advanced_data: &AdvancedData, expected: &Expected) {
    fn guid<'a>(guid: Option<wow_combat_log::Guid<'a>>) -> Option<&'a str> {
        guid.map(|guid| guid.guid())
    }
    assert_eq!(
        guid(advanced_data.info_guid().unwrap()),
        Some(expected.info_guid),
        "{name}"
    );
    assert_eq!(
        guid(advanced_data.owner_guid().unwrap()),
        expected.owner_guid,
        "{name}"
    );
    assert_eq!(advanced_data.current_hp(), expected.current_hp, "{name}");
    assert_eq!(advanced_data.max_hp(), expected.max_hp, "{name}");
    assert_eq!(advanced_data.attack_power(), expected.power, "{name}");
    assert_eq!(advanced_data.spell_power(), expected.power, "{name}");
    assert_eq!(advanced_data.armor(), expected.armor, "{name}");
    if let Some((unknown1, unknown2)) = expected.unknown {
        assert_eq!(advanced_data.unknown1(), Some(unknown1), "{name}");
        assert_eq!(advanced_data.unknown2(), Some(unknown2), "{name}");
    }
    assert_eq!(advanced_data.absorb(), expected.absorb, "{name}");
    assert_eq!(advanced_data.power_type(), expected.power_type, "{name}");
    assert_eq!(
        advanced_data.current_power(),
        expected.current_power,
        "{name}"
    );
    assert_eq!(advanced_data.max_power(), expected.max_power, "{name}");
    assert_eq!(advanced_data.power_cost(), expected.power_cost, "{name}");
    assert!(
        (advanced_data.position_x() - expected.position_x).abs() <= 0.001,
        "{name}"
    );
    assert!(
        (advanced_data.position_y() - expected.position_y).abs() <= 0.001,
        "{name}"
    );
    assert_eq!(advanced_data.ui_map_id(), expected.ui_map_id, "{name}");
    assert!(
        (advanced_data.facing() - expected.facing).abs() <= 0.0001,
        "{name}"
    );
    assert_eq!(advanced_data.level(), expected.level, "{name}");
}

#[test]
fn parse_event_given_classic_advanced_event_returns_advanced_data_v9() {
    let cases = [
        (
            "Player, no owner",
            "5/27 21:14:03.521  SPELL_CAST_SUCCESS,Player-4904-00BE51D0,\"Laronia-ClassicPTRRealm1\",0x511,0x0,0000000000000000,nil,0x80000000,0x80000000,768,\"Cat Form\",0x1,Player-4904-00BE51D0,0000000000000000,59,100,4996,104,4644,0,6032,7311,1223,-339.18,94.39,220,3.3890,200",
            Expected {
                info_guid: "Player-4904-00BE51D0",
                owner_guid: None,
                current_hp: 59,
                max_hp: 100,
                power: 4996,
                armor: 104,
                unknown: None,
                absorb: 4644,
                power_type: vec![0],
                current_power: vec![6032],
                max_power: vec![7311],
                power_cost: vec![1223],
                position_x: -94.39,
                position_y: -339.18,
                ui_map_id: 220,
                facing: 3.3890,
                level: 200,
            },
        ),
        (
            "Pet with an owner",
            "5/27 21:16:48.104  SPELL_CAST_SUCCESS,Pet-0-4904-0-14-1863-0102C3D4E5,\"Grezzik\",0x1114,0x0,Creature-0-4904-0-14-3111-00006F2A11,\"Razormane Quilboar\",0x10a48,0x0,7814,\"Lash of Pain\",0x20,Pet-0-4904-0-14-1863-0102C3D4E5,Player-4904-00BE51D0,3485,4120,412,1876,215,0,2915,3340,190,-8540.21,2049.67,1428,4.7123,60",
            Expected {
                info_guid: "Pet-0-4904-0-14-1863-0102C3D4E5",
                owner_guid: Some("Player-4904-00BE51D0"),
                current_hp: 3485,
                max_hp: 4120,
                power: 412,
                armor: 1876,
                unknown: None,
                absorb: 215,
                power_type: vec![0],
                current_power: vec![2915],
                max_power: vec![3340],
                power_cost: vec![190],
                position_x: -2049.67,
                position_y: -8540.21,
                ui_map_id: 1428,
                facing: 4.7123,
                level: 60,
            },
        ),
    ];

    for (name, line, expected) in cases {
        let advanced_data = parse_advanced_data(line, CombatLogVersion::CLASSIC);

        assert_eq!(advanced_data.format(), AdvancedDataFormat::V9, "{name}");
        assert_eq!(advanced_data.unknown1(), None, "{name}");
        assert_advanced_data(name, &advanced_data, &expected);
    }
}

#[test]
fn parse_event_given_season_of_discovery_advanced_event_returns_advanced_data_v9_so_d() {
    let player_line = "12/9/2024 18:51:23.3640  SPELL_CAST_SUCCESS,Player-5827-01FF533F,\"Nikp-LivingFlame-EU\",0x511,0x0,0000000000000000,nil,0x80000000,0x80000000,425600,\"Horn of Lordaeron\",0x1,Player-5827-01FF533F,0000000000000000,100,100,0,0,0,0,0,-1,0,0,0,-8213.53,2012.04,0,1.3086,72";
    let pet_line = "12/9/2024 19:02:11.8770  SPELL_CAST_SUCCESS,Pet-0-5208-531-679-1863-0102C3D4E5,\"Grezzik\",0x1114,0x0,Creature-0-5208-531-679-15262-0001573C0B,\"Obsidian Eradicator\",0x10a48,0x0,7814,\"Lash of Pain\",0x20,Pet-0-5208-531-679-1863-0102C3D4E5,Player-5827-02477156,3485,4120,412,1876,37,58,215,0,2915,3340,190,-8540.21,2049.67,1428,4.7123,60";
    let player = || Expected {
        info_guid: "Player-5827-01FF533F",
        owner_guid: None,
        current_hp: 100,
        max_hp: 100,
        power: 0,
        armor: 0,
        unknown: Some((0, 0)),
        absorb: 0,
        power_type: vec![-1],
        current_power: vec![0],
        max_power: vec![0],
        power_cost: vec![0],
        position_x: -2012.04,
        position_y: -8213.53,
        ui_map_id: 0,
        facing: 1.3086,
        level: 72,
    };
    let pet = || Expected {
        info_guid: "Pet-0-5208-531-679-1863-0102C3D4E5",
        owner_guid: Some("Player-5827-02477156"),
        current_hp: 3485,
        max_hp: 4120,
        power: 412,
        armor: 1876,
        unknown: Some((37, 58)),
        absorb: 215,
        power_type: vec![0],
        current_power: vec![2915],
        max_power: vec![3340],
        power_cost: vec![190],
        position_x: -2049.67,
        position_y: -8540.21,
        ui_map_id: 1428,
        facing: 4.7123,
        level: 60,
    };
    let cases = [
        (
            "SoD 1.15.5 player",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            player_line,
            player(),
        ),
        (
            "SoD 1.15.5 pet",
            CombatLogVersion::CLASSIC_SOD_1_15_5,
            pet_line,
            pet(),
        ),
        (
            "SoD 1.15.7 pet",
            CombatLogVersion::CLASSIC_SOD_1_15_7,
            pet_line,
            pet(),
        ),
        (
            "TBC 2.5.5 pet",
            CombatLogVersion::CLASSIC_TBC_2_5_5,
            pet_line,
            pet(),
        ),
    ];

    for (name, combat_log_version, line, expected) in cases {
        let advanced_data = parse_advanced_data(line, combat_log_version);

        assert_eq!(advanced_data.format(), AdvancedDataFormat::V9SoD, "{name}");
        assert_advanced_data(name, &advanced_data, &expected);
    }
}
