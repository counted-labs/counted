pub const MIN_PEOPLE: usize = 4;
pub const MAX_PEOPLE: usize = 50;
const TRIES: usize = 10_000;
const ROUNDS: usize = 20;

pub fn os_below(n: usize) -> usize {
    let n = n as u64;
    let zone = u64::MAX - u64::MAX % n;
    loop {
        let mut bytes = [0u8; 8];
        getrandom::getrandom(&mut bytes).expect("no CSPRNG available");
        let x = u64::from_le_bytes(bytes);
        if x < zone {
            return (x % n) as usize;
        }
    }
}

pub fn is_avoided(a: usize, b: usize, avoid: &[(usize, usize)]) -> bool {
    avoid.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
}

/// `per_person` different receivers for each of `n` people, each receiving as many, never
/// themselves, never a pair to avoid. `None` when no such draw was found.
pub fn draw(n: usize, avoid: &[(usize, usize)], per_person: usize, mut below: impl FnMut(usize) -> usize) -> Option<Vec<Vec<usize>>> {
    if !(MIN_PEOPLE..=MAX_PEOPLE).contains(&n) || !(1..=2).contains(&per_person) {
        return None;
    }
    for _ in 0..ROUNDS {
        let mut chosen: Vec<Vec<usize>> = vec![Vec::new(); n];
        let mut complete = true;
        for _ in 0..per_person {
            let round = {
                let allowed = |g: usize, r: usize| g != r && !is_avoided(g, r, avoid) && !chosen[g].contains(&r);
                one_round(n, &allowed, &mut below, TRIES)
            };
            match round {
                Some(perm) => perm.iter().enumerate().for_each(|(g, &r)| chosen[g].push(r)),
                None => {
                    complete = false;
                    break;
                }
            }
        }
        if complete {
            return Some(chosen);
        }
        if per_person == 1 {
            return None;
        }
    }
    None
}

/// A permutation where every giver's receiver is allowed: uniform by rejection, else the shuffled
/// matching that proved one exists.
fn one_round(n: usize, allowed: &impl Fn(usize, usize) -> bool, below: &mut impl FnMut(usize) -> usize, tries: usize) -> Option<Vec<usize>> {
    let matching = perfect_matching(n, allowed, below)?;
    let mut perm: Vec<usize> = (0..n).collect();
    for _ in 0..tries {
        shuffle(&mut perm, below);
        if (0..n).all(|g| allowed(g, perm[g])) {
            return Some(perm);
        }
    }
    Some(matching)
}

fn shuffle(v: &mut [usize], below: &mut impl FnMut(usize) -> usize) {
    for i in (1..v.len()).rev() {
        v.swap(i, below(i + 1));
    }
}

fn perfect_matching(n: usize, allowed: &impl Fn(usize, usize) -> bool, below: &mut impl FnMut(usize) -> usize) -> Option<Vec<usize>> {
    let mut orders: Vec<Vec<usize>> = (0..n).map(|_| (0..n).collect()).collect();
    for order in &mut orders {
        shuffle(order, below);
    }
    let mut givers: Vec<usize> = (0..n).collect();
    shuffle(&mut givers, below);
    let mut giver_of: Vec<Option<usize>> = vec![None; n];
    for &g in &givers {
        let mut seen = vec![false; n];
        if !augment(g, allowed, &orders, &mut seen, &mut giver_of) {
            return None;
        }
    }
    let mut receiver_of = vec![0; n];
    for (r, g) in giver_of.iter().enumerate() {
        receiver_of[(*g)?] = r;
    }
    Some(receiver_of)
}

