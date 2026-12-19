//! Feature slice 54 pins, the registry grown a sixty third time.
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
        "canaryfield-feature54-{}-{tag}",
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
fn test_registry_has_two_hundred_and_sixty_eight_unique_seeds() {
    assert_eq!(SEEDS.len(), 268, "the registry stands at 260 seeds");
    let mut ids: Vec<&str> = SEEDS.iter().map(|seed| seed.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 268, "every seed id stands unique");
    assert_eq!(SEEDS[267].id, "seed-267", "the last seed stands at 259");
}

// Seed-256, dropped first slice bound.

const TWO_SLICE_MODULE: &str = "first = items[1:9]\nsecond = items[2:8]\n";
const FIRST_SLICE_GATE: &str = "#!/bin/sh\ngrep -q '1:9' mod.py\n";

#[test]
fn test_seed_256_plants_on_a_text_carrying_a_slice_bound() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-256");
    assert!(planted, "a text carrying a slice bound plants");
}

#[test]
fn test_seed_256_removes_the_first_slice_bound() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-256");
    assert_eq!(render, "first = items[:9]\nsecond = items[2:8]");
}

#[test]
fn test_seed_256_falls_to_the_upper_bound_where_no_lower_stands() {
    let (_, render) = applied_render("value = items[:9]\n", "seed-256");
    assert_eq!(render, "value = items[:]");
}

#[test]
fn test_seed_256_skips_a_slice_carrying_no_bound() {
    let source = "first = items[:]\nsecond = items[1:9]\n";
    let (planted, render) = applied_render(source, "seed-256");
    assert!(planted, "the second slice carries a bound and plants");
    assert_eq!(render, "first = items[:]\nsecond = items[:9]");
}

#[test]
fn test_seed_256_reads_a_slice_carried_in_a_tuple_subscript() {
    let (_, render) = applied_render("value = grid[0:2, 3:5]\n", "seed-256");
    assert_eq!(render, "value = grid[:2, 3:5]");
}

#[test]
fn test_seed_256_removes_a_slice_nested_inside_the_removed_bound() {
    let (_, render) = applied_render("value = a[len(b[1:2]):3]\n", "seed-256");
    assert_eq!(render, "value = a[:3]");
}

#[test]
fn test_seed_256_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, FIRST_SLICE_GATE, "caught256");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-256"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-257, dropped last slice bound.

const LAST_SLICE_GATE: &str = "#!/bin/sh\ngrep -q '2:8' mod.py\n";

#[test]
fn test_seed_257_plants_on_a_text_carrying_a_slice_bound() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-257");
    assert!(planted, "a text carrying a slice bound plants");
}

#[test]
fn test_seed_257_removes_the_last_slice_bound() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-257");
    assert_eq!(render, "first = items[1:9]\nsecond = items[:8]");
}

#[test]
fn test_seed_257_falls_to_the_upper_bound_at_the_last_slice() {
    let source = "first = items[1:9]\nsecond = items[:8]\n";
    let (_, render) = applied_render(source, "seed-257");
    assert_eq!(render, "first = items[1:9]\nsecond = items[:]");
}

#[test]
fn test_seed_257_leaves_a_text_carrying_no_slice_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-257");
    assert!(!planted, "a text carrying no slice does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_257_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, LAST_SLICE_GATE, "caught257");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-257"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-258, dropped earlier slice bound of a text.

const EARLIER_BOUND_GATE: &str = "#!/bin/sh\ngrep -q '1:9' mod.py\n";

#[test]
fn test_seed_258_plants_on_a_text_carrying_a_both_bounds_slice() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-258");
    assert!(planted, "a text carrying a both bounds slice plants");
}

#[test]
fn test_seed_258_removes_the_earlier_bound_of_the_first_both_bounds_slice() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-258");
    assert_eq!(render, "first = items[:9]\nsecond = items[2:8]");
}

