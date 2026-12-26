//! Explicit calendar timestamps; see RFC 3339 §5.6 for the input shape.
use super::{DataResult, Error, ErrorKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeAxis {
    Seconds,
    UtcUnixSeconds,
}

impl TimeAxis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Seconds => "numeric_seconds",
            Self::UtcUnixSeconds => "utc_unix_seconds",
        }
    }
}

/// Convert a strict subset of RFC 3339 to f64 Unix seconds. The offset is
/// mandatory; accept uppercase T/Z and fractions of one to six digits.
/// Reject leap seconds instead of collapsing them onto a neighboring instant.
pub fn parse_timestamp(text: &str) -> DataResult<f64> {
    utc_seconds(text).ok_or_else(|| Error::new(ErrorKind::Timestamp, None, None))
}

fn digits(s: &[u8]) -> Option<i64> {
    if s.is_empty() {
        return None;
    }
    s.iter().try_fold(0_i64, |n, &b| {
        b.is_ascii_digit().then(|| n * 10 + i64::from(b - b'0'))
    })
}

fn days_before(year: i64) -> i64 {
    let n = year - 1;
    n * 365 + n / 4 - n / 100 + n / 400
}

fn leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub(super) fn utc_seconds(text: &str) -> Option<f64> {
    let b = text.as_bytes();
    if !(20..=32).contains(&b.len())
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let year = digits(&b[..4])?;
    let month = digits(&b[5..7])?;
    let day = digits(&b[8..10])?;
    let hour = digits(&b[11..13])?;
    let minute = digits(&b[14..16])?;
    let sec = digits(&b[17..19])?;
    if year == 0 || !(1..=12).contains(&month) || hour > 23 || minute > 59 || sec > 59 {
        return None;
    }
    let month = (month - 1) as usize;
    let lengths = [
        31,
        if leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=lengths[month]).contains(&day) {
        return None;
    }
    let tail = &b[19..];
    let (fraction, offset) = if let Some(prefix) = tail.strip_suffix(b"Z") {
        (prefix, 0)
    } else {
        let cut = tail.len().checked_sub(6)?;
        let suffix = &tail[cut..];
        if suffix[3] != b':' {
            return None;
        }
        let sign = match suffix[0] {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        let hours = digits(&suffix[1..3])?;
        let minutes = digits(&suffix[4..6])?;
        if hours > 23 || minutes > 59 {
            return None;
        }
        (&tail[..cut], sign * (3600 * hours + 60 * minutes))
    };
    let micros = if fraction.is_empty() {
        0
    } else {
        let d = fraction.strip_prefix(b".")?;
        if !(1..=6).contains(&d.len()) {
            return None;
        }
        digits(d)? * [100_000, 10_000, 1_000, 100, 10, 1][d.len() - 1]
    };
    let days =
        days_before(year) - days_before(1970) + lengths[..month].iter().sum::<i64>() + day - 1;
    let unix = days * 86_400 + hour * 3600 + minute * 60 + sec - offset;
    if micros == 0 {
        return Some(unix as f64);
    }
    // Year 1..9999 plus an admitted timezone offset keeps |Unix seconds|
    // below 2^38 and |total microseconds| below 2^58. Normalize the sign
    // on the integer clock before rounding, especially just before 1970.
    let total = unix * 1_000_000 + micros;
    Some(seconds_from_micros(total))
}

/// Correctly round the exact ratio total/1_000_000. No large products or
/// intermediate floating timestamp additions. Whole-second input bypasses it.
fn seconds_from_micros(total: i64) -> f64 {
    let n = total.unsigned_abs();
    if n <= 1 << 53 {
        // Both operands are *exactly* representable: one final rounding.
        return total as f64 / 1_000_000.;
    }
    // Outside the exact-integer cast range, all timestamps here are normal.
    // floor(log2(1_000_000))=19; this first exponent is at most one too high.
    let k0 = (63 - n.leading_zeros()) - 19;
    let k = k0 - u32::from(n < (1_000_000u64 << k0));
    // Scaled significand has 53 bits before rounding, numerator <2^73.
    let scaled = u128::from(n) << (52 - k);
    let q = (scaled / 1_000_000) as u64;
    let r = scaled % 1_000_000;
    let q = q + u64::from(r > 500_000 || (r == 500_000 && q & 1 != 0));
    let bits = (u64::from(k + 1023) << 52) + (q - (1 << 52));
    f64::from_bits((u64::from(total < 0) << 63) | bits)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_microsecond_rounds_once_on_both_sides_of_the_epoch() {
        for (s, t) in [
            ("1969-12-31T23:59:59.999999Z", -0.000001_f64),
            ("1970-01-01T07:59:59.999999+08:00", -0.000001_f64),
            ("1970-01-01T00:00:00.000001Z", 0.000001_f64),
            ("1969-12-31T23:59:59.999Z", -0.001_f64),
            ("1969-12-31T23:59:59.0Z", -1.),
        ] {
            assert_eq!(parse_timestamp(s).unwrap().to_bits(), t.to_bits());
        }
    }
    #[test]
    fn distant_valid_microseconds_preserve_true_binary64_ties_and_range() {
        // Independent oracle: the standard decimal-to-binary64 conversion
        // of the exact signed integral microsecond count, expressed in seconds.
        for magnitude in [
            (1i64 << 53) - 1,
            1i64 << 53,
            (1i64 << 53) + 1,
            (1i64 << 54) + 3,
            253402300799999999,
        ] {
            for sign in [1, -1] {
                let n = sign * magnitude;
                let text = format!(
                    "{}{}.{:06}",
                    if sign < 0 { "-" } else { "" },
                    magnitude / 1_000_000,
                    magnitude % 1_000_000
                );
                assert_eq!(
                    seconds_from_micros(n).to_bits(),
                    text.parse::<f64>().unwrap().to_bits()
                );
            }
        }
        let a = parse_timestamp("9999-12-31T00:00:00Z").unwrap();
        assert_eq!(a, parse_timestamp("9999-12-31T00:00:00.000001Z").unwrap());
    }
}
