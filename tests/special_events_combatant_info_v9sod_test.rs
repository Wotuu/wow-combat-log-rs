use wow_combat_log::format::CombatantInfoFormat;
use wow_combat_log::special::CombatantInfo;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Error, Event, parse_combat_log_line};

fn parse(line: &str) -> CombatantInfo<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry
        .parse_event(&[], Some(CombatLogVersion::CLASSIC_SOD_1_15_5))
        .unwrap();

    let Some(Event::CombatantInfo(event)) = entry.into_parsed_event() else {
        panic!("not a combatant info event: {line}");
    };
    assert_eq!(event.data.format, CombatantInfoFormat::V9SoD);

    event.data
}

#[test]
fn parse_event_given_combatant_info_event_should_validate_basic_stats() {
    let rows = [
        (
            "12/9/2024 19:19:15.2340  COMBATANT_INFO,Player-5827-02693AFC,1,198,197,517,450,320,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1492,0,(18,0,33),(),[(231167,76,(0,6933,0),(),()),(228247,66,(),(),()),(231170,76,(),(),()),(53,1,(),(),()),(231169,76,(0,7024,0),(),()),(231171,76,(0,7110,0),(),()),(231168,76,(0,6744,0),(),()),(231165,76,(0,7541,0),(),()),(226579,66,(0,7112,0),(),()),(231166,76,(0,6741,0),(),()),(228243,71,(0,7518,0),(),()),(230846,74,(0,7519,0),(),()),(231785,77,(),(),()),(230269,75,(),(),()),(17078,72,(7564,6749,0),(),()),(230838,81,(2504,2627,0),(),()),(220598,53,(),(),()),(13004,58,(),(),()),(0,0,(),(),())],[Player-5827-02693AFC,425198,1,Player-5827-02693AFC,413251,1,Player-5827-02693AFC,1213254,1,Player-5827-02693AFC,473387,1,Player-5827-01FF533F,425600,1,Player-5827-02693AFC,473450,1,Player-5827-02693AFC,473403,1,Player-5827-02693AFC,473441,1,Player-5827-02693AFC,473476,1,Player-5827-02693AFC,473399,1],0,0,()",
            "Player-5827-02693AFC",
            [
                1, 198, 197, 517, 450, 320, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1492,
                0, 0, 0, 0,
            ],
        ),
        (
            "12/9/2024 19:19:15.2340  COMBATANT_INFO,Player-5827-02693AFC,1,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,120,121,122,123,253,[(94957,117554,1)],(0,0,0,0),[(211024,606,(),(6652),())],[Player-1084-0A6C4CFA,462513],129,130,131",
            "Player-5827-02693AFC",
            [
                1, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117,
                118, 0, 120, 121, 122, 123, 253, 129, 130, 131,
            ],
        ),
    ];

    for (line, expected_player_guid, expected_stats) in rows {
        // Act
        let info = parse(line);

        // Assert
        assert_eq!(info.player_guid.guid(), expected_player_guid);
        assert_eq!(
            [
                info.faction,
                info.strength,
                info.agility,
                info.stamina,
                info.intellect,
                info.spirit,
                info.dodge,
                info.parry,
                info.block,
                info.crit_melee,
                info.crit_ranged,
                info.crit_spell,
                info.speed,
                info.lifesteal,
                info.haste_melee,
                info.haste_ranged,
                info.haste_spell,
                info.avoidance,
                info.mastery,
                info.versatility_damage_done,
                info.versatility_healing_done,
                info.versatility_damage_taken,
                info.armor,
                info.current_spec_id,
                info.honor_level,
                info.season,
                info.rating
            ],
            expected_stats,
            "faction, strength, agility, stamina, intellect, spirit, dodge, parry, block, crit_melee, crit_ranged, crit_spell, speed, lifesteal, haste_melee, haste_ranged, haste_spell, avoidance, mastery, versatility_damage_done, versatility_healing_done, versatility_damage_taken, armor, current_spec_id, honor_level, season, rating"
        );
    }
}

#[test]
fn set_parameters_given_a_combatant_that_is_not_a_player_throws_exception() {
    // Arrange
    let parameters = parse_combat_log_line("Creature-0-4241-2526-8814-197219-000043ACE6,1,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,120,121,122,123,253,[(94957,117554,1)],(0,0,0,0),[(211024,606,(),(6652),())],[Player-1084-0A6C4CFA,462513],129,130,131").unwrap();

    // Act
    let result = CombatantInfo::from_parameters(CombatantInfoFormat::V9SoD, &parameters);

    // Assert
    assert_eq!(result, Err(Error::PlayerGuidNotAPlayer));
    let error = result.unwrap_err();
    assert_eq!(error.to_string(), "PlayerGuid is not a Player");
    assert_eq!(error.php_class(), "Exception");
}