#[test]
fn test_seed_258_skips_a_lower_only_slice_for_a_later_both_bounds_slice() {
    let source = "first = items[1:]\nsecond = items[2:8]\n";
    let (planted, render) = applied_render(source, "seed-258");
    assert!(planted, "the second slice carries both bounds and plants");
    assert_eq!(render, "first = items[1:]\nsecond = items[:8]");
}

#[test]
fn test_seed_258_reads_a_both_bounds_slice_carried_in_a_tuple_subscript() {
    let (_, render) = applied_render("value = grid[0:2, 3:5]\n", "seed-258");
    assert_eq!(render, "value = grid[:2, 3:5]");
}

#[test]
fn test_seed_258_leaves_a_text_carrying_no_both_bounds_slice_standing() {
    let source = "first = items[1:]\nsecond = items[:8]\n";
    let (planted, render) = applied_render(source, "seed-258");
    assert!(
        !planted,
        "a text whose slices each carry one bound does not plant"
    );
    assert_eq!(render, "first = items[1:]\nsecond = items[:8]");
}

#[test]
fn test_seed_258_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, EARLIER_BOUND_GATE, "caught258");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-258"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-259, dropped later slice bound of a text.

const LATER_BOUND_GATE: &str = "#!/bin/sh\ngrep -q '1:9' mod.py\n";

#[test]
fn test_seed_259_plants_on_a_text_carrying_a_both_bounds_slice() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-259");
    assert!(planted, "a text carrying a both bounds slice plants");
}

#[test]
fn test_seed_259_removes_the_later_bound_of_the_first_both_bounds_slice() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-259");
    assert_eq!(render, "first = items[1:]\nsecond = items[2:8]");
}

#[test]
fn test_seed_259_skips_an_upper_only_slice_for_a_later_both_bounds_slice() {
    let source = "first = items[:9]\nsecond = items[2:8]\n";
    let (planted, render) = applied_render(source, "seed-259");
    assert!(planted, "the second slice carries both bounds and plants");
    assert_eq!(render, "first = items[:9]\nsecond = items[2:]");
}

#[test]
fn test_seed_259_leaves_a_text_carrying_no_both_bounds_slice_standing() {
    let source = "first = items[:9]\nsecond = items[2:]\n";
    let (planted, render) = applied_render(source, "seed-259");
    assert!(
        !planted,
        "a text whose slices each carry one bound does not plant"
    );
    assert_eq!(render, "first = items[:9]\nsecond = items[2:]");
}

#[test]
fn test_seed_259_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, LATER_BOUND_GATE, "caught259");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-259"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the sixty third format.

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
fn test_version_sixty_two_pack_still_loads_the_two_hundred_and_fifty_six() {
    let dir = fresh_dir("pack62");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(256).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/62", entries));
    let loaded = load_seed_pack(&path).expect("the version sixty two pack loads");
    assert_eq!(loaded.len(), 256);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_three_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[259].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-260".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[259] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/63", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version sixty three pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_two_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(255).collect();
    entries.push(standing_entries()[256].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/62", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version sixty two pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_sixty_three_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(256).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/63", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and fifty six entries under the version sixty third format are refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_seed_pack_round_trip() {
    let dir = fresh_dir("packroundtrip");
    let path = dir.join("pack.json");
    fs::write(&path, seed_pack_text()).expect("the pack writes");
    let loaded = load_seed_pack(&path).expect("the written pack loads");
    assert_eq!(loaded.len(), 268);
    let ids: Vec<String> = loaded
        .iter()
        .map(|entry| match entry.get("id") {
            Some(JsonValue::Str(text)) => text.clone(),
            other => panic!("the entry carries its id: {other:?}"),
        })
        .collect();
    assert_eq!(ids[267], "seed-267");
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
        written.contains("\"canaryfield-seeds/65\""),
        "the written pack carries the sixty third format"
    );
    let _ = fs::remove_dir_all(&dir);
}
