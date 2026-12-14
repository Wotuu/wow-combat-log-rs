use wow_combat_log::BracketedValue::{self, Int, List, String as Str};
use wow_combat_log::parse_bracketed_string;

fn l(values: Vec<BracketedValue<'static>>) -> BracketedValue<'static> {
    List(values)
}

#[test]
fn parse_bracketed_string_given_input_should_split_values_properly() {
    let cases: Vec<(&str, &str, Vec<BracketedValue>)> = vec![
        (
            "simple-numbers",
            "[(123,456),(789,101)]",
            vec![l(vec![Int(123), Int(456)]), l(vec![Int(789), Int(101)])],
        ),
        (
            "mixed-values",
            r#"[(123,"456 text"),(789,"101")]"#,
            vec![
                l(vec![Int(123), Str("456 text")]),
                l(vec![Int(789), Str("101")]),
            ],
        ),
        (
            "nested-arrays",
            r#"[[(1,2),(3,4)],[(5,[6,7]),"string"],999]"#,
            vec![
                l(vec![l(vec![Int(1), Int(2)]), l(vec![Int(3), Int(4)])]),
                l(vec![
                    l(vec![Int(5), l(vec![Int(6), Int(7)])]),
                    Str("string"),
                ]),
                Int(999),
            ],
        ),
        (
            "strings-with-commas",
            r#"[["string1",2],["nested, text",3]]"#,
            vec![
                l(vec![Str("string1"), Int(2)]),
                l(vec![Str("nested, text"), Int(3)]),
            ],
        ),
        ("empty-brackets", "[[],[]]", vec![l(vec![]), l(vec![])]),
        ("single-value", "[123]", vec![Int(123)]),
        (
            "deep-nesting",
            "[[[[123]]]]",
            vec![l(vec![l(vec![l(vec![Int(123)])])])],
        ),
        ("empty-input", "[]", vec![]),
        (
            "strings-with-spaces",
            r#"[["a string with spaces",123]]"#,
            vec![l(vec![Str("a string with spaces"), Int(123)])],
        ),
        (
            "numeric-and-non-numeric",
            r#"[(123,"abc"),("456",789)]"#,
            vec![l(vec![Int(123), Str("abc")]), l(vec![Str("456"), Int(789)])],
        ),
        (
            "without-brackets",
            "(0,0,0,0)",
            vec![Int(0), Int(0), Int(0), Int(0)],
        ),
        (
            "unquoted-strings",
            "[Player-1084-0A6C4CFA,462513,Player-1084-0A912E3E,166646,Player-1084-0AD6D1CD,21562,Player-1084-0A5FC4F3,1126,Player-1084-0A6C4CFA,432021,Player-1084-0A6C4CFA,461857,Player-1084-0A5F83A7,6673,Player-1084-0AF6E8C3,465,Player-1084-0A5F088F,1459,Player-1084-0A5F3C15,462854]",
            vec![
                Str("Player-1084-0A6C4CFA"),
                Int(462513),
                Str("Player-1084-0A912E3E"),
                Int(166646),
                Str("Player-1084-0AD6D1CD"),
                Int(21562),
                Str("Player-1084-0A5FC4F3"),
                Int(1126),
                Str("Player-1084-0A6C4CFA"),
                Int(432021),
                Str("Player-1084-0A6C4CFA"),
                Int(461857),
                Str("Player-1084-0A5F83A7"),
                Int(6673),
                Str("Player-1084-0AF6E8C3"),
                Int(465),
                Str("Player-1084-0A5F088F"),
                Int(1459),
                Str("Player-1084-0A5F3C15"),
                Int(462854),
            ],
        ),
    ];

    for (name, input, expected) in cases {
        assert_eq!(parse_bracketed_string(input), expected, "{name}");
    }
}

#[test]
fn parse_bracketed_string_given_a_number_beyond_i64_returns_i64_max() {
    // Act
    let result = parse_bracketed_string("[99999999999999999999,1]");

    // Assert
    assert_eq!(result, vec![Int(i64::MAX), Int(1)]);
}

#[test]
fn parse_bracketed_string_given_an_unclosed_nested_bracket_drops_its_last_byte() {
    // Act
    let result = parse_bracketed_string("[(1,23");

    // Assert
    assert_eq!(result, vec![l(vec![Int(1)])]);
}

#[test]
fn parse_bracketed_string_given_a_quoted_delimiter_inside_a_nested_list_ends_the_list_there() {
    let cases = [
        (
            "quoted bracket",
            r#"[["]",1]]"#,
            vec![l(vec![Str("")]), Str(",1]")],
        ),
        (
            "quoted parenthesis",
            r#"[("a)",1),2]"#,
            vec![l(vec![Str("a")]), Str(",1),2")],
        ),
    ];

    for (name, input, expected) in cases {
        assert_eq!(parse_bracketed_string(input), expected, "{name}");
    }
}
