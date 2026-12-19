//! Feature slice 55 pins, the registry grown a sixty fourth time.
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
        "canaryfield-feature55-{}-{tag}",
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
    assert_eq!(SEEDS.len(), 268, "the registry stands at 264 seeds");
    let mut ids: Vec<&str> = SEEDS.iter().map(|seed| seed.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 268, "every seed id stands unique");
    assert_eq!(SEEDS[267].id, "seed-267", "the last seed stands at 263");
    let grown = [
        (
            "seed-260",
            "dropped slice bound pair of a text",
            "boundary error",
        ),
        ("seed-261", "swapped slice bounds of a text", "wrong data"),
        ("seed-262", "dropped match pattern element", "wrong branch"),
        ("seed-263", "swapped match pattern elements", "wrong branch"),
    ];
    for (offset, (id, name, defect_class)) in grown.iter().enumerate() {
        let seed = &SEEDS[260 + offset];
        assert_eq!(seed.id, *id, "the grown seed stands in registry order");
        assert_eq!(seed.name, *name, "the grown seed carries its name");
        assert_eq!(
            seed.defect_class, *defect_class,
            "the grown seed carries its defect class"
        );
    }
}

// Seed-260, dropped slice bound pair of a text.

const TWO_SLICE_MODULE: &str = "first = items[1:9]\nsecond = items[2:8]\n";
const PAIR_GATE: &str = "#!/bin/sh\ngrep -q '1:9' mod.py\n";

#[test]
fn test_seed_260_plants_on_a_text_carrying_a_both_bounds_slice() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-260");
    assert!(planted, "a text carrying a both bounds slice plants");
}

#[test]
fn test_seed_260_removes_both_bounds_of_the_first_both_bounds_slice() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-260");
    assert_eq!(render, "first = items[:]\nsecond = items[2:8]");
}

#[test]
fn test_seed_260_skips_one_bound_slices_for_a_later_both_bounds_slice() {
    let source = "first = items[1:]\nsecond = items[:8]\nthird = items[2:8]\n";
    let (planted, render) = applied_render(source, "seed-260");
    assert!(planted, "the third slice carries both bounds and plants");
    assert_eq!(
        render,
        "first = items[1:]\nsecond = items[:8]\nthird = items[:]"
    );
}

#[test]
fn test_seed_260_reads_a_both_bounds_slice_carried_in_a_tuple_subscript() {
    let (_, render) = applied_render("value = grid[0:2, 3:5]\n", "seed-260");
    assert_eq!(render, "value = grid[:, 3:5]");
}

#[test]
fn test_seed_260_leaves_a_text_carrying_no_both_bounds_slice_standing() {
    let source = "first = items[1:]\nsecond = items[:8]\n";
    let (planted, render) = applied_render(source, "seed-260");
    assert!(
        !planted,
        "a text whose slices each carry one bound does not plant"
    );
    assert_eq!(render, "first = items[1:]\nsecond = items[:8]");
}

#[test]
fn test_seed_260_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, PAIR_GATE, "caught260");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-260"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-261, swapped slice bounds of a text.

const SWAP_GATE: &str = "#!/bin/sh\ngrep -q '1:9' mod.py\n";

#[test]
fn test_seed_261_plants_on_a_text_carrying_a_both_bounds_slice() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-261");
    assert!(planted, "a text carrying a both bounds slice plants");
}

#[test]
fn test_seed_261_exchanges_the_bounds_of_the_first_both_bounds_slice() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-261");
    assert_eq!(render, "first = items[9:1]\nsecond = items[2:8]");
}

#[test]
fn test_seed_261_stands_made_and_changes_nothing_on_identical_bounds() {
    let (planted, render) = applied_render("value = items[2:2]\n", "seed-261");
    assert!(planted, "the exchange stands made on identical bounds");
    assert_eq!(render, "value = items[2:2]");
}

#[test]
fn test_seed_261_skips_a_one_bound_slice_for_a_later_both_bounds_slice() {
    let source = "first = items[1:]\nsecond = items[2:8]\n";
    let (planted, render) = applied_render(source, "seed-261");
    assert!(planted, "the second slice carries both bounds and plants");
    assert_eq!(render, "first = items[1:]\nsecond = items[8:2]");
}

#[test]
fn test_seed_261_reads_a_both_bounds_slice_carried_in_a_tuple_subscript() {
    let (_, render) = applied_render("value = grid[0:2, 3:5]\n", "seed-261");
    assert_eq!(render, "value = grid[2:0, 3:5]");
}

