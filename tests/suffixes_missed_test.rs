use wow_combat_log::format::MissedFormat;
use wow_combat_log::suffix::Missed;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, Guid, Suffix, SuffixData};

fn parse(line: &str, combat_log_version: i64) -> Event<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry
        .parse_event(&[], Some(combat_log_version))
        .unwrap_or_else(|error| panic!("{line}: {error}"));

    entry.into_parsed_event().unwrap()
}

fn suffix<'e, 'a>(event: &'e Event<'a>) -> &'e SuffixData<'a> {
    match event {
        Event::CombatLogEvent(event) => &event.suffix,
        Event::AdvancedCombatLogEvent(event) => &event.suffix,
        other => panic!("not a combat event: {}", other.class_name()),
    }
}

fn miss_type(miss_type: &str) -> Guid<'_> {
    Guid::create_from_guid_string(miss_type).unwrap().unwrap()
}

struct Expected<'a> {
    miss_type: &'a str,
    offhand: bool,
    amount_missed: i64,
    amount_total: i64,
    critical: bool,
    damage_type: Option<&'a str>,
}

fn assert_missed(name: &str, missed: &Missed<'_>, expected: &Expected<'_>) {
    assert_eq!(missed.miss_type, miss_type(expected.miss_type), "{name}");
    assert_eq!(missed.off_hand, expected.offhand, "{name}");
    assert_eq!(missed.amount_missed, expected.amount_missed, "{name}");
    assert_eq!(missed.amount_total, expected.amount_total, "{name}");
    assert_eq!(missed.critical, expected.critical, "{name}");
    assert_eq!(missed.damage_type, expected.damage_type, "{name}");
}

#[test]
fn create_from_event_name_given_combat_log_version_returns_correct_suffix() {
    let rows = [
        (CombatLogVersion::CLASSIC, "MissedV20"),
        (CombatLogVersion::CLASSIC_SOD_1_15_5, "MissedV9SoD"),
        (CombatLogVersion::RETAIL_10_1_0, "MissedV20"),
        (CombatLogVersion::RETAIL_11_0_2, "MissedV20"),
        (CombatLogVersion::RETAIL_11_0_5, "MissedV22"),
        (CombatLogVersion::CLASSIC_TBC_2_5_5, "MissedV9SoD"),
        (CombatLogVersion::CLASSIC_SOD_1_15_6, "MissedV9SoD"),
        (CombatLogVersion::CLASSIC_SOD_1_15_7, "MissedV9SoD"),
        (CombatLogVersion::RETAIL_12_0_5, "MissedV22"),
    ];

    for (combat_log_version, expected_class_name) in rows {
        // Arrange

        // Act
        let suffix = Suffix::from_event_name(combat_log_version, "MISSED").unwrap();

        // Assert
        assert_eq!(
            suffix.class_name(),
            expected_class_name,
            "{combat_log_version}"
        );
        assert!(matches!(suffix, Suffix::Missed(_)), "{combat_log_version}");
    }
}

#[test]
fn set_parameters_given_combat_log_line_v20_should_parse_parameters_correctly() {
    let mut rows: Vec<(String, String, Expected)> = Guid::MISS_TYPES
        .into_iter()
        .map(|miss_type| {
            (
                format!("Guid check {miss_type}"),
                format!(
                    "8/18/2024 14:24:27.4442  SPELL_MISSED,Creature-0-2085-2662-31810-228537-000041E7F7,\"Nightfall Shadowalker\",0xa48,0x0,Player-4184-00C9CE4F,\"Isak-TheseGoToEleven-TR\",0x511,0x20,431638,\"Umbral Rush\",0x20,{miss_type},nil"
                ),
                Expected {
                    miss_type,
                    offhand: false,
                    amount_missed: 0,
                    amount_total: 0,
                    critical: false,
                    damage_type: None,
                },
            )
        })
        .collect();
    rows.extend([
        (
            "Offhand check".to_string(),
            "8/18/2024 14:24:27.4442  SPELL_MISSED,Creature-0-2085-2662-31810-228537-000041E7F7,\"Nightfall Shadowalker\",0xa48,0x0,Player-4184-00C9CE4F,\"Isak-TheseGoToEleven-TR\",0x511,0x20,431638,\"Umbral Rush\",0x20,MISS,1".to_string(),
            Expected {
                miss_type: "MISS",
                offhand: true,
                amount_missed: 0,
                amount_total: 0,
                critical: false,
                damage_type: None,
            },
        ),
        (
            "Absorb check".to_string(),
            "9/29/2024 09:50:17.5901  SPELL_MISSED,Creature-0-4241-2669-4019-220195-0004F91421,\"Sureki Silkbinder\",0xa48,0x0,Player-1598-0F46FFFD,\"Renzyzard-Sunstrider-EU\",0x10512,0x0,443427,\"Web Bolt\",0x8,ABSORB,nil,2594650,2785099,nil".to_string(),
            Expected {
                miss_type: "ABSORB",
                offhand: false,
                amount_missed: 2594650,
                amount_total: 2785099,
                critical: false,
                damage_type: None,
            },
        ),
        (
            "Critical strike check".to_string(),
            "9/29/2024 09:50:17.5901  SPELL_MISSED,Creature-0-4241-2669-4019-220195-0004F91421,\"Sureki Silkbinder\",0xa48,0x0,Player-1598-0F46FFFD,\"Renzyzard-Sunstrider-EU\",0x10512,0x0,443427,\"Web Bolt\",0x8,ABSORB,nil,2594650,2785099,1".to_string(),
            Expected {
                miss_type: "ABSORB",
                offhand: false,
                amount_missed: 2594650,
                amount_total: 2785099,
                critical: true,
                damage_type: None,
            },
        ),
    ]);

    for (name, combat_log_line, expected) in &rows {
        // Arrange

        // Act
        let missed_event = parse(combat_log_line, CombatLogVersion::RETAIL_10_1_0);

        // Assert
        let SuffixData::Missed(MissedFormat::V20, missed_suffix) = suffix(&missed_event) else {
            panic!("{name}: not a MissedV20");
        };
        assert_missed(name, missed_suffix, expected);
    }
}

