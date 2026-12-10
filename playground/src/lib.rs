use std::collections::BTreeMap;

use canaryfield::json::{dumps_indent2, JsonValue};
use canaryfield::{plant_source_str, scan_source_str, PlantError, SEED_PACK_FORMAT, SEEDS};
use wasm_bindgen::prelude::*;

fn plant_error_text(err: PlantError) -> String {
    match err {
        PlantError::Refusal(r) => r.message,
        PlantError::Io(e) => e.to_string(),
    }
}

fn error_json(message: &str) -> String {
    dumps_indent2(&JsonValue::Object(vec![
        ("error".to_string(), JsonValue::Str(message.to_string())),
        ("ok".to_string(), JsonValue::Bool(false)),
    ]))
}

#[wasm_bindgen]
pub fn registry_info_json() -> String {
    let mut class_counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut seeds = Vec::with_capacity(SEEDS.len());
    for seed in SEEDS {
        *class_counts.entry(seed.defect_class).or_insert(0) += 1;
        seeds.push(JsonValue::Object(vec![
            (
                "defect_class".to_string(),
                JsonValue::Str(seed.defect_class.to_string()),
            ),
            (
                "description".to_string(),
                JsonValue::Str(seed.description.to_string()),
            ),
            ("id".to_string(), JsonValue::Str(seed.id.to_string())),
            ("name".to_string(), JsonValue::Str(seed.name.to_string())),
        ]));
    }
    let classes = class_counts
        .into_iter()
        .map(|(cls, count)| {
            JsonValue::Object(vec![
                ("count".to_string(), JsonValue::Int(count.to_string())),
                ("defect_class".to_string(), JsonValue::Str(cls.to_string())),
            ])
        })
        .collect();
    dumps_indent2(&JsonValue::Object(vec![
        ("classes".to_string(), JsonValue::Array(classes)),
        ("ok".to_string(), JsonValue::Bool(true)),
        (
            "pack_format".to_string(),
            JsonValue::Str(SEED_PACK_FORMAT.to_string()),
        ),
        ("seeds".to_string(), JsonValue::Array(seeds)),
        (
            "total_seeds".to_string(),
            JsonValue::Int(SEEDS.len().to_string()),
        ),
    ]))
}

#[wasm_bindgen]
pub fn scan_python_json(source: &str) -> String {
    let previews = match scan_source_str(source) {
        Ok(items) => items,
        Err(err) => return error_json(&plant_error_text(err)),
    };
    let mut class_counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut results = Vec::with_capacity(previews.len());
    for item in previews {
        *class_counts.entry(item.defect_class).or_insert(0) += 1;
        results.push(JsonValue::Object(vec![
            (
                "defect_class".to_string(),
                JsonValue::Str(item.defect_class.to_string()),
            ),
            (
                "description".to_string(),
                JsonValue::Str(item.description.to_string()),
            ),
            ("id".to_string(), JsonValue::Str(item.id.to_string())),
            ("name".to_string(), JsonValue::Str(item.name.to_string())),
            (
                "planted_source".to_string(),
                JsonValue::Str(item.planted_source),
            ),
        ]));
    }
    let classes = class_counts
        .into_iter()
        .map(|(cls, count)| {
            JsonValue::Object(vec![
                ("count".to_string(), JsonValue::Int(count.to_string())),
                ("defect_class".to_string(), JsonValue::Str(cls.to_string())),
            ])
        })
        .collect();
    dumps_indent2(&JsonValue::Object(vec![
        (
            "applicable_count".to_string(),
            JsonValue::Int(results.len().to_string()),
        ),
        ("classes".to_string(), JsonValue::Array(classes)),
        ("ok".to_string(), JsonValue::Bool(true)),
        (
            "pack_format".to_string(),
            JsonValue::Str(SEED_PACK_FORMAT.to_string()),
        ),
        ("results".to_string(), JsonValue::Array(results)),
        (
            "total_seeds".to_string(),
            JsonValue::Int(SEEDS.len().to_string()),
        ),
    ]))
}

#[wasm_bindgen]
pub fn plant_seed_json(source: &str, seed_id: &str) -> String {
    match plant_source_str(source, seed_id) {
        Ok(Some(planted)) => dumps_indent2(&JsonValue::Object(vec![
            ("changed".to_string(), JsonValue::Bool(true)),
            ("ok".to_string(), JsonValue::Bool(true)),
            ("planted_source".to_string(), JsonValue::Str(planted)),
            ("seed_id".to_string(), JsonValue::Str(seed_id.to_string())),
        ])),
        Ok(None) => dumps_indent2(&JsonValue::Object(vec![
            ("changed".to_string(), JsonValue::Bool(false)),
            ("ok".to_string(), JsonValue::Bool(true)),
            ("planted_source".to_string(), JsonValue::Null),
            ("seed_id".to_string(), JsonValue::Str(seed_id.to_string())),
        ])),
        Err(err) => error_json(&plant_error_text(err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use canaryfield::json::parse;

    #[test]
    fn registry_info_reports_264_seeds() {
        let doc = parse(&registry_info_json()).expect("valid json");
        assert_eq!(doc.get("ok"), Some(&JsonValue::Bool(true)));
        assert_eq!(doc.get("total_seeds"), Some(&JsonValue::Int("264".into())));
        assert_eq!(
            doc.get("pack_format"),
            Some(&JsonValue::Str("canaryfield-seeds/64".into()))
        );
    }

    #[test]
    fn scan_demo_sample_matches_40_applicable_seeds() {
        let sample = include_str!("../../examples/demo-project/sample.py");
        let doc = parse(&scan_python_json(sample)).expect("valid json");
        assert_eq!(doc.get("ok"), Some(&JsonValue::Bool(true)));
        assert_eq!(
            doc.get("applicable_count"),
            Some(&JsonValue::Int("40".into()))
        );
    }

    #[test]
    fn plant_seed_16_widens_exception_handler() {
        let src = "def safe_div(a, b):\n    try:\n        return a / b\n    except ZeroDivisionError:\n        raise ValueError('bad')\n";
        let doc = parse(&plant_seed_json(src, "seed-16")).expect("valid json");
        assert_eq!(doc.get("changed"), Some(&JsonValue::Bool(true)));
        let planted = doc
            .get("planted_source")
            .and_then(|v| v.as_str())
            .expect("planted source");
        assert!(planted.contains("except Exception:"));
    }

    #[test]
    fn unknown_seed_returns_structured_error() {
        let doc = parse(&plant_seed_json("x = 1\n", "seed-999")).expect("valid json");
        assert_eq!(doc.get("ok"), Some(&JsonValue::Bool(false)));
    }
}
