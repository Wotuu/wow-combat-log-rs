use wow_combat_log::special::Emote;
use wow_combat_log::{CombatLogEntry, CombatLogVersion, Error, Event};

#[test]
fn parse_event_given_emote_event_returns_correct_values() {
    let rows = [
        (
            "7/23/2026 21:16:11.380-5  EMOTE,Player-1427-0E8EA11C,\"Baifrosth\",Player-1427-0E8EA11C,\"Baifrosth\",Esto es patético, antiguo maestro, ni siquiera ese sucio demonio eredar recibe tantos golpes.",
            (
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "Esto es patético, antiguo maestro, ni siquiera ese sucio demonio eredar recibe tantos golpes.",
            ),
        ),
        (
            "7/23/2026 21:16:12.376-5  EMOTE,Player-1427-0E8EA11C,\"Baifrosth\",Player-1427-0E8EA11C,\"Baifrosth\",¡¡¡Atrápenlo, atrápenlo, atrápenlo, atrápenlo!!!",
            (
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "¡¡¡Atrápenlo, atrápenlo, atrápenlo, atrápenlo!!!",
            ),
        ),
        (
            "7/23/2026 21:16:30.882-5  EMOTE,Player-1427-0E8EA11C,\"Baifrosth\",Player-1427-0E8EA11C,\"Baifrosth\",Daglop agita la cabeza.",
            (
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "Daglop agita la cabeza.",
            ),
        ),
        (
            "3/25/2026 10:36:28.9051  EMOTE,Creature-0-4242-1841-14566-131318-00006285EA,\"Elder Leaxa\",0000000000000000,nil,|TINTERFACE\\ICONS\\INV_TikiMan2_Bloodtroll.blp:20|t Elder Leaxa begins to cast |cFFF00000|Hspell:264603|h[Blood Mirror]|h|r",
            (
                "Creature-0-4242-1841-14566-131318-00006285EA",
                "Elder Leaxa",
                "0000000000000000",
                "nil",
                "|TINTERFACE\\ICONS\\INV_TikiMan2_Bloodtroll.blp:20|t Elder Leaxa begins to cast |cFFF00000|Hspell:264603|h[Blood Mirror]|h|r",
            ),
        ),
        (
            "3/25/2026 10:16:13.2761  EMOTE,Creature-0-3019-2519-13090-189340-00005D7992,\"Chargath, Bane of Scales\",Player-3684-0D90C5CC,\"Novakk\",|TInterface\\Icons\\Spell_Nature_Slow.blp:20|tChargath, Bane of Scales targets you with |cFFFF0000|Hspell:373424|h[Grounding Spear]|h|r!",
            (
                "Creature-0-3019-2519-13090-189340-00005D7992",
                "Chargath, Bane of Scales",
                "Player-3684-0D90C5CC",
                "Novakk",
                "|TInterface\\Icons\\Spell_Nature_Slow.blp:20|tChargath, Bane of Scales targets you with |cFFFF0000|Hspell:373424|h[Grounding Spear]|h|r!",
            ),
        ),
        (
            "3/25/2026 10:16:13.2761  EMOTE,Player-1427-0E8EA11C,\"Baifrosth\",Player-1427-0E8EA11C,\"Baifrosth\",\"Esto es patético, antiguo maestro.\"",
            (
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "Player-1427-0E8EA11C",
                "Baifrosth",
                "Esto es patético, antiguo maestro.",
            ),
        ),
        (
            "3/25/2026 10:16:13.2761  EMOTE,Creature-0-3019-2519-13090-189340-00005D7992,\"Na\\\"me, X\",Player-3684-0D90C5CC,\"Novakk\",Hello, there",
            (
                "Creature-0-3019-2519-13090-189340-00005D7992",
                "Na\\\"me, X",
                "Player-3684-0D90C5CC",
                "Novakk",
                "Hello,there",
            ),
        ),
    ];

    for (line, expected) in rows {
        // Arrange
        let mut entry = CombatLogEntry::new(line);

        // Act
        entry
            .parse_event(&[], Some(CombatLogVersion::RETAIL_12_0_1))
            .unwrap();

        // Assert
        let Some(Event::Emote(event)) = entry.into_parsed_event() else {
            panic!("{line}");
        };
        let emote = event.data;
        assert_eq!(
            (
                emote.source_guid,
                emote.source_name,
                emote.dest_guid,
                emote.dest_name,
                emote.emote_text.as_ref()
            ),
            expected,
            "{line}"
        );
    }
}

#[test]
fn set_parameters_given_fewer_parameters_than_the_event_has_fields_throws_invalid_argument_exception()
 {
    // Arrange
    let raw_event =
        "3/25/2026 10:16:13.2761  EMOTE,Player-1427-0E8EA11C,\"Baifrosth\",Player-1427-0E8EA11C";

    // Act
    let result = Emote::from_parameters(
        &["Player-1427-0E8EA11C", "Baifrosth", "Player-1427-0E8EA11C"],
        raw_event,
    );

    // Assert
    assert!(
        matches!(result, Err(Error::InvalidParameterCount { count: 3, .. })),
        "{result:?}"
    );
    let error = result.unwrap_err();
    assert_eq!(error.php_class(), "InvalidArgumentException");
}