#[test]
fn set_parameters_given_combat_log_line_v22_should_parse_parameters_correctly() {
    let mut rows: Vec<(String, String, Expected)> = Guid::MISS_TYPES
        .into_iter()
        .map(|miss_type| {
            (
                format!("Guid check {miss_type}"),
                format!(
                    "11/9/2024 23:12:43.2561  SPELL_MISSED,Player-1084-0B0A5965,\"Wolflocks-TarrenMill-EU\",0x512,0x0,Creature-0-4251-2662-13168-214761-00002FDE4F,\"Nightfall Ritualist\",0xa48,0x80,30283,\"Shadowfury\",0x20,{miss_type},nil,AOE"
                ),
                Expected {
                    miss_type,
                    offhand: false,
                    amount_missed: 0,
                    amount_total: 0,
                    critical: false,
                    damage_type: Some("AOE"),
                },
            )
        })
        .collect();
    rows.extend([
        (
            "ST check".to_string(),
            "11/9/2024 23:12:43.2561  SPELL_MISSED,Player-1084-0B0A5965,\"Wolflocks-TarrenMill-EU\",0x512,0x0,Creature-0-4251-2662-13168-214761-00002FDE4F,\"Nightfall Ritualist\",0xa48,0x80,30283,\"Shadowfury\",0x20,IMMUNE,1,ST".to_string(),
            Expected {
                miss_type: "IMMUNE",
                offhand: true,
                amount_missed: 0,
                amount_total: 0,
                critical: false,
                damage_type: Some("ST"),
            },
        ),
        (
            "Offhand check".to_string(),
            "11/9/2024 23:12:43.2561  SPELL_MISSED,Player-1084-0B0A5965,\"Wolflocks-TarrenMill-EU\",0x512,0x0,Creature-0-4251-2662-13168-214761-00002FDE4F,\"Nightfall Ritualist\",0xa48,0x80,30283,\"Shadowfury\",0x20,IMMUNE,1,AOE".to_string(),
            Expected {
                miss_type: "IMMUNE",
                offhand: true,
                amount_missed: 0,
                amount_total: 0,
                critical: false,
                damage_type: Some("AOE"),
            },
        ),
        (
            "Absorb check".to_string(),
            "11/9/2024 23:13:39.5971  SPELL_MISSED,Creature-0-4251-2662-13168-214762-00002FDE81,\"Nightfall Commander\",0xa48,0x1,Player-1096-0AC6D32F,\"Andy-Ravenholdt-EU\",0x512,0x0,450756,\"Abyssal Howl\",0x20,ABSORB,nil,559824,745709,nil,AOE".to_string(),
            Expected {
                miss_type: "ABSORB",
                offhand: false,
                amount_missed: 559824,
                amount_total: 745709,
                critical: false,
                damage_type: Some("AOE"),
            },
        ),
        (
            "Absorb ST check".to_string(),
            "11/9/2024 23:13:39.5971  SPELL_MISSED,Creature-0-4251-2662-13168-214762-00002FDE81,\"Nightfall Commander\",0xa48,0x1,Player-1096-0AC6D32F,\"Andy-Ravenholdt-EU\",0x512,0x0,450756,\"Abyssal Howl\",0x20,ABSORB,nil,559824,745709,nil,ST".to_string(),
            Expected {
                miss_type: "ABSORB",
                offhand: false,
                amount_missed: 559824,
                amount_total: 745709,
                critical: false,
                damage_type: Some("ST"),
            },
        ),
        (
            "Critical strike check".to_string(),
            "11/9/2024 23:13:39.5971  SPELL_MISSED,Creature-0-4251-2662-13168-214762-00002FDE81,\"Nightfall Commander\",0xa48,0x1,Player-1096-0AC6D32F,\"Andy-Ravenholdt-EU\",0x512,0x0,450756,\"Abyssal Howl\",0x20,ABSORB,nil,559824,745709,1,AOE".to_string(),
            Expected {
                miss_type: "ABSORB",
                offhand: false,
                amount_missed: 559824,
                amount_total: 745709,
                critical: true,
                damage_type: Some("AOE"),
            },
        ),
        (
            "Swing".to_string(),
            "11/9/2024 23:12:35.9441  SWING_MISSED,Creature-0-4251-2662-13168-213892-00002FDE4F,\"Nightfall Shadowmage\",0xa48,0x1,Player-1403-09A74524,\"Llewéllyn-Draenor-EU\",0x512,0x20,PARRY,nil".to_string(),
            Expected {
                miss_type: "PARRY",
                offhand: false,
                amount_missed: 0,
                amount_total: 0,
                critical: false,
                damage_type: None,
            },
        ),
        (
            "ST Spell blocked".to_string(),
            "12/1/2024 18:09:26.2060  SPELL_MISSED,Creature-0-3767-2286-7825-163128-00004CA603,\"Zolramus Sorcerer\",0xa48,0x1,Player-1084-0AD81BAD,\"Crabix-TarrenMill-EU\",0x511,0x0,320462,\"Necrotic Bolt\",0x20,BLOCK,nil,524669,ST".to_string(),
            Expected {
                miss_type: "BLOCK",
                offhand: false,
                amount_missed: 524669,
                amount_total: 0,
                critical: false,
                damage_type: Some("ST"),
            },
        ),
        (
            "AoE Spell blocked".to_string(),
            "12/16/2024 22:06:47.0250  SPELL_MISSED,Creature-0-3893-2286-23755-165137-0000E0A455,\"Zolramus Gatekeeper\",0xa48,0x0,Player-1084-0AD81BAD,\"Crabix-TarrenMill-EU\",0x511,0x0,322757,\"Wrath of Zolramus\",0x20,BLOCK,nil,25094,AOE".to_string(),
            Expected {
                miss_type: "BLOCK",
                offhand: false,
                amount_missed: 25094,
                amount_total: 0,
                critical: false,
                damage_type: Some("AOE"),
            },
        ),
        (
            "Resist".to_string(),
            "12/21/2024 16:24:36.6390  SPELL_MISSED,Creature-0-3889-2652-5511-217194-000066EBC2,\"Sacred Weapon\",0x2111,0x0,Creature-0-3889-2652-5511-212405-000366E88D,\"Aspiring Forgehand\",0xa48,0x0,447258,\"Forge's Reckoning\",0x2,RESIST,nil,0,AOE".to_string(),
            Expected {
                miss_type: "RESIST",
                offhand: false,
                amount_missed: 0,
                amount_total: 0,
                critical: false,
                damage_type: Some("AOE"),
            },
        ),
    ]);

    for (name, combat_log_line, expected) in &rows {
        // Arrange

        // Act
        let missed_event = parse(combat_log_line, CombatLogVersion::RETAIL_11_0_5);

        // Assert
        let SuffixData::Missed(MissedFormat::V22, missed_suffix) = suffix(&missed_event) else {
            panic!("{name}: not a MissedV22");
        };
        assert_missed(name, missed_suffix, expected);
    }
}

