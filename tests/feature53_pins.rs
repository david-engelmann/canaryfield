//! Feature slice 53 pins, the registry grown a sixty second time.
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
        "canaryfield-feature53-{}-{tag}",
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
    assert_eq!(SEEDS.len(), 268, "the registry stands at 256 seeds");
    let mut ids: Vec<&str> = SEEDS.iter().map(|seed| seed.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 268, "every seed id stands unique");
    assert_eq!(SEEDS[267].id, "seed-267", "the last seed stands at 255");
}

// Seed-252, dropped last keyword argument of a text.

const KEYWORD_TEXT_MODULE: &str = "run(alpha, mode='fast', level=2)\n";
const LAST_KEYWORD_GATE: &str = "#!/bin/sh\ngrep -q 'level=2' mod.py\n";

#[test]
fn test_seed_252_plants_on_a_text_carrying_a_keyword_argument() {
    let (planted, _) = applied_render(KEYWORD_TEXT_MODULE, "seed-252");
    assert!(planted, "a text carrying a keyword argument plants");
}

#[test]
fn test_seed_252_removes_the_last_keyword_argument_of_the_text() {
    let (_, render) = applied_render(KEYWORD_TEXT_MODULE, "seed-252");
    assert_eq!(render, "run(alpha, mode='fast')");
}

#[test]
fn test_seed_252_removes_the_last_call_keyword_and_no_earlier_one() {
    let (_, render) = applied_render("first(mode='a')\nsecond(mode='b')\n", "seed-252");
    assert_eq!(render, "first(mode='a')\nsecond()");
}

#[test]
fn test_seed_252_leaves_an_unpacking_only_call_standing() {
    let (planted, render) = applied_render("run(**opts)\n", "seed-252");
    assert!(
        !planted,
        "a call carrying only an unpacking keyword does not plant"
    );
    assert_eq!(render, "run(**opts)");
}

