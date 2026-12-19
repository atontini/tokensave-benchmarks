//! Captures build-time reproducibility metadata:
//! - rustc version
//! - Cargo.lock SHA-256 and resolved libsql/core/mcp versions
//! - Active libSQL backend (patched vendored vs published crates.io registry)
//! - Active language tier and optimization settings

use std::path::Path;
use std::process::Command;

fn main() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lock_path = manifest_dir.join("Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock_path.display());
    println!("cargo:rerun-if-env-changed=TOKENSAVE_BENCH_LIBSQL_PATCHED");

    let rustc_version = Command::new(std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into()))
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=TOKENSAVE_BENCH_RUSTC_VERSION={rustc_version}");

    let opt_level = std::env::var("OPT_LEVEL").unwrap_or_else(|_| "unknown".into());
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "unknown".into());
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=TOKENSAVE_BENCH_OPT_LEVEL={opt_level}");
    println!("cargo:rustc-env=TOKENSAVE_BENCH_BUILD_PROFILE={profile}");
    println!("cargo:rustc-env=TOKENSAVE_BENCH_TARGET={target}");

    let lock_text = std::fs::read_to_string(&lock_path).unwrap_or_default();
    let lock_hash = if lock_text.is_empty() {
        "unlocked".to_string()
    } else {
        simple_sha256_hex(lock_text.as_bytes())
    };
    println!("cargo:rustc-env=TOKENSAVE_BENCH_CARGO_LOCK_SHA256={lock_hash}");

    let (libsql_version, libsql_source_is_registry) = inspect_lock_package(&lock_text, "libsql");
    let env_patched = std::env::var("TOKENSAVE_BENCH_LIBSQL_PATCHED")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    // Determine whether the vendored patched libsql or published registry crate is active.
    let backend = if env_patched || (!lock_text.is_empty() && !libsql_source_is_registry) {
        format!("libsql-{libsql_version}-patched-vendored")
    } else {
        format!("libsql-{libsql_version}-registry")
    };
    let backend_kind = if env_patched || (!lock_text.is_empty() && !libsql_source_is_registry) {
        "patched"
    } else {
        "registry"
    };
    println!("cargo:rustc-env=TOKENSAVE_BENCH_LIBSQL_VERSION={libsql_version}");
    println!("cargo:rustc-env=TOKENSAVE_BENCH_LIBSQL_BACKEND={backend}");
    println!("cargo:rustc-env=TOKENSAVE_BENCH_LIBSQL_BACKEND_KIND={backend_kind}");

    let revisions_path = manifest_dir.join(".source-revisions");
    if revisions_path.is_file() {
        println!("cargo:rerun-if-changed={}", revisions_path.display());
    }
    let revisions = std::fs::read_to_string(revisions_path).unwrap_or_default();
    let prepared = |key: &str| {
        revisions
            .lines()
            .filter_map(|line| line.split_once('='))
            .find_map(|(name, value)| (name == key).then_some(value))
    };
    for key in [
        "CORE_REPOSITORY",
        "MCP_REPOSITORY",
        "BENCH_REPO_COMMIT",
        "BENCH_REPO_DIRTY",
    ] {
        let value = prepared(key).unwrap_or_default();
        println!("cargo:rustc-env=TOKENSAVE_BENCH_{key}={value}");
    }

    // Where tokensave-core and tokensave-mcp come from, so a run against a
    // local checkout or a Git revision is not mistaken for the published
    // crate of the same version. A path override has no revision in the
    // lockfile: pass it through TOKENSAVE_BENCH_<CRATE>_REVISION.
    for (crate_name, key) in [("tokensave-core", "CORE"), ("tokensave-mcp", "MCP")] {
        let env_name = format!("TOKENSAVE_BENCH_{key}_REVISION");
        println!("cargo:rerun-if-env-changed={env_name}");
        let (source, lock_revision) = lock_source(&lock_text, crate_name);
        let revision_key = format!("{key}_REVISION");
        let revision = prepared(&revision_key)
            .map(str::to_owned)
            .or_else(|| {
                std::env::var(&env_name)
                    .ok()
                    .filter(|v| !v.trim().is_empty())
            })
            .or(lock_revision)
            .unwrap_or_default();
        println!("cargo:rustc-env=TOKENSAVE_BENCH_{key}_SOURCE={source}");
        println!("cargo:rustc-env=TOKENSAVE_BENCH_{key}_REVISION={revision}");
    }

    let tier = if std::env::var("CARGO_FEATURE_FULL").is_ok() {
        "full"
    } else if std::env::var("CARGO_FEATURE_MEDIUM").is_ok() {
        "medium"
    } else {
        "lite"
    };
    println!("cargo:rustc-env=TOKENSAVE_BENCH_FEATURE_TIER={tier}");
}

/// `registry`, `git` or `path` (a lockfile package with no `source`), and
/// the Git commit a `git+...#<sha>` source pins.
fn lock_source(lock: &str, name: &str) -> (String, Option<String>) {
    let target = format!("name = \"{name}\"");
    for block in lock.split("[[package]]") {
        if !block.lines().map(str::trim).any(|l| l == target) {
            continue;
        }
        for line in block.lines().map(str::trim) {
            if let Some(source) = line.strip_prefix("source = ") {
                let source = source.trim_matches('"');
                if source.starts_with("registry+") || source.starts_with("sparse+") {
                    return ("registry".to_string(), None);
                }
                if source.starts_with("git+") {
                    let revision = source.rsplit_once('#').map(|(_, sha)| sha.to_string());
                    return ("git".to_string(), revision);
                }
                return (source.to_string(), None);
            }
        }
        return ("path".to_string(), None);
    }
    ("unknown".to_string(), None)
}

fn inspect_lock_package(lock: &str, name: &str) -> (String, bool) {
    let target = format!("name = \"{name}\"");
    for block in lock.split("[[package]]") {
        let mut lines = block.lines().map(str::trim);
        if lines.any(|l| l == target) {
            let mut version = "unknown".to_string();
            let mut is_registry = false;
            for line in block.lines().map(str::trim) {
                if let Some(v) = line.strip_prefix("version = ") {
                    version = v.trim_matches('"').to_string();
                } else if line.starts_with("source = \"registry+") {
                    is_registry = true;
                }
            }
            return (version, is_registry);
        }
    }
    ("0.10.0".to_string(), true)
}

/// Self-contained SHA-256 (FIPS 180-4) so `build.rs` needs no build-dependencies.
fn simple_sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}
