//! Feature slice 49 pins, the registry grown a fifty seventh time.
//!
//! The behaviour pins drive the applies directly over parsed
//! sources and compare the rendering the port spells against
//! the spelling the contract's obligations state, and the
//! verdict pins drive the run over synthetic targets whose
//! gates turn on the planted behaviour, in the shape the
//! earlier feature slices set. The pack pins build their
//! documents from the crate's own pack data with one fact
//! changed at a time, so each refusal is read against the
//! single fact that earns it.

use std::fs;
use std::path::PathBuf;

use canaryfield::engine::{run, RunRequest};
use canaryfield::json::{self, JsonValue};
use canaryfield::pyapply::apply_seed;
use canaryfield::pyarena::{parse_tree, render_tree};
use canaryfield::registry::SEEDS;
use canaryfield::seedpack::{load_seed_pack, seed_pack_data, seed_pack_text};

fn applied_render(source: &str, seed: &str) -> (bool, String) {
    let mut tree = parse_tree(source).expect("the source parses");
    let planted = apply_seed(&mut tree, seed).expect("the application stands");
    (
        planted,
        render_tree(&tree).expect("the tree renders").to_string(),
    )
}

fn fresh_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "canaryfield-feature49-{}-{tag}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("the directory stands");
    dir
}

fn target_with(module: &str, gate_script: &str, tag: &str) -> PathBuf {
    let dir = fresh_dir(tag);
    fs::write(dir.join("mod.py"), module).expect("the module writes");
    fs::write(dir.join("check.sh"), gate_script).expect("the gate script writes");
    dir
}

fn run_target(target: &PathBuf) -> JsonValue {
    let request = RunRequest {
        target: target.to_string_lossy().into_owned(),
        gates: vec![("tests".to_string(), "sh check.sh".to_string())],
        timeout: 30.0,
        work_root: None,
        keep_scratch: false,
        plant_mode: "copy".to_string(),
    };
    run(&request).expect("the run completes")
}

fn cell_of(result: &JsonValue, seed: &str) -> String {
    let rows = match result.get("rows") {
        Some(JsonValue::Array(items)) => items,
        _ => panic!("the result carries rows"),
    };
    for row in rows {
        if row.get("seed").and_then(|value| value.as_str()) == Some(seed) {
            return row
                .get("gates")
                .and_then(|gates| gates.get("tests"))
                .and_then(|cell| cell.as_str())
                .expect("the row carries the tests cell")
                .to_string();
        }
    }
    panic!("the result carries the {seed} row");
}

#[test]
fn test_registry_has_two_hundred_and_forty_eight_unique_seeds() {
    assert_eq!(SEEDS.len(), 248, "the registry stands at 248 seeds");
    let mut ids: Vec<&str> = SEEDS.iter().map(|seed| seed.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 248, "every seed id stands unique");
    assert_eq!(SEEDS[247].id, "seed-247", "the last seed stands at 247");
}

// Seed-236, dropped load attribute.

const TWO_LOAD_MODULE: &str = "value = config.alpha\ntotal = config.beta\n";
const LOAD_GATE: &str = "#!/bin/sh\ngrep -q \"config.alpha\" mod.py\n";

#[test]
fn test_seed_236_plants_on_a_text_carrying_a_load_attribute() {
    let (planted, _) = applied_render(TWO_LOAD_MODULE, "seed-236");
    assert!(planted, "a text carrying a load attribute plants");
}

#[test]
fn test_seed_236_replaces_every_load_attribute_with_its_object() {
    let (_, render) = applied_render(TWO_LOAD_MODULE, "seed-236");
    assert_eq!(render, "value = config\ntotal = config");
}

#[test]
fn test_seed_236_collapses_an_attribute_chain_to_its_object() {
    let (_, render) = applied_render("value = config.alpha.beta\n", "seed-236");
    assert_eq!(render, "value = config");
}

