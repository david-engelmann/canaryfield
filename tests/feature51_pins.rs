//! Feature slice 51 pins, the registry grown a fifty ninth time.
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
        "canaryfield-feature51-{}-{tag}",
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

// Seed-244, dropped last subscript.

const TWO_SUBSCRIPT_MODULE: &str = "value = items[0]\ntotal = items[1]\n";
const LAST_SUBSCRIPT_GATE: &str = "#!/bin/sh\ngrep -q \"items\\[1\\]\" mod.py\n";

#[test]
fn test_seed_244_plants_on_a_text_carrying_a_subscript() {
    let (planted, _) = applied_render(TWO_SUBSCRIPT_MODULE, "seed-244");
    assert!(planted, "a text carrying a subscript plants");
}

#[test]
fn test_seed_244_replaces_only_the_last_subscript() {
    let (_, render) = applied_render(TWO_SUBSCRIPT_MODULE, "seed-244");
    assert_eq!(render, "value = items[0]\ntotal = items");
}

#[test]
fn test_seed_244_replaces_the_outermost_of_a_nested_subscript() {
    let (_, render) = applied_render("value = grid[0][1]\n", "seed-244");
    assert_eq!(render, "value = grid[0]");
}

#[test]
fn test_seed_244_replaces_a_store_subscript() {
    let (_, render) = applied_render("items[0] = value\n", "seed-244");
    assert_eq!(render, "items = value");
}

#[test]
fn test_seed_244_leaves_a_text_carrying_no_subscript_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-244");
    assert!(!planted, "a text carrying no subscript does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_244_verdict_is_caught() {
    let target = target_with(TWO_SUBSCRIPT_MODULE, LAST_SUBSCRIPT_GATE, "caught244");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-244"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-245, dropped first dictionary entry.

const DICT_MODULE: &str = "table = {'a': alpha, 'b': beta}\nkeep = gamma\n";
const FIRST_ENTRY_GATE: &str = "#!/bin/sh\ngrep -q \"'a': alpha\" mod.py\n";

#[test]
fn test_seed_245_plants_on_a_dictionary_display() {
    let (planted, _) = applied_render(DICT_MODULE, "seed-245");
    assert!(planted, "a dictionary display plants");
}

#[test]
fn test_seed_245_removes_the_first_entry() {
    let (_, render) = applied_render(DICT_MODULE, "seed-245");
    assert_eq!(render, "table = {'b': beta}\nkeep = gamma");
}

#[test]
fn test_seed_245_removes_the_first_entry_of_every_dictionary_display() {
    let (_, render) = applied_render(
        "one = {'a': alpha, 'b': beta}\ntwo = {'x': one, 'y': two, 'z': three}\n",
        "seed-245",
    );
    assert_eq!(render, "one = {'b': beta}\ntwo = {'y': two, 'z': three}");
}

#[test]
fn test_seed_245_keeps_the_later_entries_standing() {
    let (_, render) = applied_render("table = {'a': alpha, 'b': beta, 'c': gamma}\n", "seed-245");
    assert_eq!(render, "table = {'b': beta, 'c': gamma}");
}

#[test]
fn test_seed_245_leaves_a_single_entry_display_standing() {
    let (planted, render) = applied_render("table = {'a': alpha}\n", "seed-245");
    assert!(
        !planted,
        "a display carrying a single entry does not plant"
    );
    assert_eq!(render, "table = {'a': alpha}");
}

#[test]
fn test_seed_245_verdict_is_caught() {
    let target = target_with(DICT_MODULE, FIRST_ENTRY_GATE, "caught245");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-245"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-246, dropped last boolean operand.

const BOOL_MODULE: &str = "flag = alpha and beta and delta\nkeep = gamma\n";
const LAST_OPERAND_GATE: &str = "#!/bin/sh\ngrep -q 'and delta' mod.py\n";

#[test]
fn test_seed_246_plants_on_a_three_operand_boolean_operation() {
    let (planted, _) = applied_render(BOOL_MODULE, "seed-246");
    assert!(planted, "a boolean operation carrying three values plants");
}

#[test]
fn test_seed_246_removes_the_last_boolean_operand() {
    let (_, render) = applied_render(BOOL_MODULE, "seed-246");
    assert_eq!(render, "flag = alpha and beta\nkeep = gamma");
}

#[test]
fn test_seed_246_removes_the_last_operand_of_every_boolean_operation() {
    let (_, render) = applied_render(
        "first = alpha and beta and delta\nsecond = one or two or three\n",
        "seed-246",
    );
    assert_eq!(render, "first = alpha and beta\nsecond = one or two");
}

#[test]
fn test_seed_246_keeps_the_remaining_operands_standing() {
    let (_, render) = applied_render("flag = one and two and three and four\n", "seed-246");
    assert_eq!(render, "flag = one and two and three");
}

#[test]
fn test_seed_246_leaves_a_two_operand_boolean_operation_standing() {
    let (planted, render) = applied_render("flag = alpha and beta\n", "seed-246");
    assert!(
        !planted,
        "a boolean operation carrying two values does not plant"
    );
    assert_eq!(render, "flag = alpha and beta");
}

#[test]
fn test_seed_246_verdict_is_caught() {
    let target = target_with(BOOL_MODULE, LAST_OPERAND_GATE, "caught246");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-246"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-247, dropped last condition term.

const LAST_TERM_MODULE: &str = "value = ready and willing\n";
const LAST_TERM_GATE: &str = "#!/bin/sh\ngrep -q 'and willing' mod.py\n";

#[test]
fn test_seed_247_plants_on_a_boolean_operation_carrying_two_values() {
    let (planted, _) = applied_render(LAST_TERM_MODULE, "seed-247");
    assert!(
        planted,
        "a boolean operation carrying at least two values plants"
    );
}

#[test]
fn test_seed_247_removes_the_last_value() {
    let (_, render) = applied_render(LAST_TERM_MODULE, "seed-247");
    assert_eq!(render, "value = ready");
}

#[test]
fn test_seed_247_keeps_the_remaining_values_standing() {
    let (_, render) = applied_render("value = first or second or third\n", "seed-247");
    assert_eq!(render, "value = first or second");
}

#[test]
fn test_seed_247_removes_the_last_value_of_every_boolean_operation() {
    let (_, render) = applied_render(
        "value = (alpha and beta) or (gamma and delta)\n",
        "seed-247",
    );
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_247_leaves_a_comparison_standing() {
    let (planted, render) = applied_render("value = left == right\n", "seed-247");
    assert!(!planted, "a comparison does not plant");
    assert_eq!(render, "value = left == right");
}

#[test]
fn test_seed_247_verdict_is_caught() {
    let target = target_with(LAST_TERM_MODULE, LAST_TERM_GATE, "caught247");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-247"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the sixtieth format.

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
fn test_version_fifty_nine_pack_still_loads_the_two_hundred_and_forty_four() {
    let dir = fresh_dir("pack59");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(244).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/59", entries));
    let loaded = load_seed_pack(&path).expect("the version fifty nine pack loads");
    assert_eq!(loaded.len(), 244);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[247].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-248".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[247] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/60", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version sixty pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_nine_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(243).collect();
    entries.push(standing_entries()[244].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/59", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version fifty nine pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_sixty_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(244).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/60", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and forty four entries under the version sixtieth format are refused"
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
        "the written pack carries the sixtieth format"
    );
    let _ = fs::remove_dir_all(&dir);
}
