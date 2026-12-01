//! Amounts in whole cents for the import: every sum is checked, nothing rounds twice.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic, clippy::arithmetic_side_effects))]

use shared::{is_valid_amount, to_cents};

/// The amount in cents when it is a valid amount written with at most two decimals.
pub fn exact_cents(amount: f64) -> Option<i64> {
    if !is_valid_amount(amount) {
        return None;
    }
    let cents = to_cents(amount);
    (cents as f64 / 100.0 == amount).then_some(cents)
}

pub fn sum(parts: impl IntoIterator<Item = i64>) -> Option<i64> {
    parts.into_iter().try_fold(0i64, i64::checked_add)
}

/// `total` shared equally between `n`, the extra cents going to the first ones, as the form's
/// `distribute` does.
pub fn equal(total: i64, n: usize) -> Option<Vec<i64>> {
    let count = i64::try_from(n).ok().filter(|c| *c > 0)?;
    let base = total.checked_div(count)?;
    let extra = usize::try_from(total.checked_rem(count)?).ok()?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i < extra { base.checked_add(1)? } else { base });
    }
    Some(out)
}

/// `total` shared in proportion to `weights` (largest remainder): every share is floored, then the
/// leftover cents go one each to the shares that lost the most, the earlier one first on a tie.
/// Never negative for positive weights; the shares add up to `total` exactly.
pub fn proportional(total: i64, weights: &[f64]) -> Option<Vec<i64>> {
    if total < 0 || weights.is_empty() || weights.iter().any(|w| !w.is_finite() || *w <= 0.0) {
        return None;
    }
    let weight_sum: f64 = weights.iter().sum();
    if !weight_sum.is_finite() || weight_sum <= 0.0 {
        return None;
    }
    let exact: Vec<f64> = weights.iter().map(|w| w / weight_sum * total as f64).collect();
    let mut shares: Vec<i64> = exact.iter().map(|x| x.floor() as i64).collect();
    let leftover = total.checked_sub(sum(shares.iter().copied())?)?;
    let mut order: Vec<usize> = (0..shares.len()).collect();
    order.sort_by(|a, b| {
        let fa = exact.get(*a).map_or(0.0, |x| x - x.floor());
        let fb = exact.get(*b).map_or(0.0, |x| x - x.floor());
        fb.total_cmp(&fa).then(a.cmp(b))
    });
    for i in order.iter().take(usize::try_from(leftover).ok()?) {
        let share = shares.get_mut(*i)?;
        *share = share.checked_add(1)?;
    }
    (sum(shares.iter().copied())? == total).then_some(shares)
}

/// Makes `parts` add up to `total` when they miss it by at most one cent per part, giving or taking
/// one cent each from the last part back. `false`, with `parts` untouched, for a larger gap or one
/// that would drive a part negative.
pub fn absorb_gap(total: i64, parts: &mut [i64]) -> bool {
    let Some(current) = sum(parts.iter().copied()) else { return false };
    let Some(gap) = total.checked_sub(current) else { return false };
    let Ok(count) = i64::try_from(parts.len()) else { return false };
    if gap == 0 {
        return true;
    }
    if parts.is_empty() || gap.checked_abs().is_none_or(|g| g > count) {
        return false;
    }
    let step = gap.signum();
    let mut fixed = parts.to_vec();
    let mut left = gap.unsigned_abs();
    for part in fixed.iter_mut().rev() {
        if left == 0 {
            break;
        }
        let Some(next) = part.checked_add(step) else { return false };
        if next < 0 {
            continue;
        }
        *part = next;
        left = left.saturating_sub(1);
    }
    if left != 0 {
        return false;
    }
    parts.copy_from_slice(&fixed);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_cents_takes_two_decimals_and_refuses_more() {
        assert_eq!(exact_cents(84.3), Some(8430));
        assert_eq!(exact_cents(0.07), Some(7));
        assert_eq!(exact_cents(84.3000000001), None);
        assert_eq!(exact_cents(0.001), None);
        assert_eq!(exact_cents(f64::NAN), None);
        assert_eq!(exact_cents(2e12), None);
        assert_eq!(exact_cents(999_999_999_999.99), Some(99_999_999_999_999));
    }

    #[test]
    fn two_decimal_amounts_up_to_a_billion_are_never_refused() {
        let mut x: u64 = 0x2545_F491_4F6C_DD1D;
        for _ in 0..200_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let cents = (x % 100_000_000_000) as i64;
            let amount = cents as f64 / 100.0;
            if cents > 0 {
                assert_eq!(exact_cents(amount), Some(cents), "{amount}");
            }
        }
    }

    #[test]
    fn an_equal_split_gives_the_extra_cents_to_the_first() {
        assert_eq!(equal(1000, 3), Some(vec![334, 333, 333]));
        assert_eq!(equal(1001, 3), Some(vec![334, 334, 333]));
        assert_eq!(equal(5, 0), None);
    }

    #[test]
    fn a_proportional_split_adds_up_and_never_goes_negative() {
        assert_eq!(proportional(1000, &[2.0, 1.0, 1.0]), Some(vec![500, 250, 250]));
        assert_eq!(proportional(1000, &[1.0, 1.0, 1.0]), Some(vec![334, 333, 333]));
        assert_eq!(proportional(8, &[0.02, 0.02, 0.02, 0.02]), Some(vec![2, 2, 2, 2]));
        let shares = proportional(1, &[1_000_000.0, 1.0]).unwrap();
        assert_eq!(shares, vec![1, 0]);
        assert_eq!(proportional(10, &[0.0, 1.0]), None);
    }

    #[test]
    fn a_cent_per_part_is_forgiven_from_the_last_back() {
        let mut parts = vec![3333, 3333, 3333];
        assert!(absorb_gap(10000, &mut parts));
        assert_eq!(parts, vec![3333, 3333, 3334]);
        let mut parts = vec![3333, 3333, 3333];
        assert!(absorb_gap(10001, &mut parts));
        assert_eq!(parts, vec![3333, 3334, 3334]);
    }

    #[test]
    fn a_gap_larger_than_a_cent_per_part_is_refused_even_for_one_part() {
        let mut lone = vec![8000];
        assert!(!absorb_gap(8430, &mut lone));
        assert_eq!(lone, vec![8000]);
        let mut many = vec![1; 100];
        assert!(!absorb_gap(201, &mut many));
        let mut ok = vec![1; 100];
        assert!(absorb_gap(199, &mut ok));
        assert!(ok.iter().all(|c| *c <= 2));
    }

    #[test]
    fn a_negative_gap_never_drives_a_part_below_zero() {
        let mut parts = vec![5, 0];
        assert!(absorb_gap(4, &mut parts));
        assert_eq!(parts, vec![4, 0]);
    }
}
