//! Feature slice 47 pins, the registry grown a fifty fifth time.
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
        "canaryfield-feature47-{}-{tag}",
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
    assert_eq!(SEEDS[247].id, "seed-247", "the last seed stands at 231");
}

// Seed-228, dropped first negation.

const TWO_NEGATION_MODULE: &str = "first = -alpha\nsecond = -beta\n";
const FIRST_NEGATION_GATE: &str = "#!/bin/sh\ngrep -q \"first = -alpha\" mod.py\n";

#[test]
fn test_seed_228_plants_on_a_text_carrying_a_negation() {
    let (planted, _) = applied_render(TWO_NEGATION_MODULE, "seed-228");
    assert!(planted, "a text carrying a negation plants");
}

#[test]
fn test_seed_228_replaces_only_the_first_negation() {
    let (_, render) = applied_render(TWO_NEGATION_MODULE, "seed-228");
    assert_eq!(render, "first = alpha\nsecond = -beta");
}

#[test]
fn test_seed_228_replaces_the_outermost_negation_of_a_chain() {
    let source = "value = --alpha\n";
    let (_, render) = applied_render(source, "seed-228");
    assert_eq!(render, "value = -alpha");
}

#[test]
fn test_seed_228_replaces_a_negation_in_a_later_statement() {
    let source = "value = alpha\nsecond = -beta\n";
    let (_, render) = applied_render(source, "seed-228");
    assert_eq!(render, "value = alpha\nsecond = beta");
}

#[test]
fn test_seed_228_leaves_a_logical_not_standing() {
    let (planted, render) = applied_render("value = not alpha\n", "seed-228");
    assert!(!planted, "a logical not does not plant");
    assert_eq!(render, "value = not alpha");
}

#[test]
fn test_seed_228_leaves_a_text_carrying_no_negation_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-228");
    assert!(!planted, "a text carrying no negation does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_228_verdict_is_caught() {
    let target = target_with(TWO_NEGATION_MODULE, FIRST_NEGATION_GATE, "caught228");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-228"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-229, dropped last logical not.

const TWO_NOT_MODULE: &str = "first = not alpha\nsecond = not beta\n";
const LAST_NOT_GATE: &str = "#!/bin/sh\ngrep -q \"second = not beta\" mod.py\n";

#[test]
fn test_seed_229_plants_on_a_text_carrying_a_logical_not() {
    let (planted, _) = applied_render(TWO_NOT_MODULE, "seed-229");
    assert!(planted, "a text carrying a logical not plants");
}

#[test]
fn test_seed_229_replaces_only_the_last_logical_not() {
    let (_, render) = applied_render(TWO_NOT_MODULE, "seed-229");
    assert_eq!(render, "first = not alpha\nsecond = beta");
}

#[test]
fn test_seed_229_replaces_the_outermost_not_of_a_chain() {
    let source = "value = not not alpha\n";
    let (_, render) = applied_render(source, "seed-229");
    assert_eq!(render, "value = not alpha");
}

#[test]
fn test_seed_229_leaves_a_negation_standing() {
    let (planted, render) = applied_render("value = -alpha\n", "seed-229");
    assert!(!planted, "a negation does not plant");
    assert_eq!(render, "value = -alpha");
}

#[test]
fn test_seed_229_leaves_a_text_carrying_no_logical_not_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-229");
    assert!(!planted, "a text carrying no logical not does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_229_verdict_is_caught() {
    let target = target_with(TWO_NOT_MODULE, LAST_NOT_GATE, "caught229");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-229"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-230, flipped arithmetic sign.

const SIGN_MODULE: &str = "value = -alpha\n";
const SIGN_GATE: &str = "#!/bin/sh\ngrep -q \"value = -alpha\" mod.py\n";

#[test]
fn test_seed_230_plants_on_a_negation() {
    let (planted, _) = applied_render(SIGN_MODULE, "seed-230");
    assert!(planted, "a negation plants");
}

#[test]
fn test_seed_230_flips_a_negation_to_an_affirmation() {
    let (_, render) = applied_render(SIGN_MODULE, "seed-230");
    assert_eq!(render, "value = +alpha");
}

#[test]
fn test_seed_230_flips_every_sign_in_a_text() {
    let source = "value = -alpha + -beta\n";
    let (_, render) = applied_render(source, "seed-230");
    assert_eq!(render, "value = +alpha + +beta");
}

#[test]
fn test_seed_230_flips_both_signs_of_a_chain() {
    let source = "value = --alpha\n";
    let (_, render) = applied_render(source, "seed-230");
    assert_eq!(render, "value = ++alpha");
}

#[test]
fn test_seed_230_leaves_a_logical_not_standing() {
    let (planted, render) = applied_render("value = not alpha\n", "seed-230");
    assert!(!planted, "a logical not does not plant");
    assert_eq!(render, "value = not alpha");
}

#[test]
fn test_seed_230_leaves_a_binary_minus_standing() {
    let (planted, render) = applied_render("value = alpha - beta\n", "seed-230");
    assert!(!planted, "a binary minus does not plant");
    assert_eq!(render, "value = alpha - beta");
}

#[test]
fn test_seed_230_verdict_is_caught() {
    let target = target_with(SIGN_MODULE, SIGN_GATE, "caught230");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-230"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-231, dropped conditional body.

const CONDITIONAL_MODULE: &str = "value = alpha if flag else beta\n";
const CONDITIONAL_GATE: &str = "#!/bin/sh\ngrep -q \"alpha if flag else beta\" mod.py\n";

#[test]
fn test_seed_231_plants_on_a_conditional_expression() {
    let (planted, _) = applied_render(CONDITIONAL_MODULE, "seed-231");
    assert!(planted, "a conditional expression plants");
}

#[test]
fn test_seed_231_replaces_the_expression_with_its_else_value() {
    let (_, render) = applied_render(CONDITIONAL_MODULE, "seed-231");
    assert_eq!(render, "value = beta");
}

#[test]
fn test_seed_231_replaces_a_chained_conditional_with_its_last_else_value() {
    let source = "value = alpha if flag else beta if other else gamma\n";
    let (_, render) = applied_render(source, "seed-231");
    assert_eq!(render, "value = gamma");
}

#[test]
fn test_seed_231_leaves_a_conditional_statement_standing() {
    let source = "if flag:\n    value = alpha\nelse:\n    value = beta\n";
    let (planted, render) = applied_render(source, "seed-231");
    assert!(!planted, "a conditional statement does not plant");
    assert_eq!(
        render,
        "if flag:\n    value = alpha\nelse:\n    value = beta"
    );
}

#[test]
fn test_seed_231_leaves_a_text_carrying_no_conditional_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-231");
    assert!(!planted, "a text carrying no conditional does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_231_verdict_is_caught() {
    let target = target_with(CONDITIONAL_MODULE, CONDITIONAL_GATE, "caught231");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-231"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the fifty sixth format.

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
fn test_version_fifty_five_pack_still_loads_the_two_hundred_and_twenty_eight() {
    let dir = fresh_dir("pack55");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(228).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/55", entries));
    let loaded = load_seed_pack(&path).expect("the version fifty five pack loads");
    assert_eq!(loaded.len(), 228);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_six_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[231].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-232".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[231] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/56", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version fifty six pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_fifty_five_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(227).collect();
    entries.push(standing_entries()[228].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/55", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version fifty five pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_fifty_six_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(228).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/56", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and twenty eight entries under the version fifty sixth format are refused"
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
        "the written pack carries the fifty sixth format"
    );
    let _ = fs::remove_dir_all(&dir);
}
