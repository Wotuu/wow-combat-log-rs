//! What PHP does with the string parameters of a line when the PHP package assigns them to typed
//! properties, casts them or does arithmetic on them (coercive typing mode, PHP 8.4, 64-bit).

use crate::error::Error;

/// A number PHP read from a string, or the result of PHP arithmetic on numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Number {
    Int(i64),
    Float(f64),
}

impl Number {
    pub(crate) fn as_float(self) -> f64 {
        match self {
            Number::Int(integer) => integer as f64,
            Number::Float(float) => float,
        }
    }

    /// PHP's `+`: an integer overflow continues as a float.
    pub(crate) fn add(self, other: Number) -> Number {
        match (self, other) {
            (Number::Int(left), Number::Int(right)) => left
                .checked_add(right)
                .map_or(Number::Float(left as f64 + right as f64), Number::Int),
            _ => Number::Float(self.as_float() + other.as_float()),
        }
    }

    /// PHP's `*` by an integer: an integer overflow continues as a float.
    pub(crate) fn multiply(self, factor: i64) -> Number {
        match self {
            Number::Int(integer) => integer
                .checked_mul(factor)
                .map_or(Number::Float(integer as f64 * factor as f64), Number::Int),
            Number::Float(float) => Number::Float(float * factor as f64),
        }
    }

    /// PHP's `/`: an integer when both are integers and the division is exact.
    pub(crate) fn divide(self, divisor: i64) -> Result<Number, Error> {
        if divisor == 0 {
            return Err(Error::DivisionByZero);
        }

        Ok(match self {
            Number::Int(integer) if integer.checked_rem(divisor) == Some(0) => {
                Number::Int(integer / divisor)
            }
            _ => Number::Float(self.as_float() / divisor as f64),
        })
    }

    /// The `int` a function declared to return `int` returns for this number, or `None` where PHP
    /// throws a `TypeError`: a float that is not finite or outside the `i64` range.
    pub(crate) fn to_int_return(self) -> Option<i64> {
        match self {
            Number::Int(integer) => Some(integer),
            Number::Float(float)
                if float.is_finite()
                    && (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0)
                        .contains(&float) =>
            {
                Some(float as i64)
            }
            Number::Float(_) => None,
        }
    }
}

fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\x0B' | b'\x0C')
}

/// The most digits that fit in an `f64` whatever they are.
const MAX_EXACT_DIGITS: usize = 15;

const POWERS_OF_TEN: [f64; MAX_EXACT_DIGITS] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14,
];

/// The number `value` is when it is nothing but an optional `-` and up to 15 digits, with at most
/// one `.` between them: nearly every number in a log. `None` for any other string, numeric or
/// not.
///
/// The digits and the power of ten are both exact as an `f64`, so dividing them rounds once, to
/// the value nearest to the decimal, which is what parsing the string returns.
#[inline]
fn plain_number(value: &str) -> Option<Number> {
    let bytes = value.as_bytes();
    let (is_negative, unsigned) = match bytes {
        [b'-', unsigned @ ..] => (true, unsigned),
        unsigned => (false, unsigned),
    };
    if unsigned.is_empty() || unsigned.len() > MAX_EXACT_DIGITS + 1 {
        return None;
    }

    let mut digits: i64 = 0;
    let mut fraction_start = None;
    for (index, &byte) in unsigned.iter().enumerate() {
        if byte.is_ascii_digit() {
            digits = digits * 10 + i64::from(byte - b'0');
        } else if byte == b'.' && fraction_start.is_none() && index > 0 {
            fraction_start = Some(index + 1);
        } else {
            return None;
        }
    }

    match fraction_start.map(|start| unsigned.len() - start) {
        None => Some(Number::Int(if is_negative { -digits } else { digits })),
        Some(0) => None,
        Some(fraction_digits) => {
            let float = digits as f64 / POWERS_OF_TEN[fraction_digits];
            Some(Number::Float(if is_negative { -float } else { float }))
        }
    }
}

/// The numeric prefix of `value` after leading whitespace, as PHP's `is_numeric_string` reads it,
/// and whether only whitespace follows it. `None` when `value` does not start with a number.
#[inline]
fn leading_number(value: &str) -> Option<(Number, bool)> {
    match plain_number(value) {
        Some(number) => Some((number, true)),
        None => any_leading_number(value),
    }
}

