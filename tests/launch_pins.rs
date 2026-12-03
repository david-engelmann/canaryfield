//! PORT7 discriminating pins covering environment/build/cache exclusions,
//! -V/--version, --check and broken-baseline warnings, --seed and
//! --defect-class filters, --jobs parallel copy workers and per-seed
//! scratch cleanup, --completions across four shells, option prefix
//! disambiguation, TTY progress lines, and byte-identical 264-seed examples.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use canaryfield::engine::{copy_tree, hash_tree};
use canaryfield::json::{parse, JsonValue};
use canaryfield::pyplant::{plant_seed, IGNORED_PARTS};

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
    let dir = std::env::temp_dir().join(format!("canaryfield-port7-{}-{slug}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

#[test]
fn test_ignored_trees_are_skipped_in_plant_copy_and_hash() {
    let dir = scratch("ignored-trees");
    let target = dir.join("proj");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("app.py"), "VERSION = '1.0.0'\n").unwrap();

    for ignored in IGNORED_PARTS {
        let sub = target.join(ignored);
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("leaked.py"), "VERSION = '1.0.0'\n").unwrap();
    }

    let hashes = hash_tree(&target).unwrap();
    assert_eq!(hashes.len(), 1);
    assert!(hashes.contains_key("app.py"));

    let copied = dir.join("copied");
    copy_tree(&target, &copied).unwrap();
    assert!(copied.join("app.py").is_file());
    for ignored in IGNORED_PARTS {
        assert!(
            !copied.join(ignored).exists(),
            "{ignored} must not be copied into scratch"
        );
    }

    let planted = plant_seed(&target, "seed-00", None).unwrap();
    assert_eq!(planted, vec!["app.py".to_string()]);
    for ignored in IGNORED_PARTS {
        let body = fs::read_to_string(target.join(ignored).join("leaked.py")).unwrap();
        assert_eq!(
            body, "VERSION = '1.0.0'\n",
            "{ignored} must never be planted"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_version_short_and_long_and_valued_refusals() {
    let expected = format!("canaryfield {}\n", env!("CARGO_PKG_VERSION"));
    for flag in ["-V", "--version", "--ver"] {
        let out = Command::new(bin()).arg(flag).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{flag} exits 0");
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
        assert!(out.stderr.is_empty());
    }
    for bad in ["-V=1", "-Vx", "--version=1"] {
        let out = Command::new(bin()).arg(bad).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{bad} exits 2");
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn test_check_exits_one_on_waved_through_and_zero_when_all_caught() {
    let dir = scratch("check-mode");
    let target = dir.join("proj");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("mod.py"), "VERSION = '1.0.0'\n").unwrap();

    // A gate that always passes waves seed-00 through -> --check exits 1
    let noop_gate = format!("noop={} -c \"raise SystemExit(0)\"", py());
    let waved = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &noop_gate,
            "--seed",
            "seed-00",
            "--check",
        ])
        .output()
        .unwrap();
    assert_eq!(
        waved.status.code(),
        Some(1),
        "waved-through must exit 1 under --check"
    );
    assert!(String::from_utf8_lossy(&waved.stdout).contains("waved-through"));

    // A gate checking VERSION == '1.0.0' catches seed-00 -> --check exits 0
    let ver_gate = format!(
        "ver={} -c \"import mod; assert mod.VERSION == '1.0.0'\"",
        py()
    );
    let caught = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &ver_gate,
            "--seed",
            "seed-00",
            "--check",
        ])
        .output()
        .unwrap();
    assert_eq!(
        caught.status.code(),
        Some(0),
        "caught seed must exit 0 under --check"
    );
    assert!(String::from_utf8_lossy(&caught.stdout).contains("caught"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_check_exits_one_and_warns_when_baseline_gate_is_broken_even_with_zero_applicable_seeds() {
    let dir = scratch("broken-baseline");
    let target = dir.join("proj");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("empty.py"), "x = 1\n").unwrap();

    // seed-262 (match pattern) is not-applicable on x = 1, yet broken gate must warn and exit 1 under --check
    let broken_gate = format!("broken={} -c \"raise SystemExit(5)\"", py());
    let out = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &broken_gate,
            "--seed",
            "seed-262",
            "--check",
        ])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "broken baseline gate must fail --check"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("warning: baseline run for gate broken exited 5"),
        "expected baseline warning, got: {err}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_seed_and_defect_class_filters_and_unknown_refusals() {
    let dir = scratch("filters");
    let target = dir.join("proj");
    fs::create_dir_all(&target).unwrap();
    fs::write(
        target.join("mod.py"),
        "VERSION = '1.0.0'\ndef f(x):\n    return x + 1\n",
    )
    .unwrap();

    let ok_gate = format!("ok={} -c \"raise SystemExit(0)\"", py());
    let by_seed = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &ok_gate,
            "--seed",
            "seed-00",
            "--seed",
            "seed-01",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(by_seed.status.code(), Some(0));
    let doc = parse(&String::from_utf8_lossy(&by_seed.stdout)).unwrap();
    let rows = match doc.get("rows").unwrap() {
        JsonValue::Array(r) => r,
        _ => panic!("rows array"),
    };
    assert_eq!(rows.len(), 2);

    // Intersection when both --seed and --defect-class are supplied
    let intersected = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &ok_gate,
            "--seed",
            "seed-00",
            "--seed",
            "seed-01",
            "--defect-class",
            "stale metadata",
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(intersected.status.code(), Some(0));
    let idoc = parse(&String::from_utf8_lossy(&intersected.stdout)).unwrap();
    let irows = match idoc.get("rows").unwrap() {
        JsonValue::Array(r) => r,
        _ => panic!("rows array"),
    };
    assert_eq!(irows.len(), 1);
    assert_eq!(
        irows[0].get("seed"),
        Some(&JsonValue::Str("seed-00".to_string()))
    );

    let bad_seed = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &ok_gate,
            "--seed",
            "seed-9999",
        ])
        .output()
        .unwrap();
    assert_eq!(bad_seed.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad_seed.stderr).contains("unknown seed id: seed-9999"));

    let bad_class = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &ok_gate,
            "--defect-class",
            "invented class",
        ])
        .output()
        .unwrap();
    assert_eq!(bad_class.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&bad_class.stderr).contains("unknown defect class: invented class")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_jobs_parallel_copy_matches_single_worker_byte_for_byte_and_cleans_per_seed_scratch() {
    let dir = scratch("jobs");
    let target = dir.join("proj");
    fs::create_dir_all(&target).unwrap();
    fs::write(
        target.join("mod.py"),
        "VERSION = '1.0.0'\ndef check(a, b):\n    if a > b:\n        return a + 1\n    return False\n",
    )
    .unwrap();
    fs::write(target.join("bad.py"), "def broken(\n").unwrap();

    let check_gate = format!(
        "check={} -c \"import mod; assert mod.VERSION == '1.0.0' and mod.check(3, 1) == 4\"",
        py()
    );
    let single = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &check_gate,
            "--seed",
            "seed-00",
            "--seed",
            "seed-01",
            "--seed",
            "seed-02",
            "--seed",
            "seed-03",
            "--seed",
            "seed-05",
            "--seed",
            "seed-06",
            "--jobs",
            "1",
            "--json",
        ])
        .output()
        .unwrap();
    let multi_work = dir.join("multi-work");
    let multi = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &check_gate,
            "--seed",
            "seed-00",
            "--seed",
            "seed-01",
            "--seed",
            "seed-02",
            "--seed",
            "seed-03",
            "--seed",
            "seed-05",
            "--seed",
            "seed-06",
            "--jobs",
            "4",
            "--work-root",
            multi_work.to_str().unwrap(),
            "--json",
        ])
        .output()
        .unwrap();
    assert_eq!(single.status.code(), Some(0));
    assert_eq!(multi.status.code(), Some(0));
    assert_eq!(
        single.stdout, multi.stdout,
        "--jobs 1 and --jobs 4 must emit byte-identical reports"
    );
    assert!(
        !multi_work.exists(),
        "created work_root removed without --keep-scratch"
    );

    for bad_jobs in ["0", "-2", "abc"] {
        let refused = Command::new(bin())
            .args([
                "--target",
                target.to_str().unwrap(),
                "--gate",
                "ok=true",
                "--jobs",
                bad_jobs,
            ])
            .output()
            .unwrap();
        assert_eq!(
            refused.status.code(),
            Some(2),
            "--jobs {bad_jobs} must refuse"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_completions_emit_four_shells_and_refuse_bad_shell() {
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let out = Command::new(bin())
            .args(["--completions", shell])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{shell} completions exit 0");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("canaryfield"));
        for flag in [
            "--target",
            "--gate",
            "--check",
            "--seed",
            "--defect-class",
            "--jobs",
            "--completions",
        ] {
            assert!(
                text.contains(flag) || text.contains(&flag[2..]),
                "{shell} mentions {flag}"
            );
        }
    }
    for bad in [
        vec!["--completions"],
        vec!["--completions", "csh"],
        vec!["--completions=bash", "--json"],
    ] {
        let out = Command::new(bin()).args(&bad).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
    }
}

#[test]
fn test_ambiguous_j_and_c_prefixes_and_exact_json_resolution() {
    for ambig in ["--j", "--c"] {
        let out = Command::new(bin()).arg(ambig).output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(2),
            "{ambig} must refuse as ambiguous"
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("ambiguous option"));
    }
    let co = Command::new(bin()).args(["--co", "fish"]).output().unwrap();
    assert_eq!(co.status.code(), Some(0));
}