#[test]
fn test_seed_236_leaves_a_store_attribute_standing() {
    let (planted, render) = applied_render("config.alpha = value\n", "seed-236");
    assert!(!planted, "a store attribute does not plant");
    assert_eq!(render, "config.alpha = value");
}

#[test]
fn test_seed_236_replaces_an_attribute_the_code_calls_through() {
    let (_, render) = applied_render("value = config.alpha()\n", "seed-236");
    assert_eq!(render, "value = config()");
}

#[test]
fn test_seed_236_verdict_is_caught() {
    let target = target_with(TWO_LOAD_MODULE, LOAD_GATE, "caught236");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-236"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-237, dropped first return value.

const TWO_RETURN_MODULE: &str =
    "def first():\n    return alpha\n\ndef second():\n    return beta\n";
const FIRST_RETURN_GATE: &str = "#!/bin/sh\ngrep -q \"return alpha\" mod.py\n";

#[test]
fn test_seed_237_plants_on_a_text_carrying_a_return_value() {
    let (planted, _) = applied_render(TWO_RETURN_MODULE, "seed-237");
    assert!(planted, "a text carrying a return value plants");
}

#[test]
fn test_seed_237_drops_only_the_first_return_value() {
    let (_, render) = applied_render(TWO_RETURN_MODULE, "seed-237");
    assert_eq!(
        render,
        "def first():\n    return\n\ndef second():\n    return beta"
    );
}

#[test]
fn test_seed_237_drops_a_single_return_value() {
    let (_, render) = applied_render("def check():\n    return alpha\n", "seed-237");
    assert_eq!(render, "def check():\n    return");
}

#[test]
fn test_seed_237_passes_a_bare_return_to_reach_a_later_value() {
    let source = "def first():\n    return\n\ndef second():\n    return beta\n";
    let (_, render) = applied_render(source, "seed-237");
    assert_eq!(
        render,
        "def first():\n    return\n\ndef second():\n    return"
    );
}

#[test]
fn test_seed_237_leaves_a_bare_return_standing() {
    let (planted, render) = applied_render("def check():\n    return\n", "seed-237");
    assert!(!planted, "a bare return does not plant");
    assert_eq!(render, "def check():\n    return");
}

#[test]
fn test_seed_237_leaves_a_text_carrying_no_return_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-237");
    assert!(!planted, "a text carrying no return does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_237_verdict_is_caught() {
    let target = target_with(TWO_RETURN_MODULE, FIRST_RETURN_GATE, "caught237");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-237"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-238, dropped last return value.

const LAST_RETURN_GATE: &str = "#!/bin/sh\ngrep -q \"return beta\" mod.py\n";

#[test]
fn test_seed_238_plants_on_a_text_carrying_a_return_value() {
    let (planted, _) = applied_render(TWO_RETURN_MODULE, "seed-238");
    assert!(planted, "a text carrying a return value plants");
}

#[test]
fn test_seed_238_drops_only_the_last_return_value() {
    let (_, render) = applied_render(TWO_RETURN_MODULE, "seed-238");
    assert_eq!(
        render,
        "def first():\n    return alpha\n\ndef second():\n    return"
    );
}

#[test]
fn test_seed_238_drops_a_single_return_value() {
    let (_, render) = applied_render("def check():\n    return alpha\n", "seed-238");
    assert_eq!(render, "def check():\n    return");
}

#[test]
fn test_seed_238_passes_a_bare_return_to_reach_an_earlier_value() {
    let source = "def first():\n    return alpha\n\ndef second():\n    return\n";
    let (_, render) = applied_render(source, "seed-238");
    assert_eq!(
        render,
        "def first():\n    return\n\ndef second():\n    return"
    );
}

#[test]
fn test_seed_238_leaves_a_text_carrying_no_return_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-238");
    assert!(!planted, "a text carrying no return does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_238_verdict_is_caught() {
    let target = target_with(TWO_RETURN_MODULE, LAST_RETURN_GATE, "caught238");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-238"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-239, dropped first load attribute.

#[test]
fn test_seed_239_plants_on_a_text_carrying_a_load_attribute() {
    let (planted, _) = applied_render(TWO_LOAD_MODULE, "seed-239");
    assert!(planted, "a text carrying a load attribute plants");
}

#[test]
fn test_seed_239_replaces_only_the_first_load_attribute() {
    let (_, render) = applied_render(TWO_LOAD_MODULE, "seed-239");
    assert_eq!(render, "value = config\ntotal = config.beta");
}

#[test]
fn test_seed_239_replaces_the_outermost_access_of_a_chain() {
    let (_, render) = applied_render("value = config.alpha.beta\n", "seed-239");
    assert_eq!(render, "value = config.alpha");
}

#[test]
fn test_seed_239_passes_a_store_attribute_to_reach_the_first_load() {
    let source = "config.alpha = value\ntotal = config.beta\n";
    let (_, render) = applied_render(source, "seed-239");
    assert_eq!(render, "config.alpha = value\ntotal = config");
}

#[test]
fn test_seed_239_leaves_a_text_carrying_no_attribute_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-239");
    assert!(!planted, "a text carrying no attribute does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_239_verdict_is_caught() {
    let target = target_with(TWO_LOAD_MODULE, LOAD_GATE, "caught239");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-239"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the fifty eighth format.

fn pack_document(format: &str, entries: Vec<JsonValue>) -> JsonValue {
    JsonValue::Object(vec![
        ("format".to_string(), JsonValue::Str(format.to_string())),
        ("seeds".to_string(), JsonValue::Array(entries)),
    ])
}

fn standing_entries() -> Vec<JsonValue> {
    match seed_pack_data().get("seeds") {
        Some(JsonValue::Array(items)) => items.clone(),
        other => panic!("the pack data carries its seeds: {other:?}"),
    }
}

fn write_document(dir: &PathBuf, document: &JsonValue) -> PathBuf {
    let path = dir.join("pack.json");
    fs::write(&path, json::dumps_indent2(document)).expect("the document writes");
    path
}

#[test]
fn test_version_fifty_seven_pack_still_loads_the_two_hundred_and_thirty_six() {
    let dir = fresh_dir("pack57");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(236).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/57", entries));
    let loaded = load_seed_pack(&path).expect("the version fifty seven pack loads");
    assert_eq!(loaded.len(), 236);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_eight_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[239].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-240".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[239] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/58", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version fifty eight pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_seven_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(235).collect();
    entries.push(standing_entries()[236].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/57", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version fifty seven pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_fifty_eight_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(236).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/58", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and thirty six entries under the version fifty eighth format are refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_seed_pack_round_trip() {
    let dir = fresh_dir("packroundtrip");
    let path = dir.join("pack.json");
    fs::write(&path, seed_pack_text()).expect("the pack writes");
    let loaded = load_seed_pack(&path).expect("the written pack loads");
    assert_eq!(loaded.len(), 248);
    let ids: Vec<String> = loaded
        .iter()
        .map(|entry| match entry.get("id") {
            Some(JsonValue::Str(text)) => text.clone(),
            other => panic!("the entry carries its id: {other:?}"),
        })
        .collect();
    assert_eq!(ids[247], "seed-247");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_seed_pack_via_cli() {
    let dir = fresh_dir("packcli");
    let path = dir.join("cli-pack.json");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_canaryfield"))
        .arg("--write-seed-pack")
        .arg(&path)
        .output()
        .expect("the door runs");
    assert!(output.status.success(), "the pack door exits clean");
    let written = fs::read_to_string(&path).expect("the written pack reads");
    assert_eq!(written, seed_pack_text());
    assert!(
        written.contains("\"canaryfield-seeds/60\""),
        "the written pack carries the fifty eighth format"
    );
    let _ = fs::remove_dir_all(&dir);
}
