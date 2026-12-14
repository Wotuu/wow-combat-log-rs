//! Finding a line's timestamp and parsing it the way PHP's `DateTime::createFromFormat()` does
//! with the formats in [`DATE_FORMATS`].

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tried in order by [`Timestamp::parse`]; the first match wins. With these entries at most one
/// format ever matches a timestamp: the 1-3 digit `v` milliseconds are read greedily and the
/// digits after them must equal the format's tail exactly.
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

/// The index into [`DATE_FORMATS`] that matched last, tried first next time. `usize::MAX` for
/// none.
static PREVIOUS_DATE_FORMAT: AtomicUsize = AtomicUsize::new(usize::MAX);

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
    /// Parses a timestamp with the first of [`DATE_FORMATS`] that matches it. A timestamp without
    /// a year gets the current year (UTC). `None` when no format matches.
    pub fn parse(raw: &'a str) -> Option<Self> {
        let previous = PREVIOUS_DATE_FORMAT.load(Ordering::Relaxed);
        if let Some(format) = DATE_FORMATS.get(previous)
            && let Some(fields) = parse_with_format(format, raw)
        {
            return Some(Self::from_fields(raw, fields));
        }

        for (index, format) in DATE_FORMATS.iter().enumerate() {
            if index == previous {
                continue;
            }

            if let Some(fields) = parse_with_format(format, raw) {
                PREVIOUS_DATE_FORMAT.store(index, Ordering::Relaxed);

                return Some(Self::from_fields(raw, fields));
            }
        }

        None
    }

    fn from_fields(raw: &'a str, fields: Fields) -> Self {
        let has_year = fields.year.is_some();
        let year = fields.year.unwrap_or_else(current_year);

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
        let data_start = end + 2;
        let data_end = bytes[data_start..]
            .iter()
            .position(|&byte| byte == b'\n')
            .map_or(bytes.len(), |offset| data_start + offset);

        Some((&line[start..end], &line[data_start..data_end]))
    })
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
    let tail_matches = |end: usize| {
        end + 2 < bytes.len()
            && is_pcre_space(bytes[end])
            && is_pcre_space(bytes[end + 1])
            && bytes[end + 2] != b'\n'
    };

    if position >= bytes.len() || bytes[position] == b'\n' {
        return None;
    }
    let mut end = position + 1;
    end += digit_run(bytes, end);
    if bytes.get(end) == Some(&b'-') {
        let with_offset = end + 1 + digit_run(bytes, end + 1);
        if tail_matches(with_offset) {
            return Some(with_offset);
        }
    }

    tail_matches(end).then_some(end)
}
