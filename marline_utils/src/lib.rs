//! Shared constants and helpers for Marline crates.

/// One kibibyte (1024 bytes).
pub const KB: usize = 1024;
/// One mebibyte (1024 KiB).
pub const MB: usize = 1024 * KB;

/// Generates reproducible 64-bit coefficients from a seed using SplitMix64.
pub fn splitmix64_coefficients(count: usize, seed: u64) -> Vec<u64> {
    // Constants from the reference implementation: https://prng.di.unimi.it/splitmix64.c.
    const STATE_INCREMENT: u64 = 0x9E37_79B9_7F4A_7C15;
    const FIRST_MIX_MULTIPLIER: u64 = 0xBF58_476D_1CE4_E5B9;
    const SECOND_MIX_MULTIPLIER: u64 = 0x94D0_49BB_1331_11EB;

    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state.wrapping_add(STATE_INCREMENT);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(FIRST_MIX_MULTIPLIER);
            z = (z ^ (z >> 27)).wrapping_mul(SECOND_MIX_MULTIPLIER);
            z ^ (z >> 31)
        })
        .collect()
}
