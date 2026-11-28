//! Feature slice 46 pins, the registry grown a fifty fourth time.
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
        "canaryfield-feature46-{}-{tag}",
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
fn test_registry_has_two_hundred_and_twenty_eight_unique_seeds() {
    assert_eq!(SEEDS.len(), 228, "the registry stands at 228 seeds");
    let mut ids: Vec<&str> = SEEDS.iter().map(|seed| seed.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 228, "every seed id stands unique");
    assert_eq!(SEEDS[227].id, "seed-227", "the last seed stands at 227");
}

// Seed-224, dropped store attribute.

const STORE_ATTRIBUTE_MODULE: &str = "config.value = beta\nkeep = gamma\n";
const STORE_ATTRIBUTE_GATE: &str = "#!/bin/sh\ngrep -q \"config\\.value = beta\" mod.py\n";

#[test]
fn test_seed_224_plants_on_a_store_attribute() {
    let (planted, _) = applied_render(STORE_ATTRIBUTE_MODULE, "seed-224");
    assert!(planted, "a store attribute plants");
}

#[test]
fn test_seed_224_replaces_the_target_with_the_object() {
    let (_, render) = applied_render(STORE_ATTRIBUTE_MODULE, "seed-224");
    assert_eq!(render, "config = beta\nkeep = gamma");
}

#[test]
fn test_seed_224_replaces_a_target_inside_a_tuple_target() {
    let source = "(config.value, other) = pair\n";
    let (_, render) = applied_render(source, "seed-224");
    assert_eq!(render, "config, other = pair");
}

#[test]
fn test_seed_224_replaces_an_augmented_assignment_target() {
    let source = "config.value += beta\n";
    let (_, render) = applied_render(source, "seed-224");
    assert_eq!(render, "config += beta");
}

#[test]
fn test_seed_224_leaves_a_load_attribute_standing() {
    let (planted, render) = applied_render("value = config.value\n", "seed-224");
    assert!(!planted, "a load attribute does not plant");
    assert_eq!(render, "value = config.value");
}

#[test]
fn test_seed_224_leaves_a_delete_attribute_standing() {
    let (planted, render) = applied_render("del config.value\n", "seed-224");
    assert!(!planted, "a delete attribute does not plant");
    assert_eq!(render, "del config.value");
}

