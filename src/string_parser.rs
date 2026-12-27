//! Splits a raw line into its comma-separated parameters, and parses bracketed parameters.

use crate::error::Error;
use crate::scan::for_each_position;

/// PHP's `trim()` with its default character list.
pub(crate) fn php_trim(value: &str) -> &str {
    value.trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '\0' | '\x0B'))
}

/// `field` trimmed of whitespace and then of surrounding double quotes.
#[inline(always)]
fn trim_field(field: &str) -> &str {
    // Every byte that is trimmed is a double quote or below
    let is_kept = |byte: u8| byte > b'"';
    match *field.as_bytes() {
        [first, .., last] if is_kept(first) && is_kept(last) => field,
        [only] if is_kept(only) => field,
        [b'"', first, .., last, b'"'] if first != b'"' && last != b'"' => {
            &field[1..field.len() - 1]
        }
        _ => php_trim(field).trim_matches('"'),
    }
}

/// PHP's `ctype_space()` for a single byte.
fn is_php_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\x0B' | b'\x0C')
}

/// Room for the fields of every event but `COMBATANT_INFO`, so a line allocates once.
const FIELD_CAPACITY: usize = 48;

/// Splits a line on the commas outside quotes, brackets and parentheses. Values are trimmed of
/// whitespace and then of surrounding double quotes; an empty last value is dropped.
pub fn parse_combat_log_line(line: &str) -> Result<Vec<&str>, Error> {
    let bytes = line.as_bytes();
    let mut result = Vec::with_capacity(FIELD_CAPACITY);
    let mut field_start = 0;
    let mut bracket_level: i64 = 0;
    let mut parenthesis_level: i64 = 0;
    let mut in_quotes = false;
    let mut added_pretend_bracket = false;

    for_each_position(bytes, *b",\"[]()", |index| match bytes[index] {
        b',' => {
            if bracket_level == 0 && !in_quotes {
                result.push(trim_field(&line[field_start..index]));
                field_start = index + 1;
            }
        }
        b'"' => {
            if index == 0 || bytes[index - 1] != b'\\' {
                in_quotes = !in_quotes;
            }
        }
        _ if in_quotes => {}
        b'[' => bracket_level += 1,
        b']' => bracket_level -= 1,
        b'(' => {
            parenthesis_level += 1;
            // `...],(0,0,0,0),[...` at the root: pretend the parentheses are a bracket
            if parenthesis_level == 1 && bracket_level == 0 && !added_pretend_bracket {
                bracket_level += 1;
                added_pretend_bracket = true;
            }
        }
        _ => {
            parenthesis_level -= 1;
            if parenthesis_level == 0 && bracket_level == 1 && added_pretend_bracket {
                bracket_level -= 1;
                added_pretend_bracket = false;
            }
        }
    });

    if in_quotes {
        return Err(Error::UnbalancedQuotes(line.to_string()));
    }

    if bracket_level != 0 {
        return Err(Error::UnbalancedBrackets(line.to_string()));
    }

    if parenthesis_level != 0 {
        return Err(Error::UnbalancedParenthesis(line.to_string()));
    }

    let last = &line[field_start..];
    if !last.is_empty() {
        result.push(trim_field(last));
    }

    Ok(result)
}

/// A value inside a bracketed parameter such as `[(123,456),(789,101)]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BracketedValue<'a> {
    Int(i64),
    String(&'a str),
    List(Vec<BracketedValue<'a>>),
}

/// Parses a bracketed parameter into nested lists of integers and strings. Both `[...]` and
/// `(...)` become lists; a quoted string keeps its commas; an unquoted value runs up to the next
/// comma.
pub fn parse_bracketed_string(input: &str) -> Vec<BracketedValue<'_>> {
    let mut input = php_trim(input);

    if input == "[]" {
        return Vec::new();
    }

    let mut had_brackets = false;
    if input.starts_with('[') && input.ends_with(']') {
        input = &input[1..input.len() - 1];
        had_brackets = true;
    }

    let mut parsed = parse_content(input);

    if !had_brackets && matches!(parsed.first(), Some(BracketedValue::List(_))) {
        let Some(BracketedValue::List(first)) = parsed.drain(..1).next() else {
            unreachable!()
        };

        return first;
    }

    parsed
}