#[test]
fn test_seed_252_verdict_is_caught() {
    let target = target_with(KEYWORD_TEXT_MODULE, LAST_KEYWORD_GATE, "caught252");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-252"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-253, dropped last decorator of a text.

const TWO_DECORATED_MODULE: &str =
    "@one\ndef first():\n    return 1\n@two\n@three\ndef second():\n    return 2\n";
const LAST_DECORATOR_GATE: &str = "#!/bin/sh\ngrep -q '@three' mod.py\n";

#[test]
fn test_seed_253_plants_on_a_text_carrying_a_decorator() {
    let (planted, _) = applied_render(TWO_DECORATED_MODULE, "seed-253");
    assert!(planted, "a text carrying a decorator plants");
}

#[test]
fn test_seed_253_removes_the_last_decorator_of_the_text() {
    let (_, render) = applied_render(TWO_DECORATED_MODULE, "seed-253");
    assert_eq!(
        render,
        "@one\ndef first():\n    return 1\n\n@two\ndef second():\n    return 2"
    );
}

#[test]
fn test_seed_253_removes_the_only_decorator_of_a_single_definition() {
    let (_, render) = applied_render("@wrap\ndef handler():\n    return 1\n", "seed-253");
    assert_eq!(render, "def handler():\n    return 1");
}

#[test]
fn test_seed_253_leaves_an_undecorated_definition_standing() {
    let (planted, render) = applied_render("def handler():\n    return 1\n", "seed-253");
    assert!(!planted, "an undecorated definition does not plant");
    assert_eq!(render, "def handler():\n    return 1");
}

#[test]
fn test_seed_253_verdict_is_caught() {
    let target = target_with(TWO_DECORATED_MODULE, LAST_DECORATOR_GATE, "caught253");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-253"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-254, dropped first exception handler.

const TWO_HANDLER_MODULE: &str =
    "try:\n    work()\nexcept ValueError:\n    pass\nexcept KeyError:\n    pass\n";
const FIRST_HANDLER_GATE: &str = "#!/bin/sh\ngrep -q 'ValueError' mod.py\n";

#[test]
fn test_seed_254_plants_on_a_text_carrying_an_exception_handler() {
    let (planted, _) = applied_render(TWO_HANDLER_MODULE, "seed-254");
    assert!(planted, "a text carrying an exception handler plants");
}

#[test]
fn test_seed_254_removes_the_first_exception_handler() {
    let (_, render) = applied_render(TWO_HANDLER_MODULE, "seed-254");
    assert_eq!(render, "try:\n    work()\nexcept KeyError:\n    pass");
}

#[test]
fn test_seed_254_skips_a_try_it_would_leave_bare() {
    let source = "try:\n    a()\nexcept ValueError:\n    pass\ntry:\n    b()\nexcept KeyError:\n    pass\nexcept TypeError:\n    pass\n";
    let (planted, render) = applied_render(source, "seed-254");
    assert!(planted, "the second try stands in the seat's conditions");
    assert_eq!(
        render,
        "try:\n    a()\nexcept ValueError:\n    pass\ntry:\n    b()\nexcept TypeError:\n    pass"
    );
}

#[test]
fn test_seed_254_leaves_a_text_carrying_no_handler_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-254");
    assert!(
        !planted,
        "a text carrying no exception handler does not plant"
    );
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_254_verdict_is_caught() {
    let target = target_with(TWO_HANDLER_MODULE, FIRST_HANDLER_GATE, "caught254");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-254"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-255, dropped last exception handler of a text.

const LAST_HANDLER_GATE: &str = "#!/bin/sh\ngrep -q 'KeyError' mod.py\n";

#[test]
fn test_seed_255_plants_on_a_text_carrying_an_exception_handler() {
    let (planted, _) = applied_render(TWO_HANDLER_MODULE, "seed-255");
    assert!(planted, "a text carrying an exception handler plants");
}

#[test]
fn test_seed_255_removes_the_last_exception_handler_of_the_text() {
    let (_, render) = applied_render(TWO_HANDLER_MODULE, "seed-255");
    assert_eq!(render, "try:\n    work()\nexcept ValueError:\n    pass");
}

#[test]
fn test_seed_255_removes_the_last_handler_of_the_last_try() {
    let source = "try:\n    a()\nexcept ValueError:\n    pass\ntry:\n    b()\nexcept KeyError:\n    pass\nexcept TypeError:\n    pass\n";
    let (_, render) = applied_render(source, "seed-255");
    assert_eq!(
        render,
        "try:\n    a()\nexcept ValueError:\n    pass\ntry:\n    b()\nexcept KeyError:\n    pass"
    );
}

#[test]
fn test_seed_255_skips_a_try_it_would_leave_bare() {
    let source = "try:\n    a()\nexcept KeyError:\n    pass\nexcept TypeError:\n    pass\ntry:\n    b()\nexcept ValueError:\n    pass\n";
    let (planted, render) = applied_render(source, "seed-255");
    assert!(planted, "the first try stands in the seat's conditions");
    assert_eq!(
        render,
        "try:\n    a()\nexcept KeyError:\n    pass\ntry:\n    b()\nexcept ValueError:\n    pass"
    );
}

#[test]
fn test_seed_255_leaves_a_text_carrying_no_handler_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-255");
    assert!(
        !planted,
        "a text carrying no exception handler does not plant"
    );
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_255_verdict_is_caught() {
    let target = target_with(TWO_HANDLER_MODULE, LAST_HANDLER_GATE, "caught255");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-255"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the sixty second format.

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
fn test_version_sixty_one_pack_still_loads_the_two_hundred_and_fifty_two() {
    let dir = fresh_dir("pack61");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(252).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/61", entries));
    let loaded = load_seed_pack(&path).expect("the version sixty one pack loads");
    assert_eq!(loaded.len(), 252);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_two_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[255].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-256".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[255] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/62", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version sixty two pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_one_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(251).collect();
    entries.push(standing_entries()[252].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/61", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version sixty one pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_sixty_two_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(252).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/62", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and fifty two entries under the version sixty second format are refused"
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
        "the written pack carries the sixty second format"
    );
    let _ = fs::remove_dir_all(&dir);
}
