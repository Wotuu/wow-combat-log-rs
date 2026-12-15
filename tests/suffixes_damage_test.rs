use wow_combat_log::suffix::Damage;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Event, Suffix};

#[test]
fn create_from_event_name_given_combat_log_version_returns_correct_suffix() {
    let rows = [
        (CombatLogVersion::CLASSIC, "DamageV20"),
        (CombatLogVersion::RETAIL_10_1_0, "DamageV20"),
        (CombatLogVersion::RETAIL_11_0_2, "DamageV20"),
        (CombatLogVersion::RETAIL_11_0_5, "DamageV22"),
        (CombatLogVersion::CLASSIC_TBC_2_5_5, "DamageV22"),
        (CombatLogVersion::CLASSIC_SOD_1_15_5, "DamageV22"),
        (CombatLogVersion::RETAIL_12_0_5, "DamageV22"),
    ];

    for (combat_log_version, expected_class_name) in rows {
        // Arrange

        // Act
        let suffix = Suffix::from_event_name(combat_log_version, "DAMAGE").unwrap();

        // Assert
        assert_eq!(
            suffix.class_name(),
            expected_class_name,
            "{combat_log_version}"
        );
        assert!(matches!(suffix, Suffix::Damage(_)), "{combat_log_version}");
    }
}

#[test]
fn set_parameters_given_a_damage_line_with_a_distinct_value_per_field_returns_each_field_from_its_own_position()
 {
    let rows = [
        (
            "v20 glancing and crushing swing",
            CombatLogVersion::RETAIL_10_1_0,
            "5/15 21:26:51.719  SWING_DAMAGE,Player-1084-0A5F4542,\"Paltalin-TarrenMill\",0x10512,0x0,Creature-0-4242-1841-14566-133852-00036285EB,\"Living Rot\",0xa48,0x0,Player-1084-0A5F4542,0000000000000000,609800,640290,10680,2174,28198,4324,0,50000,50000,0,854.49,1031.35,1041,5.4011,410,7155,8000,-1,1,11,22,33,nil,1,1",
            "DamageV20",
            Damage {
                amount: 7155,
                raw_amount: 8000,
                over_kill: -1,
                school: 1,
                resisted: 11,
                blocked: 22,
                absorbed: 33,
                critical: false,
                glancing: true,
                crushing: true,
                damage_type: None,
            },
        ),
        (
            "v22 critical single target spell",
            CombatLogVersion::RETAIL_12_0_1,
            "3/25/2026 10:38:29.4491  SPELL_DAMAGE,Player-1303-09231FEC,\"Riptidewave-Aggra(Português)-EU\",0x512,0x80000000,Creature-0-4241-2526-8814-197398-000343ACE6,\"Hungry Lasher\",0xa48,0x80000000,188389,\"Flame Shock\",0x4,Creature-0-4241-2526-8814-197398-000343ACE6,0000000000000000,291718,446020,2494,698,4052,414,0,0,0,250000,250000,0,1801.07,-3077.86,2097,5.2480,247,17716,20000,500,4,44,55,66,1,nil,nil,ST",
            "DamageV22",
            Damage {
                amount: 17716,
                raw_amount: 20000,
                over_kill: 500,
                school: 4,
                resisted: 44,
                blocked: 55,
                absorbed: 66,
                critical: true,
                glancing: false,
                crushing: false,
                damage_type: Some("ST"),
            },
        ),
        (
            "v22 swing without a damage type",
            CombatLogVersion::RETAIL_12_0_1,
            "3/25/2026 10:38:29.4491  SWING_DAMAGE,Player-1303-09231FEC,\"Riptidewave-Aggra(Português)-EU\",0x512,0x80000000,Creature-0-4241-2526-8814-197398-000343ACE6,\"Hungry Lasher\",0xa48,0x80000000,Player-1303-09231FEC,0000000000000000,291718,446020,2494,698,4052,414,0,0,0,250000,250000,0,1801.07,-3077.86,2097,5.2480,247,3001,3002,-1,1,0,0,0,nil,1,nil",
            "DamageV22",
            Damage {
                amount: 3001,
                raw_amount: 3002,
                over_kill: -1,
                school: 1,
                resisted: 0,
                blocked: 0,
                absorbed: 0,
                critical: false,
                glancing: true,
                crushing: false,
                damage_type: None,
            },
        ),
    ];

    for (name, combat_log_version, raw_event, expected_class_name, expected) in rows {
        // Arrange
        let mut combat_log_entry = CombatLogEntry::new(raw_event);

        // Act
        combat_log_entry
            .parse_event(&[], Some(combat_log_version))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let result = combat_log_entry.into_parsed_event().unwrap();

        // Assert
        let Event::AdvancedCombatLogEvent(result) = result else {
            panic!("{name}: not an AdvancedCombatLogEvent");
        };
        let suffix = &result.suffix;
        assert_eq!(suffix.class_name(), expected_class_name, "{name}");
        let damage = suffix.damage().unwrap();
        assert_eq!(damage.amount, expected.amount, "{name}");
        assert_eq!(damage.raw_amount, expected.raw_amount, "{name}");
        assert_eq!(damage.over_kill, expected.over_kill, "{name}");
        assert_eq!(damage.school, expected.school, "{name}");
        assert_eq!(damage.resisted, expected.resisted, "{name}");
        assert_eq!(damage.blocked, expected.blocked, "{name}");
        assert_eq!(damage.absorbed, expected.absorbed, "{name}");
        assert_eq!(damage.critical, expected.critical, "{name}");
        assert_eq!(damage.glancing, expected.glancing, "{name}");
        assert_eq!(damage.crushing, expected.crushing, "{name}");
        assert_eq!(damage.damage_type, expected.damage_type, "{name}");
    }
}
