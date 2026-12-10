//! PORT8 discriminating pins covering pure-memory source planting,
//! Unix process-group timeout teardown, bounded non-deadlocking
//! baseline stderr diagnostics, --list-seeds and --list-classes CLI
//! discovery doors, and five-file example byte identity at 264 seeds.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use canaryfield::json::{parse, JsonValue};
use canaryfield::{plant_seed, plant_source_str, scan_source_str, PlantError, SEEDS};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_canaryfield")
}

fn py() -> &'static str {
    if Command::new("python3")
        .args(["-c", "raise SystemExit(0)"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        "python3"
    } else {
        "python"
    }
}

fn scratch(slug: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("canaryfield-port8-{}-{slug}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

#[test]
fn test_plant_source_str_matches_disk_plant_seed_and_refuses_unknown() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sample_path = root.join("examples/demo-project/sample.py");
    let source = fs::read_to_string(&sample_path).expect("sample.py reads");

    for seed_id in ["seed-00", "seed-04", "seed-16"] {
        let dir = scratch(&format!("mem-{seed_id}"));
        let proj = dir.join("proj");
        fs::create_dir_all(&proj).unwrap();
        fs::write(proj.join("sample.py"), &source).unwrap();

        let planted_files = plant_seed(&proj, seed_id, None).expect("disk plant");
        assert_eq!(planted_files, vec!["sample.py".to_string()]);
        let disk_planted = fs::read_to_string(proj.join("sample.py")).unwrap();

        let mem_planted = plant_source_str(&source, seed_id)
            .expect("memory plant")
            .expect("seed applies");
        assert_eq!(mem_planted, disk_planted, "mismatch for {seed_id}");
        let _ = fs::remove_dir_all(&dir);
    }

    assert_eq!(
        plant_source_str(&source, "seed-13").expect("inapplicable"),
        None
    );
    assert_eq!(
        plant_source_str("def broken(:\n", "seed-00").expect("unparseable"),
        None
    );
    match plant_source_str(&source, "seed-999") {
        Err(PlantError::Refusal(r)) => {
            assert_eq!(r.message, "the seed id stands outside the registry");
        }
        other => panic!("expected refusal for unknown seed, got {other:?}"),
    }
}

#[test]
fn test_scan_source_str_returns_canonical_40_seeds_on_demo_and_empty_on_syntax_error() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source =
        fs::read_to_string(root.join("examples/demo-project/sample.py")).expect("sample.py reads");

    let previews = scan_source_str(&source).expect("scan sample.py");
    assert_eq!(previews.len(), 40);

    let mut seen_ids = BTreeSet::new();
    let mut prev_pos: Option<usize> = None;
    for item in &previews {
        assert!(seen_ids.insert(item.id), "duplicate id {}", item.id);
        assert_ne!(item.planted_source, source, "{} did not mutate", item.id);
        let pos = SEEDS
            .iter()
            .position(|s| s.id == item.id)
            .expect("registered");
        if let Some(last) = prev_pos {
            assert!(pos > last, "previews not in canonical SEEDS order");
        }
        prev_pos = Some(pos);
    }

    assert!(scan_source_str("def syntax_error(:\n")
        .expect("unparseable returns ok")
        .is_empty());
}

