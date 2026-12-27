use wow_combat_log::parse_combat_log_line;

#[test]
fn parse_combat_log_line_given_line_should_parse_correctly() {
    let cases: Vec<(&str, &str, Vec<&str>)> = vec![
        (
            "Basic Parsing",
            "10/18/2024 21:34:24.8572,COMBATANT_INFO,Player-1084-0AE6DF11,0,14644",
            vec![
                "10/18/2024 21:34:24.8572",
                "COMBATANT_INFO",
                "Player-1084-0AE6DF11",
                "0",
                "14644",
            ],
        ),
        (
            "Quoted Values",
            r#"10/18/2024 21:34:24.8572,"COMBATANT_INFO","Player,1084-0AE6DF11",0,14644"#,
            vec![
                "10/18/2024 21:34:24.8572",
                "COMBATANT_INFO",
                "Player,1084-0AE6DF11",
                "0",
                "14644",
            ],
        ),
        (
            "Nested Brackets",
            "[(123,456),(789,101)],[(112,223)]",
            vec!["[(123,456),(789,101)]", "[(112,223)]"],
        ),
        (
            "Combined Quotes and Brackets",
            r#""Data,1",[(123,"456,789"),(101,202)],"End""#,
            vec!["Data,1", r#"[(123,"456,789"),(101,202)]"#, "End"],
        ),
        (
            "Escaped Quotes",
            r#""Data with \"escaped\" quotes",123"#,
            vec![r#"Data with \"escaped\" quotes"#, "123"],
        ),
        (
            "Escaped Quote Followed By A Comma Stays In The Value",
            r#""Name \"Nick, The\" Last",123"#,
            vec![r#"Name \"Nick, The\" Last"#, "123"],
        ),
        (
            "Deeply Nested Brackets",
            "[[(1,2),(3,4)],[(5,[6,7])]],123",
            vec!["[[(1,2),(3,4)],[(5,[6,7])]]", "123"],
        ),
        ("Empty Line", "", vec![]),
        (
            "No Brackets or Quotes",
            "10/18/2024,COMBATANT_INFO,Player-1084-0AE6DF11",
            vec!["10/18/2024", "COMBATANT_INFO", "Player-1084-0AE6DF11"],
        ),
        (
            "Mixed Content and Large Input",
            r#"10/18/2024 21:34:24.8572,COMBATANT_INFO,[(123,456),(789,101)],"Player-1084-0AE6DF11",0,[("Nested,1"),("Nested,2")],14644"#,
            vec![
                "10/18/2024 21:34:24.8572",
                "COMBATANT_INFO",
                "[(123,456),(789,101)]",
                "Player-1084-0AE6DF11",
                "0",
                r#"[("Nested,1"),("Nested,2")]"#,
                "14644",
            ],
        ),
        (
            "Control Character At Start Of Line",
            r#""Player,1084",123"#,
            vec!["Player,1084", "123"],
        ),
        (
            "Consecutive Separators Produce Empty Values",
            "a,,b",
            vec!["a", "", "b"],
        ),
        (
            "Trailing Separator Drops The Empty Last Value",
            "a,b,",
            vec!["a", "b"],
        ),
        (
            "Whitespace Around Values Is Trimmed",
            " a , b ",
            vec!["a", "b"],
        ),
        (
            "Control Characters Inside Quotes Are Literal",
            r#""[unclosed",")",a"#,
            vec!["[unclosed", ")", "a"],
        ),
        (
            "Line Ending In A Long Unquoted Value",
            "a,Creature-0-4251-2662-13168-213892-00002FDE4F",
            vec!["a", "Creature-0-4251-2662-13168-213892-00002FDE4F"],
        ),
        (
            "Plain Values Between Separators Inside Quotes Stay In The Value",
            r#""a,b,c",d"#,
            vec!["a,b,c", "d"],
        ),
        (
            "Quote Opening A Value That Ends In A Backslash",
            r#"a,"b\,c""#,
            vec!["a", r"b\,c"],
        ),
        (
            "Escaped Quote Right After An Opening Quote",
            r#"a,"\"b",c"#,
            vec!["a", r#"\"b"#, "c"],
        ),
        ("Only A Separator", ",", vec![""]),
        (
            "Whitespace Only Last Value Is Kept As An Empty Value",
            "a, ",
            vec!["a", ""],
        ),
        ("Quoted Empty Last Value", r#"a,"""#, vec!["a", ""]),
        (
            "Quoted Names With Spaces, Brackets And Parentheses",
            r#"SPELL_DAMAGE,"Some Body-Realm-EU",0x511,"Bolt (Rank 1) [x]",-1.5,nil"#,
            vec![
                "SPELL_DAMAGE",
                "Some Body-Realm-EU",
                "0x511",
                "Bolt (Rank 1) [x]",
                "-1.5",
                "nil",
            ],
        ),
        (
            "Whitespace Inside Quotes Is Kept",
            r#"a," b ",c"#,
            vec!["a", " b ", "c"],
        ),
        (
            "Whitespace Around Quotes Is Trimmed",
            r#"a, "b" ,c"#,
            vec!["a", "b", "c"],
        ),
        (
            "Nul Bytes Around Values Are Trimmed",
            "a,\0b\0,c",
            vec!["a", "b", "c"],
        ),
        (
            "Newline After The Last Value Is Trimmed",
            "a,b\n",
            vec!["a", "b"],
        ),
        (
            "Quoted Empty Value Between Values",
            r#"a,"",b"#,
            vec!["a", "", "b"],
        ),
        (
            "Trailing Separator After A Quoted Value",
            r#"a,"b","#,
            vec!["a", "b"],
        ),
        (
            "Quotes Inside A Value Are Kept",
            r#"a,b"c"d,e"#,
            vec!["a", r#"b"c"d"#, "e"],
        ),
        (
            "Text After A Closing Quote Stays In The Value",
            r#"a,"b"c,d"#,
            vec!["a", r#"b"c"#, "d"],
        ),
        (
            "Parentheses In An Unquoted Value",
            "a,b(1,2),c",
            vec!["a", "b(1,2)", "c"],
        ),
        (
            "Nested Parentheses Outside Brackets",
            "((1,2),3),4",
            vec!["((1,2),3)", "4"],
        ),
        (
            "Brackets Inside Parentheses Outside Brackets",
            "a,(1,[2,3],4),b",
            vec!["a", "(1,[2,3],4)", "b"],
        ),
        (
            "Failing Test",
            "10/18/2024 21:34:24.8572,COMBATANT_INFO,[(102380,126443,1)],(0,0,0,0),[(211024,606,())]",
            vec![
                "10/18/2024 21:34:24.8572",
                "COMBATANT_INFO",
                "[(102380,126443,1)]",
                "(0,0,0,0)",
                "[(211024,606,())]",
            ],
        ),
    ];

    for (name, line, expected) in cases {
        assert_eq!(parse_combat_log_line(line), Ok(expected), "{name}");
    }
}

#[test]
fn parse_combat_log_line_given_invalid_line_should_throw_invalid_argument_exception() {
    let cases = [
        (
            "Malformed Input (Unbalanced Brackets)",
            "[(123,456),(789,101)",
            "Unbalanced brackets in string [(123,456),(789,101)",
        ),
        (
            "Malformed Input (Unclosed Parenthesis Outside Brackets)",
            "(123,456),(789,101",
            "Unbalanced brackets in string (123,456),(789,101",
        ),
        (
            "Malformed Input (Unbalanced Parenthesis)",
            "[(123,456),(789,101]",
            "Unbalanced parenthesis in string [(123,456),(789,101]",
        ),
        (
            "Malformed Input (Unbalanced Quotes)",
            r#""Data,123"#,
            r#"Unbalanced quotes in string "Data,123"#,
        ),
        (
            "Malformed Input (Unescaped Quote After An Escaped One)",
            r#"a,\"b",c"#,
            r#"Unbalanced quotes in string a,\"b",c"#,
        ),
        (
            "Malformed Input (Unbalanced Quote At The End Of A Value)",
            r#"a,b",c"#,
            r#"Unbalanced quotes in string a,b",c"#,
        ),
        (
            "Malformed Input (Quoted Value Ending In An Escaped Quote)",
            r#"a,"b\",c"#,
            r#"Unbalanced quotes in string a,"b\",c"#,
        ),
        (
            "Malformed Input (Line Ending In An Unbalanced Bracket)",
            "a,b]",
            "Unbalanced brackets in string a,b]",
        ),
    ];

    for (name, line, expected_message) in cases {
        let error = parse_combat_log_line(line).expect_err(name);

        assert_eq!(error.php_class(), "InvalidArgumentException", "{name}");
        assert!(
            error.to_string().contains(expected_message),
            "{name}: {error}"
        );
    }
}
