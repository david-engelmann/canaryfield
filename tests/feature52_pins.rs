//! Feature slice 52 pins, the registry grown a sixtieth time.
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
        "canaryfield-feature52-{}-{tag}",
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
    assert_eq!(SEEDS.len(), 268, "the registry stands at 252 seeds");
    let mut ids: Vec<&str> = SEEDS.iter().map(|seed| seed.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 268, "every seed id stands unique");
    assert_eq!(SEEDS[267].id, "seed-267", "the last seed stands at 251");
}

// Seed-248, dropped last negation.

const TWO_NEGATION_MODULE: &str = "a = -x\nb = -y\n";
const LAST_NEGATION_GATE: &str = "#!/bin/sh\ngrep -q -- '-y' mod.py\n";

#[test]
fn test_seed_248_plants_on_a_text_carrying_a_negation() {
    let (planted, _) = applied_render(TWO_NEGATION_MODULE, "seed-248");
    assert!(planted, "a text carrying a negation plants");
}

#[test]
fn test_seed_248_replaces_only_the_last_negation() {
    let (_, render) = applied_render(TWO_NEGATION_MODULE, "seed-248");
    assert_eq!(render, "a = -x\nb = y");
}

#[test]
fn test_seed_248_keeps_the_earlier_negations_standing() {
    let (_, render) = applied_render("a = -x\nb = -y\nc = -z\n", "seed-248");
    assert_eq!(render, "a = -x\nb = -y\nc = z");
}

#[test]
fn test_seed_248_leaves_a_text_carrying_no_negation_standing() {
    let (planted, render) = applied_render("value = alpha\n", "seed-248");
    assert!(!planted, "a text carrying no negation does not plant");
    assert_eq!(render, "value = alpha");
}