/// [`leading_number`] of any string.
fn any_leading_number(value: &str) -> Option<(Number, bool)> {
    let bytes = value.as_bytes();
    let digits_from = |mut index: usize| {
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        index
    };

    let mut start = 0;
    while start < bytes.len() && is_whitespace(bytes[start]) {
        start += 1;
    }
    let mut index = start;
    if matches!(bytes.get(index), Some(b'+' | b'-')) {
        index += 1;
    }
    let integer_end = digits_from(index);
    let mut digit_count = integer_end - index;
    index = integer_end;
    let mut is_float = false;
    if bytes.get(index) == Some(&b'.') {
        let fraction_end = digits_from(index + 1);
        if digit_count + (fraction_end - index - 1) > 0 {
            is_float = true;
            digit_count += fraction_end - index - 1;
            index = fraction_end;
        }
    }
    if digit_count == 0 {
        return None;
    }
    if matches!(bytes.get(index), Some(b'e' | b'E')) {
        let mut exponent_start = index + 1;
        if matches!(bytes.get(exponent_start), Some(b'+' | b'-')) {
            exponent_start += 1;
        }
        let exponent_end = digits_from(exponent_start);
        if exponent_end > exponent_start {
            is_float = true;
            index = exponent_end;
        }
    }

    let number_text = &value[start..index];
    let whole = bytes[index..].iter().all(|&byte| is_whitespace(byte));
    if !is_float && let Ok(integer) = number_text.parse::<i64>() {
        return Some((Number::Int(integer), whole));
    }

    Some((Number::Float(number_text.parse().ok()?), whole))
}

/// What PHP makes of a string assigned to an `int` property: a numeric string (surrounding
/// whitespace allowed) becomes an integer, a float string is truncated if it fits in an `i64`, and
/// anything else is a `TypeError` (`None`).
pub(crate) fn numeric_string_to_int(value: &str) -> Option<i64> {
    match leading_number(value)? {
        (Number::Int(integer), true) => Some(integer),
        (Number::Float(float), true)
            if !float.is_nan()
                && (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&float) =>
        {
            Some(float as i64)
        }
        _ => None,
    }
}

/// What PHP makes of a string assigned to a `float` property: `None` is a `TypeError`.
pub(crate) fn numeric_string_to_float(value: &str) -> Option<f64> {
    match leading_number(value)? {
        (number, true) => Some(number.as_float()),
        _ => None,
    }
}

/// PHP's `(int)` cast and `intval()` of a string: the leading number, saturated to the `i64`
/// range, or `0`.
pub(crate) fn int_cast(value: &str) -> i64 {
    match leading_number(value) {
        Some((Number::Int(integer), _)) => integer,
        Some((Number::Float(float), _)) if float.is_finite() => float as i64,
        _ => 0,
    }
}

/// PHP's `(float)` cast of a string: the leading number, or `0.0`.
pub(crate) fn float_cast(value: &str) -> f64 {
    leading_number(value).map_or(0.0, |(number, _)| number.as_float())
}

/// What `array_sum()` adds for a string: its leading number, or `0`.
pub(crate) fn array_sum_number(value: &str) -> Number {
    leading_number(value).map_or(Number::Int(0), |(number, _)| number)
}

/// PHP's `(bool)` cast of a string.
pub(crate) fn bool_cast(value: &str) -> bool {
    !value.is_empty() && value != "0"
}

/// PHP's `(int)` cast of a float: modular, and `0` for infinities and NaN.
fn float_to_int_modular(float: f64) -> i64 {
    if !float.is_finite() {
        return 0;
    }
    if (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&float) {
        return float as i64;
    }

    let two_pow_64 = 18_446_744_073_709_551_616.0_f64;
    let mut modulo = float % two_pow_64;
    if modulo < 0.0 {
        modulo += two_pow_64;
    }
    if modulo >= 9_223_372_036_854_775_808.0 {
        modulo -= two_pow_64;
    }

    modulo as i64
}

