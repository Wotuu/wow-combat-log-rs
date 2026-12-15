use wow_combat_log::{Prefix, PrefixData};

#[test]
fn get_spell_school_mask_given_a_logged_school_returns_the_mask() {
    let cases = [
        ("hex physical", "0x1", 1),
        ("hex holy", "0x2", 2),
        ("hex shadow", "0x20", 32),
        ("hex arcane", "0x40", 64),
        ("hex uppercase", "0X20", 32),
        ("hex multi school", "0x7c", 124),
        ("hex uppercase digits", "0x7C", 124),
        ("hex none", "0x0", 0),
        ("decimal", "32", 32),
        ("decimal zero", "0", 0),
        ("nil", "nil", 0),
    ];

    for (name, logged_school, expected_mask) in cases {
        let range =
            PrefixData::from_parameters(Prefix::Range, &["12345", "Test Spell", logged_school])
                .unwrap();

        let mask = range.range().unwrap().spell_school_mask();

        assert_eq!(mask, expected_mask, "{name}");
    }
}
