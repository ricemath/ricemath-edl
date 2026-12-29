//! Exact numbers: a fraction of two integers is rounded to `f64` one time only (`spec/exact.md`).

/// The largest size of a numerator or a denominator: 2^53.
const LIMIT: u64 = 1 << 53;

/// The `f64` nearest to `num/den`, or `None` when `den` is below 1 or a part is above 2^53 in size.
///
/// With these limits both conversions are exact and the one division is correctly rounded.
///
/// ```
/// assert_eq!(ricemath_edl::exact::fraction(1, 2), Some(0.5));
/// assert_eq!(ricemath_edl::exact::fraction(1, 0), None);
/// assert_eq!(ricemath_edl::exact::fraction(i64::MIN, 1), None);
/// ```
#[must_use]
pub const fn fraction(num: i64, den: i64) -> Option<f64> {
    if den < 1 || num.unsigned_abs() > LIMIT || den.unsigned_abs() > LIMIT {
        return None;
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "small counts convert to f64 exactly"
    )]
    Some(num as f64 / den as f64)
}

/// The same value as [`fraction`] for a `const` item; a refused fraction stops the build.
///
/// ```ignore
/// const FOUR_405: f64 = ricemath_edl::exact::ratio(4, 405);
/// ```
#[expect(
    clippy::panic,
    reason = "a refused fraction must stop the build of a const item"
)]
pub(crate) const fn ratio(num: i64, den: i64) -> f64 {
    match fraction(num, den) {
        Some(v) => v,
        None => panic!("exact::ratio: the fraction is refused"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THIRD: f64 = ratio(1, 3);

    #[test]
    #[expect(clippy::float_cmp_const, reason = "the test compares exact bits")]
    fn limits() {
        assert_eq!(THIRD, 1.0 / 3.0);
        assert!(fraction(1 << 53, 1).is_some());
        assert!(fraction((1 << 53) + 1, 1).is_none());
        assert!(fraction(1, (1 << 53) + 1).is_none());
        assert!(fraction(1, -1).is_none());
        assert!(fraction(-(1 << 53), 1).is_some());
    }
}
