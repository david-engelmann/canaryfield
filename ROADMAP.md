# Canaryfield Roadmap

This roadmap tracks shipped milestones and planned launch follow-ups under the contract-first program in [CONTRACT.md](CONTRACT.md). Closed round records live in the program records repository.

## Shipped (`v0.44.0` through `v0.62.0`)

- **Core Python 3.12 parser and 264-seed registry (`v0.44.0` through `v0.60.0`, Slices 1 through 55)** Zero-dependency pure-Rust CPython 3.12 tokenizer, parser, arena lowering, unparser, and `canaryfield-seeds/1` through `canaryfield-seeds/64` registry across 264 prefix-pinned Python defect seeds with `copy` and `git-branches` planting.
- **Launch CLI surface and parallel copy workers (`v0.61.0`, PORT7)** Exclusions for `.venv`, `venv`, `node_modules`, and cache trees, `-V` / `--version`, `--check` CI enforcement exit code, broken-baseline stderr warning, repeatable `--seed` and `--defect-class` filters, `--jobs` parallel worker pool, Windows `cmd /D /S /C` gate execution, and `--completions` for `bash`, `zsh`, `fish`, and `powershell`.
- **Pure-memory WASM playground and launch surfaces (`v0.62.0`, PORT8)** `plant_source_str` and `scan_source_str` in-memory planting (`wasm32-unknown-unknown` compatible), zero-server browser Python Defect Lab, Unix process-group timeout teardown, bounded baseline stderr diagnostics, `--list-seeds` and `--list-classes`, reusable `action.yml`, `install.ps1`, Homebrew formula, `examples/bench.rs`, agent skill and plugin manifests, deterministic media assets, and 12-chapter handbook.

## Planned Beyond `v0.62.0`

- **Registry distribution** Maintain live `crates.io` releases via OIDC Trusted Publishing and automated Homebrew formula SHA-256 updates on release tags.
- **Cross-language seed packs** Evaluate adding typed language adapters (TypeScript or Rust) behind separate versioned pack formats without altering `canaryfield-seeds/1` through `canaryfield-seeds/64`.
- **Gate Truth fleet integration** Deepen downstream examples pairing `stillgate`, `finaltree`, `blindgate`, `ostensible`, `canaryfield`, and `greenharvest`.
