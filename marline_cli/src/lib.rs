//! Command-line arguments for the Marline and Palantir benchmarks.

use std::path::PathBuf;

use clap::{CommandFactory, FromArgMatches, Parser, ValueEnum};

/// Benchmark regime.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Regime {
    Regime1,
    Regime2,
    /// Original full-tree benchmark over the Linux 3.x to 4.x version chain.
    ReleaseChain,
}

/// Delta encoder kind accepted on the command line.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum EncoderKind {
    Gdelta,
    Xdelta,
    Ddelta,
    Zdelta,
}

impl EncoderKind {
    /// Returns the canonical encoder name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Gdelta => "gdelta",
            Self::Xdelta => "xdelta",
            Self::Ddelta => "ddelta",
            Self::Zdelta => "zdelta",
        }
    }
}

/// Parsed arguments of the `palantir_metrics` command.
#[derive(Parser, Debug)]
#[command(
    name = "palantir_metrics",
    about = "Palantir kernel-dataset benchmark runner (regime1: full-tree windows, regime2: uniform slices)"
)]
pub struct Cli {
    /// Benchmark regime.
    #[arg(long, value_enum, default_value_t = Regime::Regime2)]
    pub regime: Regime,
    /// Dataset root directory.
    #[arg(long, default_value = "/home/maxllon/pornfolder/linuxes")]
    pub root: PathBuf,
    /// Selected kernel versions.
    #[arg(long, value_delimiter = ',')]
    pub versions: Vec<String>,
    /// Selected version windows.
    #[arg(long, value_delimiter = ',')]
    pub windows: Vec<String>,
    /// Selected tier configurations.
    #[arg(long, value_delimiter = ',')]
    pub tiers: Vec<String>,
    /// Selected delta encoders.
    #[arg(long, alias = "codecs", value_enum, value_delimiter = ',', default_value = "gdelta")]
    pub encoders: Vec<EncoderKind>,
    /// Sampling rate.
    #[arg(long, default_value_t = 7)]
    pub sampling_rate: u64,
    /// Minimum Jaccard thresholds.
    #[arg(long, value_delimiter = ',')]
    pub min_jaccard: Vec<f64>,
    /// Maximum document-frequency values.
    #[arg(long, value_delimiter = ',')]
    pub max_df: Vec<usize>,
    /// Rare-first flags.
    #[arg(long, value_delimiter = ',')]
    pub rare_first: Vec<bool>,
    /// Fingerprint metric thresholds.
    #[arg(long, value_delimiter = ',')]
    pub fp_metric_threshold: Vec<u8>,
    /// Minimum CDC chunk size.
    #[arg(long, default_value_t = 8192)]
    pub cdc_min: usize,
    /// Average CDC chunk size.
    #[arg(long, default_value_t = 32768)]
    pub cdc_avg: usize,
    /// Maximum CDC chunk size.
    #[arg(long, default_value_t = 65536)]
    pub cdc_max: usize,
    /// Random seed.
    #[arg(long, default_value = "0", value_parser = parse_seed)]
    pub seed: u64,
    /// Whether extraction is disabled.
    #[arg(long)]
    pub no_extract: bool,
    /// Output path.
    #[arg(long)]
    pub out: PathBuf,
}

/// Parses the command line into [`Cli`].
pub fn parse_cli() -> Cli {
    let matches = Cli::command().get_matches();
    let mut cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    if matches!(cli.regime, Regime::ReleaseChain)
        && matches.value_source("root") == Some(clap::parser::ValueSource::DefaultValue)
    {
        cli.root = std::env::var_os("MARLINE_DATA_DIR").map_or_else(
            || std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(".marline"),
            PathBuf::from,
        );
    }
    cli
}

/// Parsed arguments of the `marline` command.
#[derive(Parser, Debug)]
#[command(name = "marline", about = "Benchmark FastCDC and SpeedSketch deduplication")]
pub struct MarlineCli {
    /// Minimum FastCDC chunk size in bytes.
    #[arg(long)]
    pub cdc_min: usize,
    /// Target average FastCDC chunk size in bytes.
    #[arg(long)]
    pub cdc_avg: usize,
    /// Maximum FastCDC chunk size in bytes.
    #[arg(long)]
    pub cdc_max: usize,
    /// Number of set bits in each SpeedSketch feature mask.
    #[arg(long)]
    pub feature_popcount: u32,
    /// Number of set bits in each SpeedSketch bloom mask.
    #[arg(long)]
    pub bloom_popcount: u32,
    /// Seed for generating the SpeedSketch masks, in decimal or hexadecimal.
    #[arg(long, value_parser = parse_seed)]
    pub mask_seed: u64,
    /// Store Gdelta instructions without Zstd compression.
    #[arg(long)]
    pub no_zstd: bool,
}

/// Parses the command line into [`MarlineCli`].
pub fn parse_marline_cli() -> MarlineCli {
    MarlineCli::parse()
}

fn parse_seed(raw: &str) -> Result<u64, String> {
    let s = raw.trim();
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).map_err(|e| e.to_string())
    } else {
        s.parse::<u64>().map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    const ARGS: [&str; 13] = [
        "marline",
        "--cdc-min",
        "4096",
        "--cdc-avg",
        "16384",
        "--cdc-max",
        "131072",
        "--feature-popcount",
        "9",
        "--bloom-popcount",
        "6",
        "--mask-seed",
        "0x12",
    ];

    #[test]
    fn test_marline_cli_parses_explicit_chunk_sizes_and_masks() {
        let cli = MarlineCli::try_parse_from(ARGS).unwrap();
        assert_eq!((cli.cdc_min, cli.cdc_avg, cli.cdc_max), (4096, 16384, 131072));
        assert_eq!((cli.feature_popcount, cli.bloom_popcount, cli.mask_seed), (9, 6, 18));
    }

    #[test]
    fn test_marline_cli_requires_each_setting() {
        for missing in (1..ARGS.len()).step_by(2) {
            let mut args = ARGS.to_vec();
            args.drain(missing..missing + 2);
            let err = MarlineCli::try_parse_from(args).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
        }
    }

    #[test]
    fn test_marline_cli_enables_zstd_by_default() {
        assert!(!MarlineCli::try_parse_from(ARGS).unwrap().no_zstd);
        assert!(MarlineCli::try_parse_from(ARGS.into_iter().chain(["--no-zstd"])).unwrap().no_zstd);
    }
}