#[test]
fn set_parameters_given_combat_log_line_v9_sod_should_parse_parameters_correctly() {
    let rows = [
        (
            "Miss",
            "12/9/2024 19:07:25.3510  SWING_MISSED,Player-5827-02477156,\"Shineqt-LivingFlame-EU\",0x514,0x0,Creature-0-5208-531-679-15262-0001573C0B,\"Obsidian Eradicator\",0x10a48,0x0,MISS,1",
            Expected {
                miss_type: "MISS",
                offhand: true,
                amount_missed: 0,
                amount_total: 0,
                critical: false,
                damage_type: None,
            },
        ),
        (
            "Absorb",
            "12/9/2024 19:07:25.3510  SPELL_MISSED,Creature-0-5208-531-679-15262-0001573C0B,\"Obsidian Eradicator\",0x10a48,0x0,Player-5827-02477156,\"Shineqt-LivingFlame-EU\",0x514,0x0,26350,\"Shock Blast\",0x8,ABSORB,nil,1234,5678",
            Expected {
                miss_type: "ABSORB",
                offhand: false,
                amount_missed: 1234,
                amount_total: 5678,
                critical: false,
                damage_type: None,
            },
        ),
    ];

    for (name, combat_log_line, expected) in &rows {
        // Arrange

        // Act
        let missed_event = parse(combat_log_line, CombatLogVersion::CLASSIC_SOD_1_15_5);

        // Assert
        let SuffixData::Missed(MissedFormat::V9SoD, missed_suffix) = suffix(&missed_event) else {
            panic!("{name}: not a MissedV9SoD");
        };
        assert_missed(name, missed_suffix, expected);
    }
}
