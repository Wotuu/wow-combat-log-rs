use wow_combat_log::format::CombatantInfoFormat;
use wow_combat_log::special::CombatantInfo;
use wow_combat_log::{
    BracketedValue, CombatLogEntry, CombatLogVersion, Error, Event, parse_combat_log_line,
};

fn parse(line: &str) -> CombatantInfo<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry
        .parse_event(&[], Some(CombatLogVersion::FOREVER_1_60_1))
        .unwrap();

    let Some(Event::CombatantInfo(event)) = entry.into_parsed_event() else {
        panic!("not a combatant info event: {line}");
    };
    assert_eq!(event.data.format, CombatantInfoFormat::V22Forever);

    event.data
}

/// PHP's array notation, strings in single quotes.
fn render(values: &[BracketedValue<'_>]) -> String {
    let items: Vec<String> = values
        .iter()
        .map(|value| match value {
            BracketedValue::Int(integer) => integer.to_string(),
            BracketedValue::String(string) => format!("'{string}'"),
            BracketedValue::List(list) => render(list),
        })
        .collect();

    format!("[{}]", items.join(","))
}

#[test]
fn parse_event_given_combatant_info_event_should_validate_basic_stats() {
    let rows = [
        (
            "the stats this client fills in",
            "1/2/2026 12:00:01.000-5  COMBATANT_INFO,Player-1234-0ABCDEF0,1,44,31,73,37,45,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,329,1489,[(104753,129422,1)],(0,0,0,0),[(53,1,(),(),()),(14150,18,(41,0,0),(),())],[Player-1234-0ABCDEF0,1223755,1],1,0,0,0",
            "Player-1234-0ABCDEF0",
            [
                1, 44, 31, 73, 37, 45, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 329, 1489,
                1, 0, 0, 0,
            ],
        ),
        (
            "a distinct value per field",
            "1/2/2026 12:00:01.000-5  COMBATANT_INFO,Player-1234-0ABCDEF0,1,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,1489,[(104753,129422,1)],(0,0,0,0),[(53,1,(),(),()),(14150,18,(41,0,0),(),())],[Player-1234-0ABCDEF0,1223755,1],129,130,131,132",
            "Player-1234-0ABCDEF0",
            [
                1, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117,
                118, 119, 120, 121, 122, 123, 1489, 129, 130, 131, 132,
            ],
        ),
    ];

    for (name, line, expected_player_guid, expected_stats) in rows {
        // Act
        let info = parse(line);

        // Assert
        assert_eq!(info.player_guid.guid(), expected_player_guid, "{name}");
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
                info.rating,
                info.tier,
            ],
            expected_stats,
            "{name}: faction, strength, agility, stamina, intellect, spirit, dodge, parry, block, crit_melee, crit_ranged, crit_spell, speed, lifesteal, haste_melee, haste_ranged, haste_spell, avoidance, mastery, versatility_damage_done, versatility_healing_done, versatility_damage_taken, armor, current_spec_id, honor_level, season, rating, tier"
        );
        assert_eq!(info.unknown1, 0, "{name}");
        assert_eq!(render(&info.talents), "[[104753,129422,1]]", "{name}");
        assert_eq!(
            render(&info.equipped_items),
            "[[53,1,[],[],[]],[14150,18,[41,0,0],[],[]]]",
            "{name}"
        );
        assert_eq!(
            render(&info.interesting_auras),
            "['Player-1234-0ABCDEF0',1223755,1]",
            "{name}"
        );
    }
}

#[test]
fn set_parameters_given_a_combatant_that_is_not_a_player_throws_exception() {
    // Arrange
    let parameters = parse_combat_log_line("Creature-0-1234-43-567-1001-00000ABCDE,1,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,1489,[(104753,129422,1)],(0,0,0,0),[(53,1,(),(),()),(14150,18,(41,0,0),(),())],[Player-1234-0ABCDEF0,1223755,1],129,130,131,132").unwrap();

    // Act
    let result = CombatantInfo::from_parameters(CombatantInfoFormat::V22Forever, &parameters);

    // Assert
    assert_eq!(result, Err(Error::PlayerGuidNotAPlayer));
    let error = result.unwrap_err();
    assert_eq!(error.to_string(), "PlayerGuid is not a Player");
    assert_eq!(error.php_class(), "Exception");
}