fn augment(g: usize, allowed: &impl Fn(usize, usize) -> bool, orders: &[Vec<usize>], seen: &mut [bool], giver_of: &mut [Option<usize>]) -> bool {
    for &r in &orders[g] {
        if seen[r] || !allowed(g, r) {
            continue;
        }
        seen[r] = true;
        if giver_of[r].is_none_or(|h| augment(h, allowed, orders, seen, giver_of)) {
            giver_of[r] = Some(g);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::collections::BTreeMap;

    fn seeded(mut state: u64) -> impl FnMut(usize) -> usize {
        move |n| {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            ((z ^ (z >> 31)) % n as u64) as usize
        }
    }

    fn valid(n: usize, avoid: &[(usize, usize)], k: usize, d: &[Vec<usize>]) -> bool {
        let mut received = vec![0; n];
        d.len() == n
            && d.iter().enumerate().all(|(g, rs)| {
                rs.iter().for_each(|&r| received[r] += 1);
                rs.len() == k && rs.iter().all(|&r| r != g && !is_avoided(g, r, avoid)) && (k < 2 || rs[0] != rs[1])
            })
            && received.iter().all(|&c| c == k)
    }

    fn any_single(n: usize, avoid: &[(usize, usize)]) -> bool {
        fn go(i: usize, n: usize, avoid: &[(usize, usize)], used: &mut Vec<bool>) -> bool {
            if i == n {
                return true;
            }
            (0..n).any(|r| {
                if used[r] || r == i || is_avoided(i, r, avoid) {
                    return false;
                }
                used[r] = true;
                let ok = go(i + 1, n, avoid, used);
                used[r] = false;
                ok
            })
        }
        go(0, n, avoid, &mut vec![false; n])
    }

    fn group() -> impl Strategy<Value = (usize, Vec<(usize, usize)>, u64)> {
        (4usize..=7).prop_flat_map(|n| {
            let pairs: Vec<(usize, usize)> = (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).collect();
            (Just(n), proptest::sample::subsequence(pairs.clone(), 0..=pairs.len()), any::<u64>())
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(512))]
        #[test]
        fn one_each_exists_exactly_when_possible_and_respects_every_rule((n, avoid, seed) in group()) {
            match draw(n, &avoid, 1, seeded(seed)) {
                Some(d) => prop_assert!(valid(n, &avoid, 1, &d), "{d:?}"),
                None => prop_assert!(!any_single(n, &avoid)),
            }
        }

        #[test]
        fn two_each_respects_every_rule((n, avoid, seed) in group()) {
            if let Some(d) = draw(n, &avoid, 2, seeded(seed)) {
                prop_assert!(valid(n, &avoid, 2, &d), "{d:?}");
            }
        }

        #[test]
        fn the_matching_path_is_valid_too((n, avoid, seed) in group()) {
            let allowed = |g: usize, r: usize| g != r && !is_avoided(g, r, &avoid);
            match one_round(n, &allowed, &mut seeded(seed), 0) {
                Some(p) => prop_assert!(valid(n, &avoid, 1, &p.iter().map(|&r| vec![r]).collect::<Vec<_>>())),
                None => prop_assert!(!any_single(n, &avoid)),
            }
        }

        #[test]
        fn two_each_always_works_with_one_pair_to_avoid(n in 5usize..=30, seed in any::<u64>()) {
            prop_assert!(draw(n, &[(0, 1)], 2, seeded(seed)).is_some());
        }
    }

    #[test]
    fn outside_four_to_fifty_or_more_than_two_never_draw() {
        assert_eq!(draw(3, &[], 1, seeded(1)), None);
        assert_eq!(draw(51, &[], 1, seeded(1)), None);
        assert_eq!(draw(5, &[], 0, seeded(1)), None);
        assert_eq!(draw(5, &[], 3, seeded(1)), None);
    }

    #[test]
    fn every_single_draw_of_four_comes_out_about_as_often() {
        let mut counts: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
        let mut rng = seeded(0x5eed);
        for _ in 0..9000 {
            let d = draw(4, &[], 1, &mut rng).unwrap();
            *counts.entry(d.iter().map(|r| r[0]).collect()).or_default() += 1;
        }
        assert_eq!(counts.len(), 9, "{counts:?}");
        assert!(counts.values().all(|&c| (850..=1150).contains(&c)), "{counts:?}");
    }

    #[test]
    fn os_below_stays_in_range() {
        assert!((0..1000).all(|_| os_below(3) < 3));
        assert_eq!(os_below(1), 0);
    }
}
