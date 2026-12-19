//! Feature slice 56 pins, the registry grown a sixty fifth time.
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
        "canaryfield-feature56-{}-{tag}",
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
    assert_eq!(SEEDS.len(), 268, "the registry stands at 268 seeds");
    let mut ids: Vec<&str> = SEEDS.iter().map(|seed| seed.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 268, "every seed id stands unique");
    assert_eq!(SEEDS[267].id, "seed-267", "the last seed stands at 267");
    let grown = [
        (
            "seed-264",
            "dropped last slice bound pair of a text",
            "boundary error",
        ),
        (
            "seed-265",
            "swapped last slice bounds of a text",
            "wrong data",
        ),
        ("seed-266", "dropped match capture name", "wrong branch"),
        ("seed-267", "dropped match star name", "wrong branch"),
    ];
    for (offset, (id, name, defect_class)) in grown.iter().enumerate() {
        let seed = &SEEDS[264 + offset];
        assert_eq!(seed.id, *id, "the grown seed stands in registry order");
        assert_eq!(seed.name, *name, "the grown seed carries its name");
        assert_eq!(
            seed.defect_class, *defect_class,
            "the grown seed carries its defect class"
        );
    }
}

// Seed-264, dropped last slice bound pair of a text.

const TWO_SLICE_MODULE: &str = "first = items[1:9]\nsecond = items[2:8]\n";
const LAST_GATE: &str = "#!/bin/sh\ngrep -q '2:8' mod.py\n";

#[test]
fn test_seed_264_plants_on_a_text_carrying_a_both_bounds_slice() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-264");
    assert!(planted, "a text carrying a both bounds slice plants");
}

#[test]
fn test_seed_264_removes_both_bounds_of_the_last_both_bounds_slice() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-264");
    assert_eq!(render, "first = items[1:9]\nsecond = items[:]");
}

#[test]
fn test_seed_264_skips_one_bound_slices_standing_after_a_both_bounds_slice() {
    let source = "first = items[2:8]\nsecond = items[1:]\nthird = items[:8]\n";
    let (planted, render) = applied_render(source, "seed-264");
    assert!(planted, "the first slice carries both bounds and plants");
    assert_eq!(
        render,
        "first = items[:]\nsecond = items[1:]\nthird = items[:8]"
    );
}

#[test]
fn test_seed_264_reads_a_both_bounds_slice_carried_in_a_tuple_subscript() {
    let (_, render) = applied_render("value = grid[0:2, 3:5]\n", "seed-264");
    assert_eq!(render, "value = grid[0:2, :]");
}

#[test]
fn test_seed_264_leaves_a_text_carrying_no_both_bounds_slice_standing() {
    let source = "first = items[1:]\nsecond = items[:8]\n";
    let (planted, render) = applied_render(source, "seed-264");
    assert!(
        !planted,
        "a text whose slices each carry one bound does not plant"
    );
    assert_eq!(render, "first = items[1:]\nsecond = items[:8]");
}

#[test]
fn test_seed_264_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, LAST_GATE, "caught264");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-264"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-265, swapped last slice bounds of a text.

#[test]
fn test_seed_265_plants_on_a_text_carrying_a_both_bounds_slice() {
    let (planted, _) = applied_render(TWO_SLICE_MODULE, "seed-265");
    assert!(planted, "a text carrying a both bounds slice plants");
}

#[test]
fn test_seed_265_exchanges_the_bounds_of_the_last_both_bounds_slice() {
    let (_, render) = applied_render(TWO_SLICE_MODULE, "seed-265");
    assert_eq!(render, "first = items[1:9]\nsecond = items[8:2]");
}

#[test]
fn test_seed_265_stands_made_and_changes_nothing_on_identical_bounds_at_the_last_slice() {
    let source = "first = items[1:9]\nsecond = items[2:2]\n";
    let (planted, render) = applied_render(source, "seed-265");
    assert!(planted, "the exchange stands made on identical bounds");
    assert_eq!(render, "first = items[1:9]\nsecond = items[2:2]");
}

#[test]
fn test_seed_265_skips_a_one_bound_slice_for_an_earlier_both_bounds_slice() {
    let source = "first = items[2:8]\nsecond = items[1:]\n";
    let (planted, render) = applied_render(source, "seed-265");
    assert!(planted, "the first slice carries both bounds and plants");
    assert_eq!(render, "first = items[8:2]\nsecond = items[1:]");
}

#[test]
fn test_seed_265_reads_a_both_bounds_slice_carried_in_a_tuple_subscript() {
    let (_, render) = applied_render("value = grid[0:2, 3:5]\n", "seed-265");
    assert_eq!(render, "value = grid[0:2, 5:3]");
}

