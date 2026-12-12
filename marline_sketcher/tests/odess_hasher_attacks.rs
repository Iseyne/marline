use std::panic::{AssertUnwindSafe, catch_unwind};

use marline_sketcher::odess_hasher::{IndexType, SuperFeatureConfig};
use marline_sketcher::{OdessHash, OdessHasher, SBCHash, SBCHasher};

fn sample(len: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(len);
    let mut x: u64 = 0xD1B5_4A32_D192_ED03;
    for _ in 0..len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.push((x & 0xff) as u8);
    }
    v
}

#[test]
fn odess_hashers_agree_on_identical_input() {
    let h1 = OdessHasher::default();
    let h2 = OdessHasher::default();
    let data = sample(8192);
    assert_eq!(
        h1.calculate_hash(&data),
        h2.calculate_hash(&data),
        "two OdessHasher instances disagree on identical input"
    );
}

#[test]
fn odess_hash_default_has_fixed_length() {
    let h = OdessHash::default();
    assert_eq!(h.as_slice().len(), 6, "OdessHash::default() length is {}", h.as_slice().len());
}

#[test]
fn odess_hash_default_next_and_last_must_not_panic() {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let h = OdessHash::default();
        let _ = h.next_hash();
        let _ = h.last_hash();
    }));
    assert!(outcome.is_ok(), "next_hash/last_hash on empty hash panicked");
}

#[test]
fn next_hash_preserves_vector_length() {
    let h = OdessHasher::default().calculate_hash(&sample(2048));
    let n = h.next_hash();
    assert_eq!(n.as_slice().len(), h.as_slice().len(), "next_hash changed the vector length");
}

#[test]
fn diag_odess_sampling_rate_64_behaviour() {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let h = OdessHasher::new(64, IndexType::SuperFeatured(SuperFeatureConfig::new(2, 6)));
        h.calculate_hash(&sample(8192)).as_slice().len()
    }));
    match outcome {
        Ok(n) => println!("DIAG Odess: rate=64 ACCEPTED, {n} features"),
        Err(_) => println!("DIAG Odess: rate=64 PANICKED"),
    }
}