#[test]
fn test_seed_224_verdict_is_caught() {
    let target = target_with(STORE_ATTRIBUTE_MODULE, STORE_ATTRIBUTE_GATE, "caught224");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-224"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-225, dropped call attribute.

const CALL_ATTRIBUTE_MODULE: &str = "result = config.load(alpha)\nkeep = gamma\n";
const CALL_ATTRIBUTE_GATE: &str = "#!/bin/sh\ngrep -q \"config\\.load(alpha)\" mod.py\n";

#[test]
fn test_seed_225_plants_on_a_call_attribute() {
    let (planted, _) = applied_render(CALL_ATTRIBUTE_MODULE, "seed-225");
    assert!(planted, "a call attribute plants");
}

#[test]
fn test_seed_225_replaces_the_callable_with_the_object() {
    let (_, render) = applied_render(CALL_ATTRIBUTE_MODULE, "seed-225");
    assert_eq!(render, "result = config(alpha)\nkeep = gamma");
}

#[test]
fn test_seed_225_replaces_the_callable_of_a_chained_call() {
    let source = "result = config.load(alpha).save(beta)\n";
    let (_, render) = applied_render(source, "seed-225");
    assert_eq!(render, "result = config(alpha)(beta)");
}

#[test]
fn test_seed_225_replaces_the_callable_on_a_subscript_receiver() {
    let source = "result = grid[alpha].load(beta)\n";
    let (_, render) = applied_render(source, "seed-225");
    assert_eq!(render, "result = grid[alpha](beta)");
}

#[test]
fn test_seed_225_leaves_an_attribute_off_a_call_standing() {
    let (planted, render) = applied_render("value = config.load\n", "seed-225");
    assert!(!planted, "an attribute off a call does not plant");
    assert_eq!(render, "value = config.load");
}

#[test]
fn test_seed_225_leaves_a_plain_call_standing() {
    let (planted, render) = applied_render("result = load(alpha)\n", "seed-225");
    assert!(!planted, "a plain call does not plant");
    assert_eq!(render, "result = load(alpha)");
}

#[test]
fn test_seed_225_verdict_is_caught() {
    let target = target_with(CALL_ATTRIBUTE_MODULE, CALL_ATTRIBUTE_GATE, "caught225");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-225"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-226, dropped first attribute.

const TWO_ATTRIBUTE_MODULE: &str = "first = config.alpha\nsecond = config.beta\n";
const FIRST_ATTRIBUTE_GATE: &str = "#!/bin/sh\ngrep -q \"config\\.alpha\" mod.py\n";

#[test]
fn test_seed_226_plants_on_a_text_carrying_an_attribute() {
    let (planted, _) = applied_render(TWO_ATTRIBUTE_MODULE, "seed-226");
    assert!(planted, "a text carrying an attribute plants");
}

#[test]
fn test_seed_226_replaces_only_the_first_attribute() {
    let (_, render) = applied_render(TWO_ATTRIBUTE_MODULE, "seed-226");
    assert_eq!(render, "first = config\nsecond = config.beta");
}

#[test]
fn test_seed_226_replaces_the_outermost_attribute_of_a_chain() {
    let source = "value = config.alpha.beta\n";
    let (_, render) = applied_render(source, "seed-226");
    assert_eq!(render, "value = config.alpha");
}

#[test]
fn test_seed_226_replaces_the_first_attribute_of_a_later_statement() {
    let source = "value = alpha\nsecond = config.beta\n";
    let (_, render) = applied_render(source, "seed-226");
    assert_eq!(render, "value = alpha\nsecond = config");
}

#[test]
fn test_seed_226_leaves_a_text_carrying_no_attribute_standing() {
    let (planted, render) = applied_render("value = config\n", "seed-226");
    assert!(!planted, "a text carrying no attribute does not plant");
    assert_eq!(render, "value = config");
}

#[test]
fn test_seed_226_verdict_is_caught() {
    let target = target_with(TWO_ATTRIBUTE_MODULE, FIRST_ATTRIBUTE_GATE, "caught226");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-226"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-227, dropped last attribute.

const LAST_ATTRIBUTE_GATE: &str = "#!/bin/sh\ngrep -q \"config\\.beta\" mod.py\n";

#[test]
fn test_seed_227_plants_on_a_text_carrying_an_attribute() {
    let (planted, _) = applied_render(TWO_ATTRIBUTE_MODULE, "seed-227");
    assert!(planted, "a text carrying an attribute plants");
}

#[test]
fn test_seed_227_replaces_only_the_last_attribute() {
    let (_, render) = applied_render(TWO_ATTRIBUTE_MODULE, "seed-227");
    assert_eq!(render, "first = config.alpha\nsecond = config");
}

#[test]
fn test_seed_227_replaces_the_outermost_attribute_of_the_last_chain() {
    let source = "first = config.alpha\nvalue = config.beta.gamma\n";
    let (_, render) = applied_render(source, "seed-227");
    assert_eq!(render, "first = config.alpha\nvalue = config.beta");
}

#[test]
fn test_seed_227_replaces_the_outermost_attribute_of_a_lone_chain() {
    let source = "value = config.alpha.beta\n";
    let (_, render) = applied_render(source, "seed-227");
    assert_eq!(render, "value = config.alpha");
}

#[test]
fn test_seed_227_leaves_a_text_carrying_no_attribute_standing() {
    let (planted, render) = applied_render("value = config\n", "seed-227");
    assert!(!planted, "a text carrying no attribute does not plant");
    assert_eq!(render, "value = config");
}

#[test]
fn test_seed_227_verdict_is_caught() {
    let target = target_with(TWO_ATTRIBUTE_MODULE, LAST_ATTRIBUTE_GATE, "caught227");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-227"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the fifty fifth format.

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
fn test_version_fifty_four_pack_still_loads_the_two_hundred_and_twenty_four() {
    let dir = fresh_dir("pack54");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(224).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/54", entries));
    let loaded = load_seed_pack(&path).expect("the version fifty four pack loads");
    assert_eq!(loaded.len(), 224);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_five_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[227].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-228".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[227] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/55", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version fifty five pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_four_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(223).collect();
    entries.push(standing_entries()[224].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/54", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version fifty four pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_fifty_five_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(224).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/55", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and twenty four entries under the version fifty fifth format are refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_seed_pack_round_trip() {
    let dir = fresh_dir("packroundtrip");
    let path = dir.join("pack.json");
    fs::write(&path, seed_pack_text()).expect("the pack writes");
    let loaded = load_seed_pack(&path).expect("the written pack loads");
    assert_eq!(loaded.len(), 228);
    let ids: Vec<String> = loaded
        .iter()
        .map(|entry| match entry.get("id") {
            Some(JsonValue::Str(text)) => text.clone(),
            other => panic!("the entry carries its id: {other:?}"),
        })
        .collect();
    assert_eq!(ids[227], "seed-227");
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
        written.contains("\"canaryfield-seeds/55\""),
        "the written pack carries the fifty fifth format"
    );
    let _ = fs::remove_dir_all(&dir);
}