#[test]
fn test_seed_265_verdict_is_caught() {
    let target = target_with(TWO_SLICE_MODULE, LAST_GATE, "caught265");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-265"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-266, dropped match capture name.

const CAPTURE_MODULE: &str =
    "match value:\n    case [1, x]:\n        hit = x\n    case _:\n        hit = 0\n";
const CAPTURE_GATE: &str = "#!/bin/sh\ngrep -q '1, x' mod.py\n";

#[test]
fn test_seed_266_plants_on_a_text_carrying_a_named_capture() {
    let (planted, _) = applied_render(CAPTURE_MODULE, "seed-266");
    assert!(planted, "a text carrying a named capture plants");
}

#[test]
fn test_seed_266_removes_the_capture_name() {
    let (_, render) = applied_render(CAPTURE_MODULE, "seed-266");
    assert_eq!(
        render,
        "match value:\n    case [1, _]:\n        hit = x\n    case _:\n        hit = 0"
    );
}

#[test]
fn test_seed_266_keeps_the_subpattern_of_a_capture_whose_name_it_removes() {
    let source =
        "match value:\n    case [1 as x]:\n        hit = x\n    case _:\n        hit = 0\n";
    let (planted, render) = applied_render(source, "seed-266");
    assert!(planted, "a capture carrying a subpattern plants");
    assert_eq!(
        render,
        "match value:\n    case [1 as _]:\n        hit = x\n    case _:\n        hit = 0"
    );
    let source = "match value:\n    case Point(x=0, y=0) as point:\n        hit = point\n    case _:\n        hit = 0\n";
    let (planted, render) = applied_render(source, "seed-266");
    assert!(planted, "a class capture carrying a subpattern plants");
    assert_eq!(
        render,
        "match value:\n    case Point(x=0, y=0) as _:\n        hit = point\n    case _:\n        hit = 0"
    );
}

#[test]
fn test_seed_266_leaves_a_text_whose_patterns_carry_no_capture_name_standing() {
    let source = "match value:\n    case [1, 2]:\n        hit = 1\n    case _:\n        hit = 0\n";
    let (planted, render) = applied_render(source, "seed-266");
    assert!(
        !planted,
        "a text whose patterns carry no capture name does not plant"
    );
    assert_eq!(
        render,
        "match value:\n    case [1, 2]:\n        hit = 1\n    case _:\n        hit = 0"
    );
}

#[test]
fn test_seed_266_leaves_a_text_carrying_no_match_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-266");
    assert!(!planted, "a text carrying no match does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_266_verdict_is_caught() {
    let target = target_with(CAPTURE_MODULE, CAPTURE_GATE, "caught266");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-266"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-267, dropped match star name.

const STAR_MODULE: &str =
    "match value:\n    case [first, *rest]:\n        hit = rest\n    case _:\n        hit = 0\n";
const STAR_GATE: &str = "#!/bin/sh\ngrep -qF '*rest' mod.py\n";

#[test]
fn test_seed_267_plants_on_a_text_carrying_a_named_star() {
    let (planted, _) = applied_render(STAR_MODULE, "seed-267");
    assert!(planted, "a text carrying a named star plants");
}

#[test]
fn test_seed_267_removes_the_star_name() {
    let (_, render) = applied_render(STAR_MODULE, "seed-267");
    assert_eq!(
        render,
        "match value:\n    case [first, *_]:\n        hit = rest\n    case _:\n        hit = 0"
    );
}

#[test]
fn test_seed_267_leaves_a_sequence_pattern_whose_star_carries_no_name_standing() {
    let source = "match value:\n    case [first, *_]:\n        hit = 0\n";
    let (planted, render) = applied_render(source, "seed-267");
    assert!(
        !planted,
        "a sequence pattern whose star carries no name does not plant"
    );
    assert_eq!(
        render,
        "match value:\n    case [first, *_]:\n        hit = 0"
    );
}

#[test]
fn test_seed_267_leaves_a_text_carrying_no_match_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-267");
    assert!(!planted, "a text carrying no match does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_267_verdict_is_caught() {
    let target = target_with(STAR_MODULE, STAR_GATE, "caught267");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-267"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the sixty fifth format.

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
fn test_version_sixty_four_pack_still_loads_the_two_hundred_and_sixty_four() {
    let dir = fresh_dir("pack64");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(264).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/64", entries));
    let loaded = load_seed_pack(&path).expect("the version sixty four pack loads");
    assert_eq!(loaded.len(), 264);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_five_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[267].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-268".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[267] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/65", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version sixty five pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_four_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(263).collect();
    entries.push(standing_entries()[264].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/64", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version sixty four pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_sixty_five_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(264).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/65", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and sixty four entries under the version sixty fifth format are refused"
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
        "the written pack carries the sixty fifth format"
    );
    let _ = fs::remove_dir_all(&dir);
}