/// `(int)hexdec($value)`: hexadecimal digits only, every other character skipped; past the `i64`
/// range `hexdec()` continues as a float, which the cast wraps.
pub(crate) fn int_cast_hexdec(value: &str) -> i64 {
    let mut integer: i64 = 0;
    let mut float: Option<f64> = None;
    for digit in value.chars().filter_map(|c| c.to_digit(16)) {
        match float {
            Some(ref mut float) => *float = *float * 16.0 + f64::from(digit),
            None => match integer
                .checked_mul(16)
                .and_then(|shifted| shifted.checked_add(i64::from(digit)))
            {
                Some(next) => integer = next,
                None => float = Some(integer as f64 * 16.0 + f64::from(digit)),
            },
        }
    }

    match float {
        Some(float) => float_to_int_modular(float),
        None => integer,
    }
}

/// `$value * -1` assigned to a `float` property. A string that does not start with a number is a
/// `TypeError`.
pub(crate) fn negate_to_float(value: &str) -> Result<f64, Error> {
    match leading_number(value) {
        Some((Number::Int(integer), _)) => Ok(match integer.checked_neg() {
            Some(negated) => negated as f64,
            None => -(integer as f64),
        }),
        Some((Number::Float(float), _)) => Ok(-float),
        None => Err(Error::Type(
            "Unsupported operand types: string * int".to_string(),
        )),
    }
}

/// The typed properties of one PHP class, for its `TypeError` messages.
#[derive(Clone, Copy)]
pub(crate) struct Properties(pub &'static str);

impl Properties {
    fn type_error(self, given: Option<&str>, property: &str, expected: &str) -> Error {
        Error::Type(format!(
            "Cannot assign {} to property {}::${property} of type {expected}",
            if given.is_some() { "string" } else { "null" },
            self.0,
        ))
    }

    /// A parameter, or PHP's `null` for a missing one, assigned to an `int` property.
    pub(crate) fn int(self, value: Option<&str>, property: &str) -> Result<i64, Error> {
        value
            .and_then(numeric_string_to_int)
            .ok_or_else(|| self.type_error(value, property, "int"))
    }

    /// A parameter assigned to a `?int` property.
    pub(crate) fn nullable_int(
        self,
        value: Option<&str>,
        property: &str,
    ) -> Result<Option<i64>, Error> {
        match value {
            None => Ok(None),
            Some(value) => numeric_string_to_int(value)
                .map(Some)
                .ok_or_else(|| self.type_error(Some(value), property, "?int")),
        }
    }

    /// A parameter assigned to a `float` property.
    pub(crate) fn float(self, value: Option<&str>, property: &str) -> Result<f64, Error> {
        value
            .and_then(numeric_string_to_float)
            .ok_or_else(|| self.type_error(value, property, "float"))
    }

    /// A parameter assigned to a `string` property.
    pub(crate) fn string<'a>(
        self,
        value: Option<&'a str>,
        property: &str,
    ) -> Result<&'a str, Error> {
        value.ok_or_else(|| self.type_error(None, property, "string"))
    }
}

