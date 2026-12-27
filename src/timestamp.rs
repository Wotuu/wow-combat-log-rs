//! Finding a line's timestamp and parsing it the way PHP's `DateTime::createFromFormat()` does
//! with the formats in [`DATE_FORMATS`].

use std::time::{SystemTime, UNIX_EPOCH};

/// The formats [`Timestamp::parse`] accepts. At most one of them ever matches a timestamp: the 1-3
/// digit `v` milliseconds are read greedily and the digits after them must equal the format's tail
/// exactly.
pub const DATE_FORMATS: [&str; 30] = [
    "m/d H:i:s.v",
    "m/d/Y H:i:s.v-1",
    "m/d/Y H:i:s.v-2",
    "m/d/Y H:i:s.v-3",
    "m/d/Y H:i:s.v-4",
    "m/d/Y H:i:s.v-5",
    "m/d/Y H:i:s.v-6",
    "m/d/Y H:i:s.v-7",
    "m/d/Y H:i:s.v-8",
    "m/d/Y H:i:s.v-9",
    "m/d/Y H:i:s.v-10",
    "m/d/Y H:i:s.v-11",
    "m/d/Y H:i:s.v-12",
    "m/d/Y H:i:s.v-13",
    "m/d/Y H:i:s.v-14",
    "m/d/Y H:i:s.v0",
    "m/d/Y H:i:s.v1",
    "m/d/Y H:i:s.v2",
    "m/d/Y H:i:s.v3",
    "m/d/Y H:i:s.v4",
    "m/d/Y H:i:s.v5",
    "m/d/Y H:i:s.v6",
    "m/d/Y H:i:s.v7",
    "m/d/Y H:i:s.v8",
    "m/d/Y H:i:s.v9",
    "m/d/Y H:i:s.v10",
    "m/d/Y H:i:s.v11",
    "m/d/Y H:i:s.v12",
    "m/d/Y H:i:s.v13",
    "m/d/Y H:i:s.v14",
];

/// A line's timestamp, in UTC wall-clock time. Out-of-range fields carry over the way PHP's
/// `DateTime` does: `2/30/2024` is March 1st, an hour of `24` is midnight the next day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timestamp<'a> {
    raw: &'a str,
    has_year: bool,
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    millisecond: u32,
}

impl<'a> Timestamp<'a> {
    /// Parses a timestamp in any of [`DATE_FORMATS`]. One without a year gets the current year
    /// (UTC). `None` when no format matches.
    pub fn parse(raw: &'a str) -> Option<Self> {
        let (fields, end) = read_timestamp(raw.as_bytes())?;

        (end == raw.len()).then(|| Self::from_fields(raw, fields))
    }

    /// [`split_line`] and [`Timestamp::parse`] at once, for a line that starts with a timestamp
    /// that parses. `None` for any other line, whatever those two make of it.
    pub(crate) fn split_from_line(line: &'a str) -> Option<(Self, &'a str)> {
        let bytes = line.as_bytes();
        let (fields, end) = read_timestamp(bytes)?;
        if !is_event_data_at(bytes, end) {
            return None;
        }

        Some((
            Self::from_fields(&line[..end], fields),
            event_data(line, end),
        ))
    }

    fn from_fields(raw: &'a str, fields: Fields) -> Self {
        let has_year = fields.year.is_some();
        let year = fields.year.unwrap_or_else(current_year);

        // Every month has 28 days, so nothing carries over
        if (1..=12).contains(&fields.month)
            && (1..=28).contains(&fields.day)
            && fields.hour < 24
            && fields.minute < 60
            && fields.second < 60
        {
            return Timestamp {
                raw,
                has_year,
                year,
                month: fields.month,
                day: fields.day,
                hour: fields.hour,
                minute: fields.minute,
                second: fields.second,
                millisecond: fields.millisecond,
            };
        }

        Self::carried_over(raw, has_year, year, fields)
    }

    fn carried_over(raw: &'a str, has_year: bool, year: i64, fields: Fields) -> Self {
        let seconds = i64::from(fields.hour) * 3600
            + i64::from(fields.minute) * 60
            + i64::from(fields.second);
        let month_index = i64::from(fields.month) - 1;
        let year = year + month_index.div_euclid(12);
        let month = month_index.rem_euclid(12) as u32 + 1;
        let days = days_from_civil(year, month, 1) + i64::from(fields.day) - 1 + seconds / 86_400;
        let (year, month, day) = civil_from_days(days);
        let seconds = seconds % 86_400;

        Timestamp {
            raw,
            has_year,
            year,
            month,
            day,
            hour: (seconds / 3600) as u32,
            minute: (seconds / 60 % 60) as u32,
            second: (seconds % 60) as u32,
            millisecond: fields.millisecond,
        }
    }