#[test]
fn test_seed_248_verdict_is_caught() {
    let target = target_with(TWO_NEGATION_MODULE, LAST_NEGATION_GATE, "caught248");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-248"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-249, dropped first logical not.

const TWO_NOT_MODULE: &str = "ok = not alpha\nfine = not beta\n";
const FIRST_NOT_GATE: &str = "#!/bin/sh\ngrep -q 'not alpha' mod.py\n";

#[test]
fn test_seed_249_plants_on_a_text_carrying_a_logical_not() {
    let (planted, _) = applied_render(TWO_NOT_MODULE, "seed-249");
    assert!(planted, "a text carrying a logical not plants");
}

#[test]
fn test_seed_249_replaces_only_the_first_logical_not() {
    let (_, render) = applied_render(TWO_NOT_MODULE, "seed-249");
    assert_eq!(render, "ok = alpha\nfine = not beta");
}

#[test]
fn test_seed_249_keeps_the_later_logical_nots_standing() {
    let (_, render) = applied_render("a = not x\nb = not y\nc = not z\n", "seed-249");
    assert_eq!(render, "a = x\nb = not y\nc = not z");
}

#[test]
fn test_seed_249_leaves_a_text_carrying_no_logical_not_standing() {
    let (planted, render) = applied_render("value = -alpha\n", "seed-249");
    assert!(!planted, "a text carrying no logical not does not plant");
    assert_eq!(render, "value = -alpha");
}

#[test]
fn test_seed_249_verdict_is_caught() {
    let target = target_with(TWO_NOT_MODULE, FIRST_NOT_GATE, "caught249");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-249"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-250, dropped first keyword argument.

const KEYWORD_MODULE: &str = "run(alpha, mode='fast', level=2)\n";
const FIRST_KEYWORD_GATE: &str = "#!/bin/sh\ngrep -q \"mode='fast'\" mod.py\n";

#[test]
fn test_seed_250_plants_on_a_text_carrying_a_keyword_argument() {
    let (planted, _) = applied_render(KEYWORD_MODULE, "seed-250");
    assert!(planted, "a text carrying a keyword argument plants");
}

#[test]
fn test_seed_250_removes_the_first_keyword_argument() {
    let (_, render) = applied_render(KEYWORD_MODULE, "seed-250");
    assert_eq!(render, "run(alpha, level=2)");
}

#[test]
fn test_seed_250_removes_no_other_calls_keyword_argument() {
    let (_, render) = applied_render("first(mode='a')\nsecond(mode='b')\n", "seed-250");
    assert_eq!(render, "first()\nsecond(mode='b')");
}

#[test]
fn test_seed_250_leaves_an_unpacking_only_call_standing() {
    let (planted, render) = applied_render("run(**opts)\n", "seed-250");
    assert!(
        !planted,
        "a call carrying only an unpacking keyword does not plant"
    );
    assert_eq!(render, "run(**opts)");
}

#[test]
fn test_seed_250_verdict_is_caught() {
    let target = target_with(KEYWORD_MODULE, FIRST_KEYWORD_GATE, "caught250");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-250"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// Seed-251, dropped first decorator.

const DECORATED_MODULE: &str = "@wrap\ndef handler():\n    return 1\n";
const FIRST_DECORATOR_GATE: &str = "#!/bin/sh\ngrep -q '@wrap' mod.py\n";

#[test]
fn test_seed_251_plants_on_a_text_carrying_a_decorator() {
    let (planted, _) = applied_render(DECORATED_MODULE, "seed-251");
    assert!(planted, "a text carrying a decorator plants");
}

#[test]
fn test_seed_251_removes_the_first_decorator() {
    let (_, render) = applied_render(DECORATED_MODULE, "seed-251");
    assert_eq!(render, "def handler():\n    return 1");
}

#[test]
fn test_seed_251_removes_only_the_first_of_two_decorators() {
    let (_, render) = applied_render("@one\n@two\ndef handler():\n    return 1\n", "seed-251");
    assert_eq!(render, "@two\ndef handler():\n    return 1");
}

#[test]
fn test_seed_251_leaves_an_undecorated_definition_standing() {
    let (planted, render) = applied_render("def handler():\n    return 1\n", "seed-251");
    assert!(!planted, "an undecorated definition does not plant");
    assert_eq!(render, "def handler():\n    return 1");
}

#[test]
fn test_seed_251_verdict_is_caught() {
    let target = target_with(DECORATED_MODULE, FIRST_DECORATOR_GATE, "caught251");
    let result = run_target(&target);
    assert_eq!(cell_of(&result, "seed-251"), "caught");
    let _ = fs::remove_dir_all(&target);
}

// The pack at the sixty first format.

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
fn test_version_sixty_pack_still_loads_the_two_hundred_and_forty_eight() {
    let dir = fresh_dir("pack60");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(248).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/60", entries));
    let loaded = load_seed_pack(&path).expect("the version sixty pack loads");
    assert_eq!(loaded.len(), 248);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_one_pack_with_an_invented_id_is_refused() {
    let dir = fresh_dir("packinvented");
    let mut entries = standing_entries();
    let last = entries[251].clone();
    let invented = match last {
        JsonValue::Object(pairs) => JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    if key == "id" {
                        (key, JsonValue::Str("seed-252".to_string()))
                    } else {
                        (key, value)
                    }
                })
                .collect(),
        ),
        other => panic!("the entry stands as an object: {other:?}"),
    };
    entries[251] = invented;
    let path = write_document(&dir, &pack_document("canaryfield-seeds/61", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "an invented id in a version sixty one pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_version_sixty_pack_carrying_a_grown_registry_id_is_refused() {
    let dir = fresh_dir("packgrown");
    let mut entries: Vec<JsonValue> = standing_entries().into_iter().take(247).collect();
    entries.push(standing_entries()[248].clone());
    let path = write_document(&dir, &pack_document("canaryfield-seeds/60", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "a grown registry id standing in a version sixty pack is refused"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_a_pack_whose_count_disagrees_with_version_sixty_one_is_refused() {
    let dir = fresh_dir("packcount");
    let entries: Vec<JsonValue> = standing_entries().into_iter().take(248).collect();
    let path = write_document(&dir, &pack_document("canaryfield-seeds/61", entries));
    assert!(
        load_seed_pack(&path).is_err(),
        "two hundred and forty eight entries under the version sixty first format are refused"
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
        "the written pack carries the sixty first format"
    );
    let _ = fs::remove_dir_all(&dir);
}
