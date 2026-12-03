//! The canaryfield binary is a thin shell over the crate.
//!
//! The usual invocation is the public command line in `cli`,
//! which plants the registry into scratch copies of `--target`
//! and scores each `--gate`. The earlier slice doors still
//! stand for the port recordings. Handed `--write-seed-pack`
//! and a path only, it writes the current seed pack and prints
//! the pack format and path. Handed `--plant-seed`, a root,
//! and a seed id, it plants that seed over the root and prints
//! the planted and skipped names as one JSON document. Handed
//! `--render-report`, a result document, and the word text or
//! the word json, it prints that rendering. Handed `--run-field`
//! and a request document, it performs the field run and prints
//! the result document. Any other argument shape is handed to
//! `cli`. A refusal prints its words on the error stream and
//! exits 2.

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use canaryfield::json::{dumps_indent2, JsonValue};
use canaryfield::pyplant::{plant_seed, PlantError};
use canaryfield::report::render_report;

fn names(items: &[String]) -> JsonValue {
    JsonValue::Array(
        items
            .iter()
            .map(|item| JsonValue::Str(item.clone()))
            .collect(),
    )
}

fn main() -> ExitCode {
    let raw: Vec<std::ffi::OsString> = std::env::args_os().collect();
    let args: Vec<String> = raw
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    if args.len() == 3 && args[1] == "--write-seed-pack" {
        match canaryfield::write_seed_pack(Path::new(&raw[2])) {
            Ok(_) => {
                println!(
                    "wrote {} seed pack to {}",
                    canaryfield::SEED_PACK_FORMAT,
                    args[2]
                );
                ExitCode::SUCCESS
            }
            Err(exc) => {
                eprintln!("{exc}");
                ExitCode::from(2)
            }
        }
    } else if args.len() == 4 && args[1] == "--plant-seed" {
        let mut skipped: Vec<String> = Vec::new();
        match plant_seed(Path::new(&raw[2]), &args[3], Some(&mut skipped)) {
            Ok(planted) => {
                let answer = JsonValue::Object(vec![
                    ("planted".to_string(), names(&planted)),
                    ("skipped".to_string(), names(&skipped)),
                ]);
                println!("{}", dumps_indent2(&answer));
                ExitCode::SUCCESS
            }
            Err(PlantError::Refusal(refusal)) => {
                eprintln!("{}", refusal.message);
                ExitCode::from(2)
            }
            Err(PlantError::Io(error)) => {
                eprintln!("{error}");
                ExitCode::from(2)
            }
        }
    } else if args.len() == 4 && args[1] == "--render-report" {
        let staged = std::fs::read_to_string(&raw[2])
            .map_err(|error| canaryfield::CanaryfieldError::new(error.to_string()))
            .and_then(|text| canaryfield::json::parse(&text))
            .and_then(|document| render_report(&document, &args[3]));
        match staged {
            Ok(rendering) => {
                let mut out = std::io::stdout().lock();
                match out.write_all(rendering.as_bytes()) {
                    Ok(_) => ExitCode::SUCCESS,
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::from(2)
                    }
                }
            }
            Err(exc) => {
                eprintln!("{exc}");
                ExitCode::from(2)
            }
        }
    } else if args.len() == 3 && args[1] == "--run-field" {
        let staged = std::fs::read_to_string(&raw[2])
            .map_err(|error| error.to_string())
            .and_then(|text| canaryfield::json::parse(&text).map_err(|error| error.to_string()))
            .and_then(|document| {
                let request = canaryfield::engine::request_from(&document)?;
                let options = canaryfield::engine::options_from(&document)?;
                canaryfield::engine::run_with_options(&request, &options)
            });
        match staged {
            Ok(result) => {
                println!("{}", dumps_indent2(&result));
                ExitCode::SUCCESS
            }
            Err(wording) => {
                eprintln!("{wording}");
                ExitCode::from(2)
            }
        }
    } else {
        ExitCode::from(canaryfield::cli::shell(&raw[1..]) as u8)
    }
}