    /// The timestamp exactly as it appears in the line.
    pub fn raw(&self) -> &'a str {
        self.raw
    }

    /// Whether the line wrote a year. When it did not, [`Timestamp::year`] is the year the line
    /// was parsed in.
    pub fn has_year(&self) -> bool {
        self.has_year
    }

    pub fn year(&self) -> i64 {
        self.year
    }

    pub fn month(&self) -> u32 {
        self.month
    }

    pub fn day(&self) -> u32 {
        self.day
    }

    pub fn hour(&self) -> u32 {
        self.hour
    }

    pub fn minute(&self) -> u32 {
        self.minute
    }

    pub fn second(&self) -> u32 {
        self.second
    }

    pub fn millisecond(&self) -> u32 {
        self.millisecond
    }
}

/// The fields a format read, before out-of-range values carry over.
#[derive(Debug, Default)]
struct Fields {
    year: Option<i64>,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    millisecond: u32,
}

/// Up to `max_digits` digits; at least one is required.
fn read_number(bytes: &[u8], position: &mut usize, max_digits: usize) -> Option<(u32, usize)> {
    let start = *position;
    while *position < bytes.len()
        && *position - start < max_digits
        && bytes[*position].is_ascii_digit()
    {
        *position += 1;
    }

    let digits = &bytes[start..*position];
    if digits.is_empty() {
        return None;
    }

    let value = digits
        .iter()
        .fold(0, |value, &digit| value * 10 + u32::from(digit - b'0'));

    Some((value, digits.len()))
}

/// Exactly two digits.
fn read_two_digits(bytes: &[u8], position: &mut usize) -> Option<u32> {
    match read_number(bytes, position, 2)? {
        (value, 2) => Some(value),
        _ => None,
    }
}

fn read_literal(bytes: &[u8], position: &mut usize, literal: u8) -> Option<()> {
    (bytes.get(*position) == Some(&literal)).then(|| *position += 1)
}

/// The fields of the timestamp `bytes` start with, in any of [`DATE_FORMATS`], and where it ends.
/// Those formats differ only in the year, and in the time zone that follows the milliseconds when
/// there is a year.
///
/// This does not read the list: a format added there has to be added here too.
fn read_timestamp(bytes: &[u8]) -> Option<(Fields, usize)> {
    let position = &mut 0;

    let month = read_number(bytes, position, 2)?.0;
    read_literal(bytes, position, b'/')?;
    let day = read_number(bytes, position, 2)?.0;
    let year = match read_literal(bytes, position, b'/') {
        Some(()) => Some(i64::from(read_number(bytes, position, 4)?.0)),
        None => None,
    };
    read_literal(bytes, position, b' ')?;
    let hour = read_number(bytes, position, 2)?.0;
    read_literal(bytes, position, b':')?;
    let minute = read_two_digits(bytes, position)?;
    read_literal(bytes, position, b':')?;
    let second = read_two_digits(bytes, position)?;
    read_literal(bytes, position, b'.')?;
    let (fraction, digits) = read_number(bytes, position, 3)?;

    if year.is_some() {
        // -14 to -1 and 0 to 14, without leading zeros
        let is_negative = read_literal(bytes, position, b'-').is_some();
        let hours = &bytes[*position..*position + digit_run(bytes, *position)];
        match hours {
            [b'1'..=b'9'] | [b'1', b'0'..=b'4'] => {}
            b"0" if !is_negative => {}
            _ => return None,
        }
        *position += hours.len();
    }

    let fields = Fields {
        year,
        month,
        day,
        hour,
        minute,
        second,
        millisecond: fraction * 10u32.pow(3 - digits as u32),
    };

    Some((fields, *position))
}

/// Whether `DateTime::createFromFormat($format, $timestamp)` succeeds for `format` and
/// `timestamp`.
pub fn matches_date_format(format: &str, timestamp: &str) -> bool {
    parse_with_format(format, timestamp).is_some()
}

