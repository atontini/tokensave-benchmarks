//! Latency and metric statistics recorder.
//!
//! Failed or invalid operations are recorded separately and NEVER included in
//! latency percentiles, means, or throughput calculations.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Minimum number of successful samples for p99 to be considered reliable.
pub const MIN_SAMPLES_FOR_P99: usize = 100;

/// Minimum number of successful samples for p95 to be distinct from max.
pub const MIN_SAMPLES_FOR_P95: usize = 20;

/// Records successful timing samples and explicit failure reasons separately.
#[derive(Debug, Default, Clone)]
pub struct Recorder {
    samples: Vec<Duration>,
    errors: Vec<String>,
}

impl Recorder {
    pub fn with_capacity(n: usize) -> Self {
        Self {
            samples: Vec::with_capacity(n),
            errors: Vec::new(),
        }
    }

    /// Records one successful timed operation.
    pub fn record(&mut self, elapsed: Duration) {
        self.samples.push(elapsed);
    }

    /// Records a failed or incorrect operation. Its duration is never added to
    /// timing statistics.
    pub fn fail(&mut self, reason: String) {
        self.errors.push(reason);
    }

    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    pub fn samples_us(&self) -> Vec<f64> {
        self.samples
            .iter()
            .map(|d| d.as_secs_f64() * 1e6)
            .collect()
    }

    pub fn summary(&self) -> Summary {
        Summary::from_samples(&self.samples, self.errors.len())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub samples: usize,
    pub errors: usize,
    pub min_us: f64,
    pub mean_us: f64,
    pub stdev_us: f64,
    pub p50_us: f64,
    pub p95_us: f64,
    pub p99_us: f64,
    pub max_us: f64,
    /// Successful operations per second of summed operation time
    /// (sequential, single client).
    pub ops_per_sec: f64,
    pub p95_reliable: bool,
    pub p99_reliable: bool,
}

impl Summary {
    pub fn from_samples(samples: &[Duration], errors: usize) -> Self {
        let mut us: Vec<f64> = samples.iter().map(|d| d.as_secs_f64() * 1e6).collect();
        us.sort_by(f64::total_cmp);
        let n = us.len();
        let total: f64 = us.iter().sum();
        let mean = if n == 0 { 0.0 } else { total / n as f64 };
        let var = if n < 2 {
            0.0
        } else {
            us.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64
        };
        Self {
            samples: n,
            errors,
            min_us: us.first().copied().unwrap_or(0.0),
            mean_us: mean,
            stdev_us: var.sqrt(),
            p50_us: percentile(&us, 50.0),
            p95_us: percentile(&us, 95.0),
            p99_us: percentile(&us, 99.0),
            max_us: us.last().copied().unwrap_or(0.0),
            ops_per_sec: if total > 0.0 {
                n as f64 / (total / 1e6)
            } else {
                0.0
            },
            p95_reliable: n >= MIN_SAMPLES_FOR_P95,
            p99_reliable: n >= MIN_SAMPLES_FOR_P99,
        }
    }
}

/// Nearest-rank percentile of an ascending slice (0.0 when empty).
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// Median with interpolation for even sample counts.
pub(crate) fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    Some((sorted[(sorted.len() - 1) / 2] + sorted[sorted.len() / 2]) / 2.0)
}

/// Seeded Fisher–Yates shuffle using SplitMix64 for a stable random sequence.
pub(crate) fn shuffle<T>(values: &mut [T], seed: u64) {
    let mut state = seed;
    for i in (1..values.len()).rev() {
        state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d049bb133111eb);
        values.swap(i, ((mixed ^ (mixed >> 31)) % (i as u64 + 1)) as usize);
    }
}
