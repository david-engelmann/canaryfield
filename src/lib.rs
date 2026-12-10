//! canaryfield asks whether the harness catches planted defects.
//!
//! The crate and its binary plant each applicable seed from a
//! versioned Python defect registry into a scratch copy of a
//! target tree, or into a throwaway branch of a local scratch
//! clone, then run every named gate command and score the seed
//! as caught, waved-through, timed-out, not-applicable, or
//! gate-broken. The current registry on main holds 264 seeds
//! under pack format `canaryfield-seeds/64`. The command line
//! writes the catch table as text or JSON, and `--write-seed-pack`
//! exports the versioned pack. The target tree is not modified
//! in place.
//!
//! The library was ported slice by slice from a Python package
//! that stood as the behavioral spec during the port. The
//! command line now performs that work in process. The
//! `registry` and `seedpack` modules carry the versioned pack,
//! the `py*` modules carry the tree and the seed applies, and
//! `engine` and `report` run the field and render the table.
//!
//! Port history, kept as a record of the slices. Port slice 1
//! landed the seed registry as data and the versioned seed pack
//! file. Port slice 2 added the CPython 3.12 tree layer and the
//! seed applies. Port slice 4 added the report renderings.
//! Port slice 5 added the field engine. Port slice 6 moved the
//! public command line into the binary.

pub mod cli;
pub mod completions;
pub mod engine;
pub mod errors;
pub mod json;
pub mod pyapply;
pub mod pyarena;
pub mod pyast;
pub mod pydata;
pub mod pydump;
pub mod pyparse;
pub mod pyplant;
pub mod pytoken;
pub mod pyunparse;
pub mod pywalk;
pub mod registry;
pub mod report;
pub mod seedpack;
pub mod sha256;
pub mod xid_tables;

pub use crate::engine::{
    options_from, request_from, run, run_with_diagnostics, run_with_options, RunDiagnostics,
    RunOptions, RunRequest,
};
pub use crate::errors::CanaryfieldError;
pub use crate::json::JsonValue;
pub use crate::pyplant::{
    plant_seed, plant_source_str, scan_source_str, PlantError, SeedPlantPreview, IGNORED_PARTS,
};
pub use crate::registry::{SeedMeta, SEEDS};
pub use crate::report::{render_json, render_report, render_text};
pub use crate::seedpack::{
    load_seed_pack, pack_entry_count, registry_for_format, seed_pack_data, seed_pack_text,
    write_seed_pack, SeedEntry, PACK_ENTRY_COUNTS, SEED_PACK_FORMAT,
};
