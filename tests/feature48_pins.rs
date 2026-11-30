//! Feature slice 48 pins, the registry grown a fifty sixth time.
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
        "canaryfield-feature48-{}-{tag}",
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
    assert_eq!(SEEDS[247].id, "seed-247", "the last seed stands at 235");
}

// Seed-232, inverted assert test.

const TWO_ASSERT_MODULE: &str = "assert alpha\nassert beta\n";
const ASSERT_GATE: &str = "#!/bin/sh\ngrep -q \"assert alpha\" mod.py\n";

#[test]
fn test_seed_232_plants_on_a_text_carrying_an_assert() {
    let (planted, _) = applied_render(TWO_ASSERT_MODULE, "seed-232");
    assert!(planted, "a text carrying an assert plants");
}

#[test]
fn test_seed_232_wraps_a_bare_assert_test_in_a_negation() {
    let (_, render) = applied_render("assert alpha\n", "seed-232");
    assert_eq!(render, "assert not alpha");
}

#[test]
fn test_seed_232_unwraps_a_negated_assert_test() {
    let (_, render) = applied_render("assert not alpha\n", "seed-232");
    assert_eq!(render, "assert alpha");
}

#[test]
fn test_seed_232_toggles_every_assert_in_a_text() {
    let (_, render) = applied_render(TWO_ASSERT_MODULE, "seed-232");
    assert_eq!(render, "assert not alpha\nassert not beta");
}

#[test]
fn test_seed_232_leaves_the_assert_message_standing() {
    let (_, render) = applied_render("assert alpha, 'held'\n", "seed-232");
    assert_eq!(render, "assert not alpha, 'held'");
}

#[test]
fn test_seed_232_leaves_a_text_carrying_no_assert_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-232");
    assert!(!planted, "a text carrying no assert does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_232_verdict_is_caught() {
    let target = target_with(TWO_ASSERT_MODULE, ASSERT_GATE, "caught232");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-232"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-233, swapped dict comprehension entry.

const DICTCOMP_MODULE: &str = "table = {alpha: beta for alpha in gamma}\n";
const DICTCOMP_GATE: &str = "#!/bin/sh\ngrep -q \"{alpha: beta for alpha in gamma}\" mod.py\n";

#[test]
fn test_seed_233_plants_on_a_dict_comprehension() {
    let (planted, _) = applied_render(DICTCOMP_MODULE, "seed-233");
    assert!(planted, "a dict comprehension plants");
}

#[test]
fn test_seed_233_swaps_the_key_and_the_value() {
    let (_, render) = applied_render(DICTCOMP_MODULE, "seed-233");
    assert_eq!(render, "table = {beta: alpha for alpha in gamma}");
}

#[test]
fn test_seed_233_swaps_every_dict_comprehension_in_a_text() {
    let source =
        "first = {alpha: beta for alpha in gamma}\nsecond = {delta: epsilon for delta in zeta}\n";
    let (_, render) = applied_render(source, "seed-233");
    assert_eq!(
        render,
        "first = {beta: alpha for alpha in gamma}\nsecond = {epsilon: delta for delta in zeta}"
    );
}

#[test]
fn test_seed_233_leaves_a_dict_display_standing() {
    let (planted, render) = applied_render("table = {alpha: beta}\n", "seed-233");
    assert!(!planted, "a dict display does not plant");
    assert_eq!(render, "table = {alpha: beta}");
}

#[test]
fn test_seed_233_leaves_a_list_comprehension_standing() {
    let (planted, render) = applied_render("table = [alpha for alpha in gamma]\n", "seed-233");
    assert!(!planted, "a list comprehension does not plant");
    assert_eq!(render, "table = [alpha for alpha in gamma]");
}

#[test]
fn test_seed_233_verdict_is_caught() {
    let target = target_with(DICTCOMP_MODULE, DICTCOMP_GATE, "caught233");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-233"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-234, inverted first assert test.

const FIRST_ASSERT_GATE: &str = "#!/bin/sh\ngrep -q \"assert alpha\" mod.py\n";

#[test]
fn test_seed_234_plants_on_a_text_carrying_an_assert() {
    let (planted, _) = applied_render(TWO_ASSERT_MODULE, "seed-234");
    assert!(planted, "a text carrying an assert plants");
}

#[test]
fn test_seed_234_toggles_only_the_first_assert() {
    let (_, render) = applied_render(TWO_ASSERT_MODULE, "seed-234");
    assert_eq!(render, "assert not alpha\nassert beta");
}

#[test]
fn test_seed_234_unwraps_a_negated_first_assert() {
    let (_, render) = applied_render("assert not alpha\nassert beta\n", "seed-234");
    assert_eq!(render, "assert alpha\nassert beta");
}

#[test]
fn test_seed_234_toggles_an_assert_in_a_later_statement() {
    let (_, render) = applied_render("value = alpha\nassert beta\n", "seed-234");
    assert_eq!(render, "value = alpha\nassert not beta");
}

#[test]
fn test_seed_234_leaves_a_text_carrying_no_assert_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-234");
    assert!(!planted, "a text carrying no assert does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_234_verdict_is_caught() {
    let target = target_with(TWO_ASSERT_MODULE, FIRST_ASSERT_GATE, "caught234");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-234"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-235, inverted last assert test.

const LAST_ASSERT_GATE: &str = "#!/bin/sh\ngrep -q \"assert beta\" mod.py\n";

#[test]
fn test_seed_235_plants_on_a_text_carrying_an_assert() {
    let (planted, _) = applied_render(TWO_ASSERT_MODULE, "seed-235");
    assert!(planted, "a text carrying an assert plants");
}

#[test]
fn test_seed_235_toggles_only_the_last_assert() {
    let (_, render) = applied_render(TWO_ASSERT_MODULE, "seed-235");
    assert_eq!(render, "assert alpha\nassert not beta");
}

#[test]
fn test_seed_235_unwraps_a_negated_last_assert() {
    let (_, render) = applied_render("assert alpha\nassert not beta\n", "seed-235");
    assert_eq!(render, "assert alpha\nassert beta");
}

#[test]
fn test_seed_235_leaves_a_text_carrying_no_assert_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-235");
    assert!(!planted, "a text carrying no assert does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_235_verdict_is_caught() {
    let target = target_with(TWO_ASSERT_MODULE, LAST_ASSERT_GATE, "caught235");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-235"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the fifty seventh format.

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
fn test_version_fifty_six_pack_still_loads_the_two_hundred_and_thirty_two() {
    let dir = fresh_dir("pack56");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(232).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/56", entries));
    let loaded = load_seed_pack(&path).expect("the version fifty six pack loads");
    assert_eq!(loaded.len(), 232);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_seven_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[235].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-236".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[235] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/57", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version fifty seven pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_six_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(231).collect();
    entries.push(standing_entries()[232].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/56", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version fifty six pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_fifty_seven_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(232).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/57", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and thirty two entries under the version fifty seventh format are refused"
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
        "the written pack carries the fifty seventh format"
    );
    let _ = fs::remove_dir_all(&dir);
}
