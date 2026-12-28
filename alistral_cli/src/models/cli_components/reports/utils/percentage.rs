use rust_decimal::Decimal;

/// How many percent of `total` is `part`, cut to two decimals.
///
/// It is 0 if `total` is 0, for example in a period without any listens.
pub fn percentage(part: i64, total: i64) -> Decimal {
    (Decimal::new(part, 0) * Decimal::ONE_HUNDRED)
        .checked_div(Decimal::new(total, 0))
        .unwrap_or_default()
        .trunc_with_scale(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_is_cut_to_two_decimals() {
        assert_eq!(percentage(2, 3), Decimal::new(6666, 2));
        assert_eq!(percentage(3, 3), Decimal::ONE_HUNDRED);
    }

    #[test]
    fn percentage_of_nothing_is_zero() {
        assert_eq!(percentage(0, 0), Decimal::ZERO);
    }
}
