<div align="center">

# 🧹 Marline

**Advanced Similarity-Based Chunking for Efficient Data Deduplication**
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org/)
[![Build Status](https://github.com/SBC-avangard/marline/workflows/Rust/badge.svg)](.github/workflows/rust.yml)

[Documentation](https://docs.rs/marline) | [Quick Start](#quick-start) | [Contributing](#contributing)

</div>

---

## ✨ Features

Marline is a high-performance Rust library implementing **Similarity-Based Chunking (SBC)** algorithms for advanced data deduplication. Built on top of [ChunkFS](https://github.com/Piletskii-Oleg/chunkfs), it provides:

- 🎯 **Multiple Delta Encoders**: Gdelta, Xdelta, Zdelta, and Levenshtein encoders for optimal compression
- 📊 **Advanced Clustering**: Graph-based and equality clustering algorithms
- 🔐 **Robust Hashing**: Aronovich and Odess hashers for efficient similarity detection
- ⚡ **High Performance**: Parallel processing with Rayon for maximum throughput
- 🧩 **Modular Design**: Pluggable components for custom implementations
- 📈 **Deduplication Metrics**: Built-in CDC and SBC deduplication ratio tracking

## 📦 Installation

The workspace requires Rust 1.85 or newer because `marline_sketcher` uses Rust 2024. The workspace build with all features and the Quick Start doctest were verified on Rust 1.85.0 on Linux with the locally resolved dependencies.

To use the SBC pipeline from another project, add these dependencies to your `Cargo.toml`:

```toml
[dependencies]
marline_scrub = { git = "https://github.com/SBC-avangard/marline.git" }
marline_sketcher = { git = "https://github.com/SBC-avangard/marline.git" }
chunkfs = { git = "https://github.com/Piletskii-Oleg/chunkfs.git", features = ["chunkers", "hashers"] }
```

## Quick Start

```rust
use chunkfs::chunkers::{FastChunker, SizeParams};
use chunkfs::hashers::Sha256Hasher;
use chunkfs::FileSystem;
use marline_scrub::clusterer::EqClusterer;
use marline_scrub::decoder::GdeltaDecoder;
use marline_scrub::encoder::GdeltaEncoder;
use marline_scrub::{SBCMap, SBCScrubber};
use marline_sketcher::SpeedSketchHasher;
use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    let data = vec![10; 128 * 1024];
    let chunk_size = SizeParams::new(16 * 1024, 32 * 1024, 64 * 1024);
    let scrubber = SBCScrubber::new(
        SpeedSketchHasher::new(),
        EqClusterer::new(0),
        GdeltaEncoder::new(false),
    );
    let mut fs = FileSystem::new_with_scrubber(
        HashMap::new(),
        SBCMap::new(GdeltaDecoder::new(false)),
        Box::new(scrubber),
        Sha256Hasher::default(),
    );

    let mut file = fs.create_file("example".to_string(), FastChunker::new(chunk_size))?;
    fs.write_to_file(&mut file, &data)?;
    fs.close_file(file)?;

    fs.scrub()?;

    let file = fs.open_file_readonly("example")?;
    let restored = fs.read_file_complete(&file)?;
    assert!(restored == data, "scrub must preserve the file contents");
    Ok(())
}
```

Cargo runs this example with `cargo test --doc -p marline_scrub`.

## 🏗️ Architecture

| Crate                                          | Role                                                                                                           |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| [`marline`](marline/)                          | Example application and benchmark driver.                                                                      |
| [`marline_scrub`](marline_scrub/)              | SBC pipeline for clustering similar chunks, encoding differences, and restoring data.                          |
| [`marline_sketcher`](marline_sketcher/)        | Similarity sketches, including Aronovich, Odess, SpeedSketch, and Broder's method.                             |
| [`marline_index`](marline_index/README.md)     | Sketch-based similarity search with linear and inverted indexes.                                               |
| [`marline_palantir`](marline_palantir/)        | Palantir pipeline with hierarchical super-features, fingerprint and similarity tables, and benchmark binaries. |
| [`marline_metrics`](marline_metrics/README.md) | Runtime measurements for instrumented stages.                                                                  |
| [`marline_delta`](marline_delta/)              | Shared delta-encoding utilities.                                                                               |

## 🔧 Configuration

### Encoders

| Encoder              | Description            | Use Case               |
| -------------------- | ---------------------- | ---------------------- |
| `GdeltaEncoder`      | General delta encoding | Most scenarios         |
| `XdeltaEncoder`      | Xdelta algorithm       | Binary data            |
| `ZdeltaEncoder`      | Compressed delta       | High compression needs |
| `LevenshteinEncoder` | Edit distance based    | Text data              |

### Clusterers

| Clusterer        | Description               | Performance   |
| ---------------- | ------------------------- | ------------- |
| `GraphClusterer` | Graph-based clustering    | High accuracy |
| `EqClusterer`    | Equality-based clustering | Fast, simple  |

### Hashers

| Hasher              | Description                            |
| ------------------- | -------------------------------------- |
| `AronovichHasher`   | Similarity-based hash                  |
| `OdessHasher`       | Sketching with content-defined sampling |
| `SpeedSketchHasher` | Similarity sketch used in Quick Start  |

## 📊 Benchmark and metrics

Run the example benchmark with stage timings enabled:

```bash
MARLINE_METRICS=1 cargo run --release -p marline --bin marline
```

The example uses a synthetic buffer of 10 MiB of zeros. It writes
`measurements_2.csv` with timings and deduplication ratios. With
`MARLINE_METRICS` set, it also writes `stage_metrics.csv` and
`stage_metrics.json` in the current directory. See the
[metrics guide](marline_metrics/README.md) for the recorded stages.

## 🧪 Testing

Build all workspace crates and run the test suite:

```bash
cargo build --workspace --all-features
cargo test --workspace
```

To run only the `marline_scrub` documentation tests, including the Quick Start:

```bash
cargo test --doc -p marline_scrub
```

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 📝 License

This project is licensed under the Apache 2.0 License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built on top of [ChunkFS](https://github.com/Piletskii-Oleg/chunkfs)
- Inspired by research in similarity-based deduplication
- Thanks to all contributors

## 📚 Resources

- [ChunkFS Documentation](https://github.com/Piletskii-Oleg/chunkfs)

---

<div align="center">

**Built with ❤️ in Rust**

[⬆ Back to top](#-marline)

</div>
