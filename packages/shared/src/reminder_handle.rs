//! The proof of work that pays for one verification push to an Android endpoint a device without an
//! account names (docs/plans/anonymous-reminders.md §3.1, D1 (b)). Stateless: bound to the endpoint
//! and the hour, so the server stores nothing to check it.

use sha2::{Digest, Sha256};

pub const POW_BITS: u32 = 20;

const POW_LABEL: &[u8] = b"counted/handle-pow";

fn field(x: &[u8]) -> Vec<u8> {
    let length = u32::try_from(x.len()).expect("a field fits in u32");
    [&length.to_be_bytes()[..], x].concat()
}

pub fn hour_of(unix_seconds: i64) -> u64 {
    u64::try_from(unix_seconds.max(0)).unwrap_or(0) / 3600
}

pub fn pow_digest(endpoint: &str, hour: u64, nonce: u64) -> [u8; 32] {
    Sha256::digest([field(POW_LABEL), field(endpoint.as_bytes()), hour.to_be_bytes().to_vec(), nonce.to_be_bytes().to_vec()].concat()).into()
}

fn leading_zero_bits(digest: &[u8; 32]) -> u32 {
    let mut bits = 0;
    for byte in digest {
        if *byte == 0 {
            bits += 8;
        } else {
            return bits + byte.leading_zeros();
        }
    }
    bits
}

pub fn pow_ok(endpoint: &str, hour: u64, nonce: u64, bits: u32) -> bool {
    leading_zero_bits(&pow_digest(endpoint, hour, nonce)) >= bits
}

pub fn solve_pow(endpoint: &str, hour: u64, bits: u32) -> u64 {
    (0..).find(|n| pow_ok(endpoint, hour, *n, bits)).expect("a nonce exists")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_solved_nonce_holds_for_its_endpoint_and_hour_only() {
        let endpoint = "https://push.example.org/abc";
        let nonce = solve_pow(endpoint, 491_000, 12);
        assert!(pow_ok(endpoint, 491_000, nonce, 12));
        let elsewhere = (pow_ok("https://push.example.org/abd", 491_000, nonce, 12), pow_ok(endpoint, 491_001, nonce, 12));
        assert_ne!(elsewhere, (true, true));
    }

    #[test]
    fn leading_bits_count_across_bytes() {
        let mut digest = [0xffu8; 32];
        assert_eq!(leading_zero_bits(&digest), 0);
        digest[0] = 0;
        digest[1] = 0b0001_0000;
        assert_eq!(leading_zero_bits(&digest), 11);
    }
}