/// `DateTime::createFromFormat()` for the specifiers [`DATE_FORMATS`] use: `m`, `d`, `H` (1-2
/// digits), `Y` (1-4 digits), `i`, `s` (exactly 2 digits), `v` (1-3 digits, scaled to
/// milliseconds) and literal characters. The whole input must be consumed.
fn parse_with_format(format: &str, timestamp: &str) -> Option<Fields> {
    let bytes = timestamp.as_bytes();
    let mut position = 0;
    let mut fields = Fields::default();

    for &specifier in format.as_bytes() {
        if position >= bytes.len() {
            return None;
        }

        match specifier {
            b'm' => fields.month = read_number(bytes, &mut position, 2)?.0,
            b'd' => fields.day = read_number(bytes, &mut position, 2)?.0,
            b'Y' => fields.year = Some(i64::from(read_number(bytes, &mut position, 4)?.0)),
            b'H' => fields.hour = read_number(bytes, &mut position, 2)?.0,
            b'i' | b's' => {
                let (value, digits) = read_number(bytes, &mut position, 2)?;
                if digits != 2 {
                    return None;
                }
                if specifier == b'i' {
                    fields.minute = value;
                } else {
                    fields.second = value;
                }
            }
            b'v' => {
                let (value, digits) = read_number(bytes, &mut position, 3)?;
                fields.millisecond = value * 10u32.pow(3 - digits as u32);
            }
            literal => {
                if bytes[position] != literal {
                    return None;
                }
                position += 1;
            }
        }
    }

    (position == bytes.len()).then_some(fields)
}

fn current_year() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64);

    civil_from_days(seconds.div_euclid(86_400)).0
}

/// Days since 1970-01-01 of a proleptic Gregorian date.
fn days_from_civil(year: i64, month: u32, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468 + day - 1
}

/// The proleptic Gregorian date of a number of days since 1970-01-01.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    (year, month, day)
}

/// Finds the timestamp and the event data in a raw line, as PHP's
/// `preg_match('/(\d*\/\d*(?:\/\d*)? \d*:\d*:\d*.\d*(?:-\d*)?)\s\s(.+)/', ...)`: the pattern
/// is unanchored, `.` is any byte but `\n`, and the event data runs up to the first `\n`.
pub fn split_line(line: &str) -> Option<(&str, &str)> {
    let bytes = line.as_bytes();
    if !bytes.contains(&b'/') {
        return None;
    }

    (0..bytes.len()).find_map(|start| {
        let end = match_timestamp(bytes, start)?;

        Some((&line[start..end], event_data(line, end)))
    })
}

/// `\s\s.+` at `timestamp_end`.
fn is_event_data_at(bytes: &[u8], timestamp_end: usize) -> bool {
    match bytes.get(timestamp_end..) {
        Some([first, second, data, ..]) => {
            is_pcre_space(*first) && is_pcre_space(*second) && *data != b'\n'
        }
        _ => false,
    }
}

/// The event data after the two spaces at `timestamp_end`, up to the first `\n`.
fn event_data(line: &str, timestamp_end: usize) -> &str {
    let data = &line[timestamp_end + 2..];

    data.find('\n').map_or(data, |end| &data[..end])
}

fn digit_run(bytes: &[u8], position: usize) -> usize {
    bytes[position.min(bytes.len())..]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count()
}

/// PCRE's `\s` without the UTF/UCP flags.
fn is_pcre_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\x0B' | b'\x0C' | b'\r')
}

/// The end of the timestamp group when the pattern matches at `start`, with the backtracking
/// order of PCRE. A greedy `\d*` followed by a non-digit literal can only match its longest run,
/// so only the seconds, which the any-byte `.` follows, need backtracking.
fn match_timestamp(bytes: &[u8], start: usize) -> Option<usize> {
    let literal = |position: usize, expected: u8| bytes.get(position) == Some(&expected);

    let mut position = start + digit_run(bytes, start);
    if !literal(position, b'/') {
        return None;
    }
    position += 1;
    position += digit_run(bytes, position);
    if literal(position, b'/') && literal(position + 1 + digit_run(bytes, position + 1), b' ') {
        position += 1;
        position += digit_run(bytes, position);
    }
    if !literal(position, b' ') {
        return None;
    }
    position += 1;
    position += digit_run(bytes, position);
    if !literal(position, b':') {
        return None;
    }
    position += 1;
    position += digit_run(bytes, position);
    if !literal(position, b':') {
        return None;
    }
    position += 1;

    let seconds_run = digit_run(bytes, position);
    (0..=seconds_run)
        .rev()
        .find_map(|seconds| match_after_seconds(bytes, position + seconds))
}