#[cfg(unix)]
#[test]
fn test_unix_process_group_timeout_kills_grandchild_process() {
    let dir = scratch("pgid-timeout");
    let proj = dir.join("proj");
    let pid_file = dir.join("grandchild.pid");
    fs::create_dir_all(&proj).unwrap();
    fs::write(proj.join("mod.py"), "VERSION = '1.0.0'\n").unwrap();

    let script = r#"import pathlib, subprocess, time
if '9.9.9' in pathlib.Path('mod.py').read_text():
    p = subprocess.Popen(['sleep', '30'])
    pathlib.Path(r'{PID_FILE}').write_text(str(p.pid))
    time.sleep(30)
"#
    .replace("{PID_FILE}", &pid_file.display().to_string());
    let gate_py = dir.join("gate.py");
    fs::write(&gate_py, script).unwrap();
    let gate = format!("slow={} {}", py(), gate_py.display());

    let out = Command::new(bin())
        .args([
            "--target",
            proj.to_str().unwrap(),
            "--gate",
            &gate,
            "--seed",
            "seed-00",
            "--timeout",
            "1",
            "--json",
        ])
        .output()
        .expect("canaryfield runs");
    assert_eq!(out.status.code(), Some(0));

    let report = parse(&String::from_utf8_lossy(&out.stdout)).expect("valid JSON report");
    let rows = match report.get("rows") {
        Some(JsonValue::Array(items)) => items,
        other => panic!("expected rows array: {other:?}"),
    };
    assert_eq!(
        rows[0].get("gates").and_then(|g| g.get("slow")),
        Some(&JsonValue::Str("timed-out".to_string()))
    );

    let pid_text = fs::read_to_string(&pid_file).expect("grandchild pid recorded");
    let grandchild_pid: i32 = pid_text.trim().parse().expect("valid pid");
    let mut alive = true;
    for _ in 0..20 {
        let status = Command::new("kill")
            .args(["-0", &grandchild_pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("kill -0 runs");
        if !status.success() {
            alive = false;
            break;
        }
        let ps_out = Command::new("ps")
            .args(["-o", "stat=", "-p", &grandchild_pid.to_string()])
            .output();
        if let Ok(out) = ps_out {
            let stat = String::from_utf8_lossy(&out.stdout);
            let trimmed = stat.trim();
            if trimmed.is_empty() || trimmed.starts_with('Z') {
                alive = false;
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    if alive {
        let _ = Command::new("kill")
            .args(["-KILL", &grandchild_pid.to_string()])
            .status();
    }
    assert!(
        !alive,
        "grandchild pid {grandchild_pid} survived process-group timeout teardown"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_baseline_failure_captures_bounded_stderr_without_pipe_deadlock() {
    let dir = scratch("baseline-stderr");
    let proj = dir.join("proj");
    fs::create_dir_all(&proj).unwrap();
    fs::write(proj.join("mod.py"), "VERSION = '1.0.0'\n").unwrap();

    let gate_py = dir.join("noisy_fail.py");
    fs::write(
        &gate_py,
        "import sys\nsys.stderr.write('SENTINEL_MISSING_TOOL\\n')\nsys.stderr.write('X' * 131072)\nsys.stderr.flush()\nraise SystemExit(42)\n",
    )
    .unwrap();
    let gate = format!("broken={} {}", py(), gate_py.display());

    let out = Command::new(bin())
        .args([
            "--target",
            proj.to_str().unwrap(),
            "--gate",
            &gate,
            "--seed",
            "seed-00",
            "--json",
            "--check",
        ])
        .output()
        .expect("canaryfield runs");
    assert_eq!(out.status.code(), Some(1));

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("exited 42") && stderr.contains("SENTINEL_MISSING_TOOL"),
        "expected stderr excerpt in warning, got: {stderr}"
    );
    let doc = parse(&String::from_utf8_lossy(&out.stdout)).expect("stdout stays valid JSON");
    assert_eq!(
        doc.get("clean_exits").and_then(|c| c.get("broken")),
        Some(&JsonValue::Int("42".to_string()))
    );
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn test_baseline_exit_does_not_hang_when_descendant_holds_stderr_open() {
    let dir = scratch("stderr-descendant");
    let proj = dir.join("proj");
    let pid_file = dir.join("bg.pid");
    fs::create_dir_all(&proj).unwrap();
    fs::write(proj.join("mod.py"), "VERSION = '1.0.0'\n").unwrap();

    let gate_py = dir.join("spawn_stderr.py");
    let script = r#"import pathlib, subprocess, sys
sys.stderr.write('BASELINE_DESCENDANT_WARN\n')
sys.stderr.flush()
p = subprocess.Popen(['sleep', '20'])
pathlib.Path(r'{PID_FILE}').write_text(str(p.pid))
raise SystemExit(1)
"#
    .replace("{PID_FILE}", &pid_file.display().to_string());
    fs::write(&gate_py, script).unwrap();
    let gate = format!("lingering={} {}", py(), gate_py.display());

    let start = std::time::Instant::now();
    let out = Command::new(bin())
        .args([
            "--target",
            proj.to_str().unwrap(),
            "--gate",
            &gate,
            "--seed",
            "seed-00",
            "--timeout",
            "10",
            "--json",
        ])
        .output()
        .expect("canaryfield runs");
    let elapsed = start.elapsed();

    if let Ok(pid_text) = fs::read_to_string(&pid_file) {
        if let Ok(pid) = pid_text.trim().parse::<i32>() {
            let _ = Command::new("kill")
                .args(["-KILL", &pid.to_string()])
                .status();
        }
    }

    assert_eq!(out.status.code(), Some(0));
    assert!(
        elapsed.as_secs_f64() < 5.0,
        "baseline stderr reader hung on descendant holding stderr open ({elapsed:?})"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("BASELINE_DESCENDANT_WARN"),
        "expected excerpt from baseline gate even when descendant kept stderr open, got: {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_scan_source_str_skips_per_seed_render_refusal_without_discarding_earlier_previews() {
    let terms = vec!["x"; 350].join(" + ");
    let source = format!("def f():\n    return {terms}\n");
    let previews = scan_source_str(&source).expect("scan recovers past per-seed render refusals");
    assert!(
        previews.iter().any(|p| p.id == "seed-01"),
        "expected valid seed-01 preview to survive later seed render refusals"
    );
}

#[cfg(unix)]
#[test]
fn test_repeated_gate_names_pair_distinct_baseline_stderr_excerpts() {
    let dir = scratch("repeated-gate-stderr");
    let proj = dir.join("proj");
    fs::create_dir_all(&proj).unwrap();
    fs::write(proj.join("mod.py"), "VERSION = '1.0.0'\n").unwrap();

    let out = Command::new(bin())
        .args([
            "--target",
            proj.to_str().unwrap(),
            "--gate",
            "same=echo FIRST >&2; exit 1",
            "--gate",
            "same=echo SECOND >&2; exit 2",
            "--seed",
            "seed-00",
            "--json",
        ])
        .output()
        .expect("canaryfield runs");
    assert_eq!(out.status.code(), Some(0));

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("gate same exited 1") && stderr.contains("(FIRST)"),
        "expected FIRST paired with exited 1, got: {stderr}"
    );
    assert!(
        stderr.contains("gate same exited 2") && stderr.contains("(SECOND)"),
        "expected SECOND paired with exited 2, got: {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_list_seeds_and_list_classes_text_json_and_refusals() {
    let seeds_txt = Command::new(bin()).arg("--list-seeds").output().unwrap();
    assert_eq!(seeds_txt.status.code(), Some(0));
    assert!(seeds_txt.stderr.is_empty());
    let text_body = String::from_utf8_lossy(&seeds_txt.stdout);
    assert!(text_body.contains("seed-00"));
    assert!(text_body.contains("seed-263"));

    let seeds_json = Command::new(bin())
        .args(["--list-seeds", "--json"])
        .output()
        .unwrap();
    assert_eq!(seeds_json.status.code(), Some(0));
    let parsed_seeds = parse(&String::from_utf8_lossy(&seeds_json.stdout)).expect("valid json");
    let seed_items = match parsed_seeds {
        JsonValue::Array(items) => items,
        other => panic!("expected array: {other:?}"),
    };
    assert_eq!(seed_items.len(), 264);
    assert_eq!(
        seed_items[0].get("id"),
        Some(&JsonValue::Str("seed-00".to_string()))
    );
    assert_eq!(
        seed_items[263].get("id"),
        Some(&JsonValue::Str("seed-263".to_string()))
    );

    let classes_txt = Command::new(bin()).arg("--list-classes").output().unwrap();
    assert_eq!(classes_txt.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&classes_txt.stdout).contains("hidden failure"));

    let classes_json = Command::new(bin())
        .args(["--list-classes", "--json"])
        .output()
        .unwrap();
    assert_eq!(classes_json.status.code(), Some(0));
    let parsed_classes = parse(&String::from_utf8_lossy(&classes_json.stdout)).expect("valid json");
    let class_items = match parsed_classes {
        JsonValue::Array(items) => items,
        other => panic!("expected array: {other:?}"),
    };
    let mut sum = 0usize;
    let mut prev_name: Option<String> = None;
    for entry in &class_items {
        let name = entry
            .get("defect_class")
            .and_then(|v| v.as_str())
            .expect("defect_class")
            .to_string();
        if let Some(prev) = &prev_name {
            assert!(name > *prev, "classes not sorted: {prev} vs {name}");
        }
        prev_name = Some(name);
        let count: usize = match entry.get("count") {
            Some(JsonValue::Int(n)) => n.parse().expect("int count"),
            other => panic!("expected int count: {other:?}"),
        };
        assert!(count > 0);
        sum += count;
    }
    assert_eq!(sum, 264);

    for bad_args in [
        vec!["--list-seeds=1"],
        vec!["--list-classes=1"],
        vec!["--list-seeds", "--list-classes"],
        vec!["--list-seeds", "--target", "."],
        vec!["--list-classes", "--gate", "a=b"],
        vec!["--completions", "bash", "--list-seeds"],
    ] {
        let out = Command::new(bin()).args(&bad_args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{bad_args:?} must exit 2");
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn test_port8_five_file_examples_stay_byte_identical_at_264_seeds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = scratch("examples-port8");
    let pack = dir.join("seed-pack.json");
    let pack_out = Command::new(bin())
        .args(["--write-seed-pack", pack.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(pack_out.status.code(), Some(0));
    assert_eq!(
        fs::read(&pack).unwrap(),
        fs::read(root.join("examples/seed-pack.json")).unwrap()
    );

    let pytest_ok = Command::new(py())
        .args(["-c", "import pytest"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !pytest_ok {
        let _ = fs::remove_dir_all(&dir);
        return;
    }

    let one_gate = format!("tests={} -m pytest -q", py());
    let one_out = dir.join("one-out");
    let one_run = Command::new(bin())
        .args([
            "--target",
            "examples/demo-project",
            "--gate",
            &one_gate,
            "--out",
            one_out.to_str().unwrap(),
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert_eq!(one_run.status.code(), Some(0));
    assert_eq!(
        fs::read(one_out.join("catch-table.txt")).unwrap(),
        fs::read(root.join("examples/catch-table.txt")).unwrap()
    );
    assert_eq!(
        fs::read(one_out.join("catch-table.json")).unwrap(),
        fs::read(root.join("examples/catch-table.json")).unwrap()
    );

    let two_out = dir.join("two-out");
    let compile_gate = format!("compile={} -m py_compile sample.py", py());
    let two_run = Command::new(bin())
        .args([
            "--target",
            "examples/demo-project",
            "--gate",
            &one_gate,
            "--gate",
            &compile_gate,
            "--out",
            two_out.to_str().unwrap(),
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert_eq!(two_run.status.code(), Some(0));
    assert_eq!(
        fs::read(two_out.join("catch-table.txt")).unwrap(),
        fs::read(root.join("examples/two-gates/catch-table.txt")).unwrap()
    );
    assert_eq!(
        fs::read(two_out.join("catch-table.json")).unwrap(),
        fs::read(root.join("examples/two-gates/catch-table.json")).unwrap()
    );

    let _ = fs::remove_dir_all(&dir);
}
