use std::panic::{catch_unwind, AssertUnwindSafe};

use marline_palantir::sf_generator::{PalantirHasher, SuperFeatureGenerator};
use marline_palantir::types::Chunk;
use marline_palantir::utils::lcm_vec;

fn sample_chunk(len: usize) -> Chunk {
    let mut v = Vec::with_capacity(len);
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.push((x & 0xff) as u8);
    }
    Chunk::new(v)
}

#[test]
fn palantir_hashers_agree_on_identical_input() {
    let h1 = PalantirHasher::new(7, vec![4, 3, 2]);
    let h2 = PalantirHasher::new(7, vec![4, 3, 2]);
    let chunk = sample_chunk(8192);
    assert_eq!(h1.generate(&chunk), h2.generate(&chunk), "hashers disagree on identical input");
}

#[test]
fn lcm_with_zero_must_be_rejected() {
    assert_eq!(lcm_vec(&[4, 0, 2]), None, "lcm with a zero returned Some(0)");
}

#[test]
fn zero_tier_must_be_rejected() {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        PalantirHasher::new(7, vec![4, 0]).generate(&sample_chunk(4096)).len()
    }));
    assert!(outcome.is_err(), "PalantirHasher::new(7, vec![4, 0]) was accepted");
}

#[test]
fn sampling_rate_64_must_be_rejected() {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        PalantirHasher::new(64, vec![4, 3, 2]).generate(&sample_chunk(8192)).len()
    }));
    assert!(outcome.is_err(), "sampling_rate=64 was accepted");
}

#[test]
fn diag_palantir_sampling_rate_64_behaviour() {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        PalantirHasher::new(64, vec![4, 3, 2]).generate(&sample_chunk(8192)).len()
    }));
    match outcome {
        Ok(n) => println!("DIAG Palantir: rate=64 ACCEPTED, {n} super-features"),
        Err(_) => println!("DIAG Palantir: rate=64 PANICKED"),
    }
}

#[test]
fn diag_matching_super_features() {
    let h1 = PalantirHasher::new(7, vec![4, 3, 2]);
    let h2 = PalantirHasher::new(7, vec![4, 3, 2]);
    let chunk = sample_chunk(8192);
    let s1 = h1.generate(&chunk);
    let s2 = h2.generate(&chunk);
    let matched = s1.iter().zip(s2.iter()).filter(|(a, b)| a == b).count();
    println!("DIAG: matching super-features = {matched}/{}", s1.len());
}