/// `.\d*(?:-\d*)?\s\s.+` from `position`; the end of the timestamp group.
fn match_after_seconds(bytes: &[u8], position: usize) -> Option<usize> {
    if position >= bytes.len() || bytes[position] == b'\n' {
        return None;
    }
    let mut end = position + 1;
    end += digit_run(bytes, end);
    if bytes.get(end) == Some(&b'-') {
        let with_offset = end + 1 + digit_run(bytes, end + 1);
        if is_event_data_at(bytes, with_offset) {
            return Some(with_offset);
        }
    }

    is_event_data_at(bytes, end).then_some(end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::with_one_change;

    /// What [`Timestamp::parse`] has to return: the fields of the first of [`DATE_FORMATS`] that
    /// matches, read specifier by specifier, carried over whether they need it or not.
    fn parse_with_the_first_format(raw: &str) -> Option<Timestamp<'_>> {
        let fields = DATE_FORMATS
            .iter()
            .find_map(|format| parse_with_format(format, raw))?;
        let year = fields.year.unwrap_or_else(current_year);

        Some(Timestamp::carried_over(
            raw,
            fields.year.is_some(),
            year,
            fields,
        ))
    }

    /// Asserts it and returns whether `raw` is a timestamp.
    fn assert_parsed_the_same(raw: &str) -> bool {
        let expected = parse_with_the_first_format(raw);
        assert_eq!(Timestamp::parse(raw), expected, "{raw:?}");

        expected.is_some()
    }

    /// Asserts that [`Timestamp::split_from_line`] returns what [`split_line`] and the date formats
    /// make of `line`, or nothing, and returns whether it returned something.
    fn assert_split_the_same(line: &str) -> bool {
        let split = Timestamp::split_from_line(line);
        if split.is_some() {
            let expected = split_line(line).and_then(|(timestamp, event_data)| {
                Some((parse_with_the_first_format(timestamp)?, event_data))
            });
            assert_eq!(split, expected, "{line:?}");
        }

        split.is_some()
    }

    #[test]
    fn parse_given_any_time_zone_parses_it_exactly_when_a_date_format_has_it() {
        let mut parsed = 0;
        for date in ["12/7", "1/1/2026", "12/31/6"] {
            for fraction in ["", "1", "12", "123"] {
                for sign in ["", "-", "+", "--", " "] {
                    for hours in 0..=200 {
                        for hours in ["".to_string(), format!("{hours}"), format!("0{hours}")] {
                            let raw = format!("{date} 1:02:03.{fraction}{sign}{hours}");
                            parsed += usize::from(assert_parsed_the_same(&raw));
                        }
                    }
                }
            }
        }

        assert!(parsed > 100, "{parsed}");
    }

    #[test]
    fn parse_given_a_timestamp_with_one_or_two_changes_parses_it_like_the_date_formats() {
        let mut parsed = 0;
        let mut rejected = 0;
        for raw in [
            "3/25/2026 10:36:28.9051",
            "12/31/2026 23:59:59.123-14",
            "1/2/2026 1:02:03.45-1",
            "5/15 21:20:10.941",
        ] {
            for (index, changed) in with_one_change(raw).enumerate() {
                let is_parsed = assert_parsed_the_same(&changed);
                parsed += usize::from(is_parsed);
                rejected += usize::from(!is_parsed);

                if index % 7 == 0 {
                    for changed in with_one_change(&changed) {
                        assert_parsed_the_same(&changed);
                    }
                }
            }
        }

        assert!(parsed > 100, "{parsed}");
        assert!(rejected > 100, "{rejected}");
    }

    #[test]
    fn parse_given_any_field_values_carries_them_over() {
        for year in [0, 1, 4, 99, 100, 400, 1900, 2000, 2024, 2026, 9999] {
            for month in 0..=99 {
                for day in 0..=99 {
                    assert!(assert_parsed_the_same(&format!(
                        "{month}/{day}/{year} 23:59:59.1231"
                    )));
                }
            }
        }

        for time in 0..1_000_000 {
            let (hour, minute, second) = (time / 10_000, time / 100 % 100, time % 100);
            if [0, 1, 23, 24, 25, 48, 99].contains(&hour) {
                assert!(assert_parsed_the_same(&format!(
                    "2/28/2026 {hour}:{minute:02}:{second:02}.1231"
                )));
            }
        }
    }

    #[test]
    fn split_from_line_given_a_line_with_one_or_two_changes_splits_it_like_split_line() {
        let mut split = 0;
        for line in [
            "3/25/2026 10:36:28.9051  ZONE_CHANGE,1\r\nX",
            "7/19/2026 19:31:59.774-6  X",
            "1/2/2026 1:02:03.45-14 \tX",
            "5/15 21:20:10.941  X",
        ] {
            assert!(assert_split_the_same(line), "{line:?}");
            for (index, changed) in with_one_change(line).enumerate() {
                split += usize::from(assert_split_the_same(&changed));

                if index % 7 == 0 {
                    for changed in with_one_change(&changed) {
                        assert_split_the_same(&changed);
                    }
                }
            }
        }

        assert!(split > 100, "{split}");
    }
}
