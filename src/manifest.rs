//! Reproducibility manifest recorded with every benchmark run.

use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokensave_core::db::migrations::read_schema_version;
use tokensave_core::host as core_host;
use tokensave_core::tokensave::{current_timestamp, TokenSave};

fn format_rfc3339(unix_secs: i64) -> String {
    let days = unix_secs.div_euclid(86_400);
    let secs_of_day = unix_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    // Howard Hinnant's civil-from-days algorithm (UTC).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

use crate::host;

pub const RESULT_SCHEMA: &str = "tokensave-benchmarks/1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildInfo {
    pub bench_version: String,
    pub core_version: String,
    pub mcp_version: String,
    pub host_version: String,
    pub rustc_version: String,
    pub cargo_lock_sha256: String,
    pub feature_tier: String,
    pub build_profile: String,
    pub opt_level: String,
    pub target: String,
    pub db_backend: String,
    pub db_backend_kind: String,
    pub libsql_version: String,
    pub extraction_mode: String,
    /// `registry`, `git` or `path` (a local override such as the
    /// workspace's `patch.crates-io` config).
    #[serde(default)]
    pub core_source: String,
    /// Git commit for a `git` source, or `TOKENSAVE_BENCH_CORE_REVISION` at
    /// build time for a `path` override; empty when unknown.
    #[serde(default)]
    pub core_revision: String,
    #[serde(default)]
    pub mcp_source: String,
    #[serde(default)]
    pub mcp_revision: String,
    #[serde(default)]
    pub core_repository: String,
    #[serde(default)]
    pub mcp_repository: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub os: String,
    pub kernel: Option<String>,
    pub arch: String,
    pub cpu_brand: Option<String>,
    pub logical_cpus: usize,
    pub total_memory_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionInfo {
    /// `"native"` (in-process `tokensave-core` / `tokensave-mcp`) or `"external"`.
    pub mode: String,
    pub external_binary: Option<String>,
    pub external_version: Option<String>,
    pub external_sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetRevision {
    pub name: String,
    pub source: String,
    pub git_ref: Option<String>,
    pub commit: Option<String>,
    pub tracked_files: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunManifest {
    pub schema: String,
    pub suite: String,
    pub timestamp_unix: i64,
    pub timestamp_utc: String,
    pub bench_repo_commit: Option<String>,
    pub bench_repo_dirty: Option<bool>,
    pub build: BuildInfo,
    pub sqlite_version: Option<String>,
    pub db_schema_version: Option<u32>,
    pub hardware: HardwareInfo,
    pub execution: ExecutionInfo,
    pub cpu_usage_profile: String,
    pub memory_usage_profile: String,
    pub cache_state: String,
    pub random_seed: Option<u64>,
    pub warmup_count: usize,
    pub repetition_count: usize,
    pub datasets: Vec<DatasetRevision>,
    pub methodology_disclosures: Vec<String>,
}

impl BuildInfo {
    pub fn current() -> Self {
        Self {
            bench_version: env!("CARGO_PKG_VERSION").to_string(),
            core_version: core_host::CORE_VERSION.to_string(),
            mcp_version: tokensave_mcp::VERSION.to_string(),
            host_version: core_host::version().to_string(),
            rustc_version: env!("TOKENSAVE_BENCH_RUSTC_VERSION").to_string(),
            cargo_lock_sha256: env!("TOKENSAVE_BENCH_CARGO_LOCK_SHA256").to_string(),
            feature_tier: env!("TOKENSAVE_BENCH_FEATURE_TIER").to_string(),
            build_profile: env!("TOKENSAVE_BENCH_BUILD_PROFILE").to_string(),
            opt_level: env!("TOKENSAVE_BENCH_OPT_LEVEL").to_string(),
            target: env!("TOKENSAVE_BENCH_TARGET").to_string(),
            db_backend: env!("TOKENSAVE_BENCH_LIBSQL_BACKEND").to_string(),
            db_backend_kind: env!("TOKENSAVE_BENCH_LIBSQL_BACKEND_KIND").to_string(),
            libsql_version: env!("TOKENSAVE_BENCH_LIBSQL_VERSION").to_string(),
            extraction_mode: host::extraction_mode().to_string(),
            core_source: env!("TOKENSAVE_BENCH_CORE_SOURCE").to_string(),
            core_revision: env!("TOKENSAVE_BENCH_CORE_REVISION").to_string(),
            mcp_source: env!("TOKENSAVE_BENCH_MCP_SOURCE").to_string(),
            mcp_revision: env!("TOKENSAVE_BENCH_MCP_REVISION").to_string(),
            core_repository: env!("TOKENSAVE_BENCH_CORE_REPOSITORY").to_string(),
            mcp_repository: env!("TOKENSAVE_BENCH_MCP_REPOSITORY").to_string(),
        }
    }
}

impl HardwareInfo {
    pub fn collect() -> Self {
        let sys = sysinfo::System::new_with_specifics(
            sysinfo::RefreshKind::new()
                .with_memory(sysinfo::MemoryRefreshKind::new().with_ram())
                .with_cpu(sysinfo::CpuRefreshKind::new()),
        );
        let cpu_brand = sys.cpus().first().map(|c| c.brand().trim().to_string());
        Self {
            os: sysinfo::System::long_os_version()
                .unwrap_or_else(|| std::env::consts::OS.to_string()),
            kernel: sysinfo::System::kernel_version(),
            arch: std::env::consts::ARCH.to_string(),
            cpu_brand,
            logical_cpus: sys.cpus().len(),
            total_memory_bytes: sys.total_memory(),
        }
    }
}

pub fn git_stdout(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn file_sha256(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Some(hex::encode(hasher.finalize()))
}

pub async fn query_db_info(cg: &TokenSave) -> (Option<String>, Option<u32>) {
    let sqlite_version = match cg
        .db()
        .conn()
        .query("SELECT sqlite_version()", ())
        .await
    {
        Ok(mut rows) => rows
            .next()
            .await
            .ok()
            .flatten()
            .and_then(|row| row.get::<String>(0).ok()),
        Err(_) => None,
    };
    let schema_version = read_schema_version(cg.db().conn()).await.ok();
    (sqlite_version, schema_version)
}

pub fn detect_external_execution(binary: &Path) -> ExecutionInfo {
    let version = Command::new(binary)
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let sha256 = file_sha256(binary);
    ExecutionInfo {
        mode: "external".to_string(),
        external_binary: Some(binary.display().to_string()),
        external_version: version,
        external_sha256: sha256,
    }
}

pub fn native_execution() -> ExecutionInfo {
    ExecutionInfo {
        mode: "native".to_string(),
        external_binary: None,
        external_version: None,
        external_sha256: None,
    }
}

pub fn build_manifest(
    suite: &str,
    execution: ExecutionInfo,
    sqlite_version: Option<String>,
    db_schema_version: Option<u32>,
    cpu_usage_profile: &str,
    cache_state: &str,
    random_seed: Option<u64>,
    warmup_count: usize,
    repetition_count: usize,
    datasets: Vec<DatasetRevision>,
    mut disclosures: Vec<String>,
) -> RunManifest {
    let ts = current_timestamp();
    let repo_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let prepared_commit = env!("TOKENSAVE_BENCH_BENCH_REPO_COMMIT");
    let (bench_repo_commit, bench_repo_dirty) = if prepared_commit.is_empty() {
        (
            git_stdout(repo_dir, &["rev-parse", "HEAD"]),
            git_stdout(repo_dir, &["status", "--porcelain"]).map(|s| !s.is_empty()),
        )
    } else {
        (
            Some(prepared_commit.to_owned()),
            env!("TOKENSAVE_BENCH_BENCH_REPO_DIRTY").parse().ok(),
        )
    };
    let build = BuildInfo::current();

    if execution.mode == "native" && build.extraction_mode == "in-process" {
        disclosures.push(
            "Native tokensave-bench runs extraction in-process (Rayon) because \
             tokensave-core gates subprocess workers on executable stem == 'tokensave'."
                .to_string(),
        );
    }

    RunManifest {
        schema: RESULT_SCHEMA.to_string(),
        suite: suite.to_string(),
        timestamp_unix: ts,
        timestamp_utc: format_rfc3339(ts),
        bench_repo_commit,
        bench_repo_dirty,
        build,
        sqlite_version,
        db_schema_version,
        hardware: HardwareInfo::collect(),
        execution,
        cpu_usage_profile: cpu_usage_profile.to_string(),
        memory_usage_profile: "balanced".to_string(),
        cache_state: cache_state.to_string(),
        random_seed,
        warmup_count,
        repetition_count,
        datasets,
        methodology_disclosures: disclosures,
    }
}