fn parse_content(content: &str) -> Vec<BracketedValue<'_>> {
    let bytes = content.as_bytes();
    let mut result = Vec::new();
    let mut index = 0;

    while index < bytes.len() {
        let byte = bytes[index];

        if is_php_space(byte) {
            index += 1;
        } else if byte == b'[' {
            let nested = extract_enclosed_content(content, &mut index, b'[', b']');
            result.push(BracketedValue::List(parse_content(nested)));
        } else if byte == b'"' {
            result.push(BracketedValue::String(extract_string(
                content, &mut index, true,
            )));
        } else if byte.is_ascii_digit() {
            result.push(BracketedValue::Int(extract_number(content, &mut index)));
        } else if byte == b'(' {
            let tuple = extract_enclosed_content(content, &mut index, b'(', b')');
            result.push(BracketedValue::List(parse_content(tuple)));
        } else if byte == b',' {
            index += 1;
        } else {
            result.push(BracketedValue::String(extract_string(
                content, &mut index, false,
            )));
        }
    }

    result
}

/// The content up to the matching `close`. Unclosed, it runs to the end of `content` minus its
/// last byte, as PHP's `substr()` with the same arguments does.
fn extract_enclosed_content<'a>(
    content: &'a str,
    index: &mut usize,
    open: u8,
    close: u8,
) -> &'a str {
    let bytes = content.as_bytes();
    let mut depth = 1;
    *index += 1;
    let start = *index;

    while depth > 0 && *index < bytes.len() {
        if bytes[*index] == open {
            depth += 1;
        } else if bytes[*index] == close {
            depth -= 1;
        }
        *index += 1;
    }

    let mut end = if *index > start { *index - 1 } else { start };
    while !content.is_char_boundary(end) {
        end -= 1;
    }

    &content[start..end]
}

fn extract_string<'a>(content: &'a str, index: &mut usize, is_wrapped_in_quotes: bool) -> &'a str {
    let bytes = content.as_bytes();
    if is_wrapped_in_quotes {
        *index += 1;
    }
    let start = *index;
    let end_character = if is_wrapped_in_quotes { b'"' } else { b',' };

    while *index < bytes.len() && bytes[*index] != end_character {
        *index += 1;
    }
    let value = &content[start..*index];
    if is_wrapped_in_quotes {
        *index += 1;
    }

    value
}

