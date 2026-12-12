use marline_sketcher::odess_hasher::{IndexType, SuperFeatureConfig};
use marline_sketcher::{OdessHash, OdessHasher, SBCHash, SBCHasher};

fn sample(len: usize) -> Vec<u8> {
    // The fixed nonzero seed reproduces the input. Xorshift would leave zero unchanged.
    const FIXTURE_SEED: u64 = 0xD1B5_4A32_D192_ED03;
    let mut v = Vec::with_capacity(len);
    let mut x = FIXTURE_SEED;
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
fn test_default_hash_round_trips_through_next_and_last() {
    let h = OdessHash::default();
    assert_eq!(h.next_hash().last_hash(), h);
}

#[test]
#[should_panic(expected = "sampling_rate must be < 64")]
fn test_sampling_rate_64_is_rejected_by_constructor() {
    OdessHasher::new(64, IndexType::RawFeatured(6));
}

#[test]
#[should_panic(expected = "feature count overflow")]
fn test_feature_count_overflow_is_rejected_by_constructor() {
    OdessHasher::new(7, IndexType::SuperFeatured(SuperFeatureConfig::new(usize::MAX, 2)));
}
