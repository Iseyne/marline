# Marline metrics

`marline_metrics` records latency for instrumented stages in Marline. It
keeps aggregates in a fixed amount of memory. Each `MetricsBatch` collects
measurements locally and merges them into the recorder when dropped.

## Add the dependency

To use the recorder on its own, add `marline_metrics` to your `Cargo.toml`:

```toml
[dependencies]
marline_metrics = { path = "../marline_metrics" }
```

Enable the `runtime-metrics` feature on `marline_scrub` to use
`SBCScrubber::with_metrics`:

```toml
[dependencies]
marline_scrub = { path = "../marline_scrub", features = ["runtime-metrics"] }
marline_metrics = { path = "../marline_metrics" }
```

If your application needs to build with and without instrumentation, expose
a feature that enables both dependencies' metrics support:

```toml
[dependencies]
marline_scrub = { path = "../marline_scrub", default-features = false }
marline_metrics = { path = "../marline_metrics", optional = true }

[features]
default = []
runtime-metrics = ["dep:marline_metrics", "marline_scrub/runtime-metrics"]
```

Gate uses of `MetricsRecorder` and `SBCScrubber::with_metrics` with
`#[cfg(feature = "runtime-metrics")]`. The workspace binary enables this
feature by default. Pass `--no-default-features` to build it without
instrumentation.

## Add a stage

Append new variants to the end of `Stage`, update `Stage::ALL` and its
array length, and assign each variant a stable name in `Stage::as_str()`.
For example, `MyFeatureLookup` could use `my_pipeline.feature_lookup`.
Add a test for the name and, where applicable, for recording samples.

Variant discriminants index the aggregate array and the enabled-stage
bitmask. Keep the order of `Stage::ALL` consistent with the discriminants
and the stage count at or below 64. Stage names appear in CSV and JSON
exports, so changing a published name requires updating downstream tools
and data.

## Instrument an operation

Use `MetricsBatch::measure` to time an operation that fits in a closure:

```rust
use marline_metrics::{MetricsRecorder, Stage};

let recorder = MetricsRecorder::enabled_all();
{
    let mut batch = recorder.batch();

    let result = batch.measure(Stage::PalantirFingerprintLookup, || {
        lookup_fingerprint()
    });

    assert_eq!(result, None);
}

assert_eq!(recorder.snapshot().stages()[0].count(), 1);

fn lookup_fingerprint() -> Option<u64> {
    None
}
```

For a timer that spans several expressions or an operation that may return
an error, check whether the stage is enabled before starting the timer.
Record the elapsed time before propagating the result:

```rust
use std::time::Instant;

use marline_metrics::{MetricsRecorder, Stage};

fn example(recorder: &MetricsRecorder) -> std::io::Result<()> {
    let mut batch = recorder.batch();
    let enabled = recorder.is_enabled(Stage::PalantirCompression);
    let start = enabled.then(Instant::now);

    let result = compress_data();

    if let Some(start) = start {
        // Record even if the stage was disabled after the timer started.
        batch.record_unconditionally(Stage::PalantirCompression, start.elapsed());
    }

    // Merge the samples before the caller takes a snapshot.
    drop(batch);
    result?;
    Ok(())
}

fn compress_data() -> std::io::Result<()> {
    Ok(())
}

let recorder = MetricsRecorder::enabled_all();
example(&recorder).unwrap();
assert_eq!(recorder.snapshot().stages()[0].count(), 1);
```

Choose the method based on when the stage setting should be checked.

- `measure(stage, operation)` checks the setting when the operation starts. It always runs the operation.
- `record(stage, duration)` checks the setting when the duration is recorded.
- `record_unconditionally(stage, duration)` skips the check. Use it when the operation already checked `is_enabled()` before starting the timer.

To report unattributed time, record a separate stage for the total duration
minus the sum of non-overlapping child intervals.

## Read results

Cloned recorders share the same state. With the `runtime-metrics` feature
enabled, pass a clone to `scrubber.with_metrics(recorder.clone())` before
running the pipeline.

Read the aggregates after the batch has been dropped:

```rust
use std::time::Duration;

use marline_metrics::{MetricsRecorder, Stage};

let recorder = MetricsRecorder::disabled();
recorder.set_enabled(Stage::SbcHashing, true);
{
    let mut batch = recorder.batch();
    batch.record(Stage::SbcHashing, Duration::from_millis(2));
}

let snapshot = recorder.snapshot();
assert_eq!(snapshot.stages().len(), 1);
let metric = &snapshot.stages()[0];
assert_eq!(metric.stage(), Stage::SbcHashing);
assert_eq!(metric.count(), 1);
assert_eq!(metric.total(), Duration::from_millis(2));
```

Cargo checks the Rust examples in this guide with
`cargo test --doc -p marline_metrics`.

| API | Purpose |
| --- | --- |
| `MetricsRecorder::disabled()` | Create a recorder with all stages disabled. This is also the default. |
| `MetricsRecorder::enabled_all()` | Enable all stages defined by this crate version. |
| `set_enabled(stage, bool)` | Toggle one stage, including during a run. |
| `set_all_enabled(bool)` | Toggle all stages. |
| `is_enabled(stage)` | Check whether to start a new measurement. |
| `batch()` | Create a local measurement batch. |
| `snapshot()` | Read a consistent snapshot of accumulated metrics. |
| `clear()` | Reset aggregates while keeping the enabled stages. Outstanding batches are discarded when dropped. |

`StageMetrics` exposes `count()`, `total()`, `average()`, `min()`, `max()`
and approximate `p50()`, `p90()` and `p99()` values. Percentiles use the
upper bounds of a fixed-size histogram's buckets.

A snapshot includes only stages with recorded samples. Drop outstanding
batches before calling `snapshot()` to include their samples. After
`clear()`, batches created before the reset no longer contribute samples.
New batches aggregate as usual.

The `marline` binary records samples when `MARLINE_METRICS` is set. For a
stage with one sample, it prints the measured duration, leaves the
percentile fields blank in `stage_metrics.csv` and writes `null` in
`stage_metrics.json`. To compile the binary without instrumentation, use
`cargo run -p marline --no-default-features`.