/// `ValidatesParameterCount::validateParameters()`: `class` is the PHP class name in the message.
pub(crate) fn validate_parameter_count(
    class: &'static str,
    count: usize,
    parameter_count: usize,
    optional_parameter_count: usize,
) -> Result<(), Error> {
    let minimum = parameter_count - optional_parameter_count;
    if count < minimum || count > parameter_count {
        return Err(Error::InvalidParameterCount {
            class,
            minimum: if count < minimum { Some(minimum) } else { None },
            maximum: parameter_count,
            count,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generated::{all_strings, random_strings, with_one_change};

    /// The bits of a float too, which tell `-0.0` from `0.0`.
    fn with_bits(number: Option<(Number, bool)>) -> Option<(Number, u64, bool)> {
        number.map(|(number, is_whole)| (number, number.as_float().to_bits(), is_whole))
    }

    /// Asserts it and returns whether [`plain_number`] read `value`.
    fn assert_read_the_same(value: &str) -> bool {
        assert_eq!(
            with_bits(leading_number(value)),
            with_bits(any_leading_number(value)),
            "{value:?}"
        );

        plain_number(value).is_some()
    }

    #[test]
    fn leading_number_given_every_short_string_reads_it_like_any_number() {
        let pieces = [
            "0", "1", "9", "-", "+", ".", "e", "E", "x", " ", "\t", "\0", "/", ":", "é", "inf",
            "nan",
        ];
        let strings = all_strings(&pieces, 4);

        let plain = strings
            .iter()
            .filter(|value| assert_read_the_same(value))
            .count();

        assert!(plain > 200, "{plain}");
        assert!(plain < strings.len() / 10, "{plain}");
    }

    #[test]
    fn leading_number_given_numbers_of_any_length_reads_them_like_any_number() {
        let mut plain = 0;
        for digits in random_strings(&["0", "1", "2", "5", "7", "9", "00", "99"], 14, 20_000) {
            for sign in ["", "-"] {
                assert_read_the_same(&format!("{sign}{digits}"));
                for point in 0..=digits.len() {
                    let (integer, fraction) = digits.split_at(point);
                    plain +=
                        usize::from(assert_read_the_same(&format!("{sign}{integer}.{fraction}")));
                }
            }
        }

        assert!(plain > 100_000, "{plain}");
    }

    #[test]
    fn leading_number_given_a_number_with_one_change_reads_it_like_any_number() {
        for value in [
            "0",
            "-0",
            "-0.0",
            "123",
            "-4567.89",
            "999999999999999",
            "9999999999999999",
            "99999999999999.9",
            "999999999999999.9",
            "0.00000000000001",
            "9007199254740993",
            "9223372036854775807",
            "9223372036854775808",
            "-9223372036854775808",
            "1e30",
            "0x1A",
        ] {
            for changed in with_one_change(value) {
                assert_read_the_same(&changed);
            }
        }
    }

    #[test]
    fn plain_number_given_digits_and_a_point_returns_the_number() {
        let cases = [
            ("0", Some(Number::Int(0))),
            ("-12", Some(Number::Int(-12))),
            ("0012", Some(Number::Int(12))),
            ("9999999999999999", Some(Number::Int(9_999_999_999_999_999))),
            ("0.1", Some(Number::Float(0.1))),
            ("-1235.72", Some(Number::Float(-1235.72))),
            (
                "99999999999999.9",
                Some(Number::Float(99_999_999_999_999.9)),
            ),
            ("99999999999999999", None),
            ("999999999999999.9", None),
            ("", None),
            ("-", None),
            ("+1", None),
            (".5", None),
            ("5.", None),
            ("1.2.3", None),
            ("1e3", None),
            (" 1", None),
            ("1 ", None),
            ("nil", None),
        ];

        for (value, expected) in cases {
            assert_eq!(plain_number(value), expected, "{value}");
        }
    }

    #[test]
    fn int_cast_hexdec_given_more_digits_than_fit_in_an_i64_wraps_like_php() {
        let cases = [
            ("7FFFFFFFFFFFFFFF", i64::MAX),
            ("FFFFFFFFFFFFFFFF", 0),
            ("10000000000000000", 0),
            ("zz1", 1),
            ("", 0),
        ];

        for (value, expected) in cases {
            assert_eq!(int_cast_hexdec(value), expected, "{value}");
        }
    }

    #[test]
    fn int_cast_given_strings_returns_what_php_casts_them_to() {
        let cases = [
            (" 12abc", 12),
            ("1e3x", 1000),
            ("1.9", 1),
            ("-1.9", -1),
            ("1e30", i64::MAX),
            ("0x1A", 0),
            (" \n5", 5),
            ("nil", 0),
            ("9223372036854775808", i64::MAX),
        ];

        for (value, expected) in cases {
            assert_eq!(int_cast(value), expected, "{value}");
        }
    }

    #[test]
    fn negate_to_float_given_strings_returns_what_php_multiplies_them_to() {
        assert_eq!(negate_to_float(" 12"), Ok(-12.0));
        assert_eq!(negate_to_float("12abc"), Ok(-12.0));
        assert_eq!(negate_to_float("1235.72"), Ok(-1235.72));
        assert!(negate_to_float("0").unwrap().is_sign_positive());
        assert!(negate_to_float("0.00").unwrap().is_sign_negative());
        assert_eq!(
            negate_to_float("-9223372036854775808"),
            Ok(9_223_372_036_854_775_808.0)
        );
        assert_eq!(
            negate_to_float("nil"),
            Err(Error::Type(
                "Unsupported operand types: string * int".to_string()
            ))
        );
        assert!(negate_to_float("").is_err());
    }
}
