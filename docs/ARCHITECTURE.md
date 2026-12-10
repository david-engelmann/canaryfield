# Canaryfield Architecture

Canaryfield asks whether an engineering harness catches real defect classes end-to-end. Implemented as a zero-dependency pure-Rust crate (`src/`), Canaryfield maintains a prefix-pinned registry of 264 Python AST defect classes, plants every matching site into scratch copies or throwaway git branches without touching the live repository, and scores arbitrary CI gates.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/how-it-works-light.svg" alt="How canaryfield plants defects and scores gates" width="900">
  </picture>
</p>

## Pipeline Stages

### 1. Prefix-Pinned Seed Registry and Pack Loader (`src/registry.rs`, `src/seedpack.rs`)

Every slice growing the registry appends four new Python defect classes while keeping all earlier seed identifiers, names, and defect classes immutable. At `v0.62.0`, the registry holds `264` seeds (`seed-00` through `seed-263`) under format `"canaryfield-seeds/64"`, and `load_seed_pack` validates `canaryfield-seeds/1` (`12` seeds) through `canaryfield-seeds/64` (`264` seeds) against their exact prefix slice, refusing any count, ID, name, or `defect_class` drift while leaving `description` as human prose.

### 2. Pure-Rust Python AST Planter (`src/pyparse.rs`, `src/pyapply.rs`)

Canaryfield parses target `.py` files with its own pure-Rust Python 3.12 parser (automatically skipping `.git`, `__pycache__`, `.pytest_cache`, `.venv`, `venv`, `env`, `.tox`, `.nox`, `.mypy_cache`, `.ruff_cache`, `node_modules`, `build`, `dist`, `site-packages`, and `.eggs`) and plants each seed across **every matching AST shape inside every applicable file**. Unparseable files in the target tree are recorded cleanly in `unparseable_files` rather than aborting the sweep. Pure-memory helpers (`plant_source_str` and `scan_source_str`) execute the same AST pipeline without filesystem or OS thread dependencies, enabling `wasm32-unknown-unknown` browser execution in the WASM Defect Lab.

### 3. Scratch-Copy and Throwaway-Branch Engine (`src/engine.rs`)

- **`--plant copy` (default)** Creates an isolated temporary copy for baseline verification and for each selected seed (parallelizable across `--jobs N` workers with immediate per-seed scratch cleanup unless `--keep-scratch` is set), preserving symlinks and executable permissions while snapshotting target bytes before and after the run to verify `"target_unchanged": true`.
- **`--plant git-branches`** Clones the target into a scratch git repository and plants each selected seed onto its own throwaway branch (`canaryfield/seed-XX`) so branch-aware gates (such as `git diff origin/main` linters and review bots) face realistic commits.

### 4. Multi-Gate Catch Matrix (`src/report.rs`)

Before scoring plantings, Canaryfield runs each `--gate NAME=COMMAND` (`sh -c` on Unix in its own `process_group(0)` with null standard input and `SIGKILL` process-group teardown on timeout, `cmd /D /S /C` with `raw_arg` quoting on Windows) once on an unplanted copy to record `clean_exits[gate]`, capturing up to 4096 bytes of baseline stderr so broken baseline warnings include the underlying command diagnostic. When `clean_exits[gate]` is non-zero (including `-1` when killed at `--timeout`), its cell across applicable seeds short-circuits to `"gate-broken"` without re-running the broken gate. When `clean_exits[gate]` is `0`, a planted run killed at `--timeout` scores `"timed-out"` with `planted_exits[gate]` set to `-1` rather than fabricating a catch, any other non-zero exit scores `"caught"`, and exit `0` scores `"waved-through"`.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth suite boundary" width="900">
  </picture>
</p>