/// PHP's `(int)` cast of a run of digits, which saturates at `i64::MAX`.
fn extract_number(content: &str, index: &mut usize) -> i64 {
    let bytes = content.as_bytes();
    let start = *index;
    while *index < bytes.len() && bytes[*index].is_ascii_digit() {
        *index += 1;
    }

    content[start..*index].parse().unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::{all_strings, random_strings};

    /// The only bytes that change the quote/bracket state [`split_field_by_field`] tracks. A field
    /// without any of them leaves that state untouched.
    fn is_control_character(byte: u8) -> bool {
        matches!(byte, b'"' | b'[' | b']' | b'(' | b')')
    }

    /// What [`parse_combat_log_line`] has to return, found the way the PHP package does: one
    /// comma-separated field at a time, joining fields while a quote or a bracket is open.
    fn split_field_by_field(line: &str) -> Result<Vec<&str>, Error> {
        let bytes = line.as_bytes();
        let mut result = Vec::new();
        let mut current: Option<(usize, usize)> = None;
        let mut bracket_level: i64 = 0;
        let mut parenthesis_level: i64 = 0;
        let mut in_quotes = false;
        let mut added_pretend_bracket = false;

        let mut field_start = 0;
        loop {
            let separator = bytes[field_start..]
                .iter()
                .position(|&byte| byte == b',')
                .map(|offset| field_start + offset);
            let is_last = separator.is_none();
            let field_end = separator.unwrap_or(bytes.len());
            let field = &bytes[field_start..field_end];

            if bracket_level == 0
                && !in_quotes
                && !is_last
                && !field.iter().any(|&byte| is_control_character(byte))
            {
                result.push(php_trim(&line[field_start..field_end]));
                field_start = field_end + 1;

                continue;
            }

            let start = current.map_or(field_start, |(start, _)| start);
            current = Some((start, field_end));

            for (index, &byte) in field.iter().enumerate() {
                if !is_control_character(byte) {
                    continue;
                }

                if byte == b'"' {
                    if index == 0 || field[index - 1] != b'\\' {
                        in_quotes = !in_quotes;
                    }
                } else if in_quotes {
                    continue;
                } else if byte == b'[' {
                    bracket_level += 1;
                } else if byte == b']' {
                    bracket_level -= 1;
                } else if byte == b'(' {
                    parenthesis_level += 1;
                    // `...],(0,0,0,0),[...` at the root: pretend the parentheses are a bracket
                    if parenthesis_level == 1 && bracket_level == 0 && !added_pretend_bracket {
                        bracket_level += 1;
                        added_pretend_bracket = true;
                    }
                } else {
                    parenthesis_level -= 1;
                    if parenthesis_level == 0 && bracket_level == 1 && added_pretend_bracket {
                        bracket_level -= 1;
                        added_pretend_bracket = false;
                    }
                }
            }

            if is_last {
                break;
            }

            if bracket_level == 0 && !in_quotes {
                result.push(php_trim(&line[start..field_end]).trim_matches('"'));
                current = None;
            }

            field_start = field_end + 1;
        }

        if in_quotes {
            return Err(Error::UnbalancedQuotes(line.to_string()));
        }

        if bracket_level != 0 {
            return Err(Error::UnbalancedBrackets(line.to_string()));
        }

        if parenthesis_level != 0 {
            return Err(Error::UnbalancedParenthesis(line.to_string()));
        }

        if let Some((start, end)) = current {
            let current = &line[start..end];
            if !current.is_empty() {
                result.push(php_trim(current).trim_matches('"'));
            }
        }

        Ok(result)
    }

    #[test]
    fn trim_field_given_any_ends_trims_whitespace_and_then_quotes() {
        let ends = all_strings(
            &["\"", " ", "\t", "\0", "\x0B", "\x0C", "!", "#", "a", "é"],
            2,
        );
        for start in &ends {
            for end in &ends {
                for middle in ["", "b", " ", "\"", "b c"] {
                    let field = format!("{start}{middle}{end}");

                    assert_eq!(
                        trim_field(&field),
                        php_trim(&field).trim_matches('"'),
                        "{field:?}"
                    );
                }
            }
        }
    }

    fn assert_split_the_same(line: &str) {
        assert_eq!(
            parse_combat_log_line(line),
            split_field_by_field(line),
            "{line:?}"
        );
    }

    #[test]
    fn parse_combat_log_line_given_every_short_line_splits_it_field_by_field() {
        let pieces = [",", "\"", "[", "]", "(", ")", "\\", " ", "a", "é"];
        for line in all_strings(&pieces, 5) {
            assert_split_the_same(&line);
        }
    }

    #[test]
    fn parse_combat_log_line_given_generated_lines_splits_them_field_by_field() {
        // Balanced pieces, so that long lines are split and not all rejected
        let balanced = [
            ",",
            ",",
            ",",
            "123",
            "-4.5",
            "0x511",
            "nil",
            " ",
            "\t",
            "\0",
            "\x0C",
            "\r",
            "é",
            "\"Some Name-Realm\"",
            "\"a, b\"",
            "\"[(\"",
            "\"say \\\"hi\\\"\"",
            "\"\"",
            "[]",
            "[(1,2),(3,4)]",
            "(0,0,0,0)",
            "((1),2)",
            "[1,(2,\"3]\")]",
            " \"padded\" ",
        ];
        let mut split = 0;
        for line in random_strings(&balanced, 60, 50_000) {
            assert_split_the_same(&line);
            split += usize::from(parse_combat_log_line(&line).is_ok_and(|fields| fields.len() > 1));
        }
        assert!(split > 30_000, "{split}");

        let anything = [
            ",", ",", "\"", "[", "]", "(", ")", "\\", " ", "ab", "é", "\0", "12345678",
        ];
        let mut rejected = 0;
        for line in random_strings(&anything, 60, 50_000) {
            assert_split_the_same(&line);
            rejected += usize::from(parse_combat_log_line(&line).is_err());
        }
        assert!(rejected > 30_000, "{rejected}");
    }
}