#[test]
fn test_seed_261_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, SWAP_GATE, "caught261");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-261"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-262, dropped match pattern element.

const MATCH_MODULE: &str =
    "match value:\n    case [1, x]:\n        hit = x\n    case _:\n        hit = 0\n";
const ONE_ELEMENT_MODULE: &str = "match value:\n    case [x]:\n        hit = x\n";
const PATTERN_GATE: &str = "#!/bin/sh\ngrep -q '1, x' mod.py\n";

#[test]
fn test_seed_262_plants_on_a_text_carrying_a_two_element_sequence_pattern() {
    let (planted, _) = applied_render(MATCH_MODULE, "seed-262");
    assert!(
        planted,
        "a text carrying a two element sequence pattern plants"
    );
}

#[test]
fn test_seed_262_removes_the_first_element_of_the_sequence_pattern() {
    let (_, render) = applied_render(MATCH_MODULE, "seed-262");
    assert_eq!(
        render,
        "match value:\n    case [x]:\n        hit = x\n    case _:\n        hit = 0"
    );
}

#[test]
fn test_seed_262_leaves_a_one_element_sequence_pattern_standing() {
    let (planted, render) = applied_render(ONE_ELEMENT_MODULE, "seed-262");
    assert!(
        !planted,
        "a sequence pattern carrying one element is never emptied whole"
    );
    assert_eq!(render, "match value:\n    case [x]:\n        hit = x");
}

#[test]
fn test_seed_262_leaves_a_text_carrying_no_match_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-262");
    assert!(!planted, "a text carrying no match does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_262_verdict_is_caught() {
    let target = target_with(MATCH_MODULE, PATTERN_GATE, "caught262");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-262"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-263, swapped match pattern elements.

#[test]
fn test_seed_263_plants_on_a_text_carrying_a_two_element_sequence_pattern() {
    let (planted, _) = applied_render(MATCH_MODULE, "seed-263");
    assert!(
        planted,
        "a text carrying a two element sequence pattern plants"
    );
}

#[test]
fn test_seed_263_exchanges_the_first_two_elements_of_the_sequence_pattern() {
    let (_, render) = applied_render(MATCH_MODULE, "seed-263");
    assert_eq!(
        render,
        "match value:\n    case [x, 1]:\n        hit = x\n    case _:\n        hit = 0"
    );
}

#[test]
fn test_seed_263_leaves_a_one_element_sequence_pattern_standing() {
    let (planted, render) = applied_render(ONE_ELEMENT_MODULE, "seed-263");
    assert!(
        !planted,
        "a sequence pattern carrying one element is never read by the swap"
    );
    assert_eq!(render, "match value:\n    case [x]:\n        hit = x");
}

#[test]
fn test_seed_263_leaves_a_text_carrying_no_match_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-263");
    assert!(!planted, "a text carrying no match does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_263_verdict_is_caught() {
    let target = target_with(MATCH_MODULE, PATTERN_GATE, "caught263");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-263"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the sixty fourth format.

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
fn test_version_sixty_three_pack_still_loads_the_two_hundred_and_sixty() {
    let dir = fresh_dir("pack63");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(260).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/63", entries));
    let loaded = load_seed_pack(&path).expect("the version sixty three pack loads");
    assert_eq!(loaded.len(), 260);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_four_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[263].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-264".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[263] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/64", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version sixty four pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_three_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(259).collect();
    entries.push(standing_entries()[260].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/63", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version sixty three pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_sixty_four_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(260).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/64", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and sixty entries under the version sixty fourth format are refused"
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
        "the written pack carries the sixty fourth format"
    );
    let _ = fs::remove_dir_all(&dir);
}

// The amendment the first proving pins. A slice or a pattern standing
// inside a removed part is removed with it.

#[test]
fn test_seed_two_sixty_removes_a_slice_standing_inside_a_removed_bound() {
    let (planted, render) = applied_render("value = outer[inner[1:2]:3]\n", "seed-260");
    assert!(planted, "the bound pair drop plants on the text");
    assert_eq!(render, "value = outer[:]");
}

#[test]
fn test_seed_two_sixty_two_removes_a_pattern_standing_inside_the_removed_first_element() {
    let (planted, render) = applied_render(
        "match value:\n    case [[x], y]:\n        pass\n",
        "seed-262",
    );
    assert!(planted, "the element drop plants on the text");
    assert_eq!(render, "match value:\n    case [y]:\n        pass");
}
