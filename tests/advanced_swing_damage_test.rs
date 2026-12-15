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

const ADVANCED_SWING_DAMAGE_EVENTS: [&str; 2] = [
    "5/15 21:26:51.719  SWING_DAMAGE,Player-1084-0A5F4542,\"Paltalin-TarrenMill\",0x10512,0x0,Creature-0-4242-1841-14566-133852-00036285EB,\"Living Rot\",0xa48,0x0,Player-1084-0A5F4542,0000000000000000,609800,640290,10680,2174,28198,4324,0,50000,50000,0,854.49,1031.35,1041,5.4011,410,7155,5111,-1,1,0,0,0,1,nil,nil",
    "5/15 21:26:50.766  SWING_DAMAGE,Pet-0-4242-1841-14566-165189-02039CE049,\"Devilsaur\",0x1112,0x0,Creature-0-4242-1841-14566-133852-00036285EB,\"Living Rot\",0xa48,0x0,Pet-0-4242-1841-14566-165189-02039CE049,Player-1084-0A4BFB68,313498,313498,6433,6433,9408,0,2,89,100,0,860.35,1026.99,1041,3.2503,418,1923,2748,-1,1,0,0,0,nil,nil,nil",
];

#[test]
fn parse_event_should_return_advanced_swing_damage_event_given_advanced_swing_damage_event() {
    for line in ADVANCED_SWING_DAMAGE_EVENTS {
        let event = parse_advanced(line);

        assert_eq!(event.prefix.kind(), Prefix::Swing, "{line}");
        assert!(event.suffix.damage().is_some(), "{line}");
    }
}

#[test]
fn parse_event_should_return_valid_swing_damage_event_given_advanced_swing_damage_event() {
    let cases: [(&str, ExpectedDamage); 2] = [
        (
            ADVANCED_SWING_DAMAGE_EVENTS[0],
            (7155, 5111, -1, 1, 0, 0, 0, true, false, false),
        ),
        (
            ADVANCED_SWING_DAMAGE_EVENTS[1],
            (1923, 2748, -1, 1, 0, 0, 0, false, false, false),
        ),
    ];

    for (line, expected) in cases {
        let event = parse_advanced(line);

        assert_damage(line, &event, expected);
    }
}
