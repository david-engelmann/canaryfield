//! Reproducible throughput benchmark for canaryfield pure-memory AST scanning,
//! seed-pack serialization, and parallel scratch-copy gate evaluation.

use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use canaryfield::{
    run_with_options, scan_source_str, seed_pack_text, RunOptions, RunRequest, SEEDS,
};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sample_path = root.join("examples/demo-project/sample.py");
    let sample_source =
        std::fs::read_to_string(&sample_path).expect("examples/demo-project/sample.py reads");

    println!(
        "canaryfield v{} benchmark ({} registered seeds)",
        env!("CARGO_PKG_VERSION"),
        SEEDS.len()
    );

    // 1. Seed pack serialization latency
    let warm_pack = seed_pack_text();
    black_box(&warm_pack);
    let pack_iters = 50usize;
    let start = Instant::now();
    let mut pack_bytes = 0usize;
    for _ in 0..pack_iters {
        let pack = seed_pack_text();
        pack_bytes = pack.len();
        black_box(pack);
    }
    let elapsed = start.elapsed().as_secs_f64();
    let pack_ms = (elapsed * 1_000.0) / pack_iters as f64;
    println!(
        "write_seed_pack     bytes={:<6} iters={:<4} ms/run={:>7.3}",
        pack_bytes, pack_iters, pack_ms
    );

    // 2. Pure-memory 264-seed AST scan over examples/demo-project/sample.py
    let warm_scan = scan_source_str(&sample_source).expect("sample.py scans");
    let scan_iters = 10usize;
    let start = Instant::now();
    for _ in 0..scan_iters {
        let hits = scan_source_str(black_box(&sample_source)).expect("sample.py scans");
        black_box(hits);
    }
    let elapsed = start.elapsed().as_secs_f64();
    let scan_ms = (elapsed * 1_000.0) / scan_iters as f64;
    let seeds_per_sec = (SEEDS.len() * scan_iters) as f64 / elapsed;
    println!(
        "scan_source_str     seeds={:<6} applicable={:<4} iters={:<4} ms/run={:>7.2}  seeds/sec={:>8.0}",
        SEEDS.len(),
        warm_scan.len(),
        scan_iters,
        scan_ms,
        seeds_per_sec
    );

    // 3. End-to-end scratch-copy gate sweep (1 worker vs 4 workers, fast true gate)
    #[cfg(windows)]
    let fast_gate = ("noop".to_string(), "cmd /c exit 0".to_string());
    #[cfg(not(windows))]
    let fast_gate = ("noop".to_string(), "true".to_string());

    let req = RunRequest {
        target: root.join("examples/demo-project").display().to_string(),
        gates: vec![fast_gate],
        timeout: 10.0,
        work_root: None,
        keep_scratch: false,
        plant_mode: "copy".to_string(),
    };
    for jobs in [1usize, 4usize] {
        let opts = RunOptions {
            jobs,
            ..RunOptions::default()
        };
        let start = Instant::now();
        let res = run_with_options(&req, &opts).expect("sweep runs");
        let elapsed_s = start.elapsed().as_secs_f64();
        let clean_ok = res
            .get("clean_exits")
            .and_then(|c| c.get("noop"))
            .and_then(|v| match v {
                canaryfield::JsonValue::Int(s) => Some(s == "0"),
                _ => None,
            })
            .unwrap_or(false);
        assert!(clean_ok, "benchmark noop baseline failed for jobs={jobs}");
        let unchanged = res
            .get("target_unchanged")
            .and_then(|v| match v {
                canaryfield::JsonValue::Bool(b) => Some(*b),
                _ => None,
            })
            .unwrap_or(false);
        assert!(
            unchanged,
            "target tree changed during benchmark sweep for jobs={jobs}"
        );
        let rows = match res.get("rows") {
            Some(canaryfield::JsonValue::Array(items)) => items,
            other => panic!("expected rows array in benchmark output: {other:?}"),
        };
        let mut sweep_applicable = 0usize;
        for row in rows {
            let verdict = row
                .get("gates")
                .and_then(|g| g.get("noop"))
                .and_then(canaryfield::JsonValue::as_str)
                .unwrap_or("");
            if verdict != "not-applicable" {
                assert_eq!(
                    verdict, "waved-through",
                    "incomplete or failed benchmark cell for jobs={jobs}: {verdict}"
                );
                sweep_applicable += 1;
            }
        }
        println!(
            "copy_sweep_jobs_{:<3} seeds={:<6} applicable={:<4} elapsed_s={:>6.3}  target_unchanged={}",
            jobs,
            SEEDS.len(),
            sweep_applicable,
            elapsed_s,
            unchanged
        );
    }
}
