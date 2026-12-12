use marline_palantir::sf_generator::{PalantirHasher, SuperFeatureGenerator};
use marline_palantir::types::Chunk;
use marline_palantir::utils::lcm_vec;

fn sample_chunk(len: usize) -> Chunk {
    // The fixed nonzero seed reproduces the input. Xorshift would leave zero unchanged.
    const FIXTURE_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut v = Vec::with_capacity(len);
    let mut x = FIXTURE_SEED;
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
#[should_panic(expected = "tier_list must be non-empty, contain no zeros")]
fn test_zero_tier_is_rejected_by_constructor() {
    PalantirHasher::new(7, vec![4, 0]);
}

#[test]
#[should_panic(expected = "sampling_rate must be < 64")]
fn test_sampling_rate_64_is_rejected_by_constructor() {
    PalantirHasher::new(64, vec![4, 3, 2]);
}

#[test]
#[should_panic(expected = "tier_list must not be empty")]
fn test_empty_tier_list_is_rejected_by_constructor() {
    PalantirHasher::new(7, vec![]);
}

#[test]
#[should_panic(expected = "features_num must be > 0")]
fn test_zero_feature_count_is_rejected_by_constructor() {
    PalantirHasher::with_features_num(7, vec![4, 3, 2], 0);
}
