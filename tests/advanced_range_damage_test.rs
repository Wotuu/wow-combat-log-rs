use wow_combat_log::{AdvancedCombatLogEvent, CombatLogEntry, CombatLogVersion, Event, Prefix};

fn parse_advanced(line: &str) -> AdvancedCombatLogEvent<'_> {
    let mut entry = CombatLogEntry::new(line);
    entry
        .parse_event(&[], Some(CombatLogVersion::RETAIL_10_1_0))
        .unwrap();

    match entry.into_parsed_event() {
        Some(Event::AdvancedCombatLogEvent(event)) => event,
        event => panic!("{event:?}"),
    }
}

/// Amount, raw amount, overkill, school, resisted, blocked, absorbed, critical, glancing and
/// crushing.
type ExpectedDamage = (i64, i64, i64, i64, i64, i64, i64, bool, bool, bool);

fn assert_damage(line: &str, event: &AdvancedCombatLogEvent, expected: ExpectedDamage) {
    let damage = event.suffix.damage().unwrap_or_else(|| panic!("{line}"));
    assert_eq!(
        (
            damage.amount,
            damage.raw_amount,
            damage.over_kill,
            damage.school,
            damage.resisted,
            damage.blocked,
            damage.absorbed,
            damage.critical,
            damage.glancing,
            damage.crushing,
        ),
        expected,
        "{line}"
    );
}

const RAW_ADVANCED_RANGE_DAMAGE_EVENT: &str = "5/15 21:20:23.861  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,980750,988005,0,0,5043,0,1,0,0,0,671.47,1235.72,1041,1.1845,70,7255,5182,-1,1,0,0,0,1,nil,nil";

const ADVANCED_RANGE_DAMAGE_EVENTS: [&str; 5] = [
    RAW_ADVANCED_RANGE_DAMAGE_EVENT,
    "5/15 21:20:26.262  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,888657,988005,0,0,5043,0,1,0,0,0,671.33,1247.24,1041,0.5010,70,3939,5625,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:28.934  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,538506,988005,0,0,5043,0,1,0,0,0,677.25,1255.20,1041,0.1093,70,4074,5819,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:31.318  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-130909-00006285EA,\"Fetid Maggot\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-130909-00006285EA,0000000000000000,383066,988005,0,0,5043,0,1,0,0,0,682.78,1255.25,1041,3.7709,70,4041,5774,-1,1,0,0,0,nil,nil,nil",
    "5/15 21:20:36.010  RANGE_DAMAGE,Player-1084-0A4BFB68,\"Ooteeny-TarrenMill\",0x512,0x0,Creature-0-4242-1841-14566-131436-0000E285EA,\"Chosen Blood Matron\",0xa48,0x0,75,\"Auto Shot\",0x1,Creature-0-4242-1841-14566-131436-0000E285EA,0000000000000000,1294007,1580808,0,0,5043,0,1,0,0,0,673.54,1254.75,1041,3.3024,71,5665,7357,-1,1,0,0,0,nil,nil,nil",
];

#[test]
fn parse_event_should_return_advanced_range_damage_event_given_advanced_range_damage_event() {
    for line in ADVANCED_RANGE_DAMAGE_EVENTS {
        let event = parse_advanced(line);

        assert_eq!(event.prefix.kind(), Prefix::Range, "{line}");
        assert!(event.prefix.range().is_some(), "{line}");
        assert!(event.suffix.damage().is_some(), "{line}");
    }
}

#[test]
fn parse_event_should_return_valid_range_event_given_advanced_range_damage_event() {
    let cases = [
        (
            "5/15 21:20:24.467  SPELL_DAMAGE,Player-1084-0A5F4542,\"Paltalin-TarrenMill\",0x10512,0x0,Creature-0-4242-1841-14566-131402-00026285EA,\"Underrot Tick\",0xa48,0x0,31935,\"Avenger's Shield\",0x2,Creature-0-4242-1841-14566-131402-00026285EA,0000000000000000,160809,197601,0,0,5043,0,1,0,0,0,666.57,1263.57,1041,3.8291,70,17069,8534,-1,2,0,0,0,1,nil,nil",
            31935,
            "Avenger's Shield",
            "0x2",
        ),
        (ADVANCED_RANGE_DAMAGE_EVENTS[4], 75, "Auto Shot", "0x1"),
    ];

    for (line, spell_id, spell_name, spell_school) in cases {
        let event = parse_advanced(line);

        let range = event.prefix.range().unwrap();
        assert_eq!(range.spell_id(), spell_id, "{line}");
        assert_eq!(range.spell_name(), spell_name, "{line}");
        assert_eq!(range.spell_school(), spell_school, "{line}");
    }
}

#[test]
fn parse_event_should_return_valid_damage_event_given_advanced_range_damage_event() {
    let cases: [(&str, ExpectedDamage); 2] = [
        (
            RAW_ADVANCED_RANGE_DAMAGE_EVENT,
            (7255, 5182, -1, 1, 0, 0, 0, true, false, false),
        ),
        (
            ADVANCED_RANGE_DAMAGE_EVENTS[4],
            (5665, 7357, -1, 1, 0, 0, 0, false, false, false),
        ),
    ];

    for (line, expected) in cases {
        let event = parse_advanced(line);

        assert_damage(line, &event, expected);
    }
}