#[cfg(unix)]
#[test]
fn test_tty_progress_stands_on_terminal_and_pipes_stay_silent() {
    let dir = scratch("tty");
    let target = dir.join("proj");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("mod.py"), "VERSION = '1.0.0'\n").unwrap();

    let piped = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            "ok=python3 -c \"raise SystemExit(0)\"",
            "--seed",
            "seed-00",
        ])
        .output()
        .unwrap();
    assert_eq!(piped.status.code(), Some(0));
    assert!(
        piped.stderr.is_empty(),
        "piped run must emit zero progress lines"
    );

    let tty_out = if cfg!(target_os = "macos") {
        Command::new("script")
            .args([
                "-q",
                "/dev/null",
                bin(),
                "--target",
                target.to_str().unwrap(),
                "--gate",
                "ok=python3 -c \"raise SystemExit(0)\"",
                "--seed",
                "seed-00",
            ])
            .output()
            .expect("bsd script")
    } else {
        let cmd = format!(
            "{} --target {} --gate 'ok=python3 -c \"raise SystemExit(0)\"' --seed seed-00",
            bin(),
            target.display()
        );
        Command::new("script")
            .args(["-qec", &cmd, "/dev/null"])
            .output()
            .expect("linux script")
    };
    let combined = String::from_utf8_lossy(&tty_out.stdout);
    assert!(
        combined.contains("canaryfield: [1 of 1] seed-00"),
        "expected TTY progress line, got: {combined}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_broken_baseline_without_check_warns_and_exits_zero_and_completions_refuses_jobs() {
    let dir = scratch("warn-no-check");
    let target = dir.join("proj");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("mod.py"), "VERSION = '1.0.0'\n").unwrap();

    let broken_gate = format!("broken={} -c \"raise SystemExit(7)\"", py());
    let out = Command::new(bin())
        .args([
            "--target",
            target.to_str().unwrap(),
            "--gate",
            &broken_gate,
            "--seed",
            "seed-00",
        ])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "without --check, broken gate still exits 0"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("warning: baseline run for gate broken exited 7"),
        "expected stderr warning, got: {err}"
    );

    let bad_comp = Command::new(bin())
        .args(["--completions", "bash", "--jobs", "2"])
        .output()
        .unwrap();
    assert_eq!(
        bad_comp.status.code(),
        Some(2),
        "--completions with --jobs must refuse"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_examples_and_seed_pack_stand_byte_identical_at_264_seeds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = scratch("pack-check");
    let pack = dir.join("seed-pack.json");
    let out = Command::new(bin())
        .args(["--write-seed-pack", pack.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        fs::read(&pack).unwrap(),
        fs::read(root.join("examples/seed-pack.json")).unwrap()
    );

    for (json_rel, txt_rel) in [
        ("examples/catch-table.json", "examples/catch-table.txt"),
        (
            "examples/two-gates/catch-table.json",
            "examples/two-gates/catch-table.txt",
        ),
    ] {
        let json_text = fs::read_to_string(root.join(json_rel)).unwrap();
        let txt_text = fs::read_to_string(root.join(txt_rel)).unwrap();
        let doc = parse(&json_text).unwrap();
        let rows = match doc.get("rows").unwrap() {
            JsonValue::Array(r) => r,
            _ => panic!("{json_rel} rows array"),
        };
        assert_eq!(rows.len(), 264, "{json_rel} carries 264 seed rows");
        assert_eq!(
            canaryfield::render_report(&doc, "json").unwrap(),
            json_text,
            "{json_rel} re-renders byte-identical"
        );
        assert_eq!(
            canaryfield::render_report(&doc, "text").unwrap(),
            txt_text,
            "{txt_rel} re-renders byte-identical"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
