# Changelog

All notable changes to canaryfield are recorded in this file.

## 0.61.0 on 2026-12-03

- Build `PORT7` launch slice across the 264-seed `canaryfield-seeds/64` registry, adding `-V` / `--version`, `--check` CI enforcement, baseline failure warnings on standard error, repeatable `--seed ID` and `--defect-class CLASS` filters, `--jobs N` parallel copy-mode worker pool with immediate per-seed scratch cleanup, live terminal progress reporting, Windows `cmd /C` gate execution, `--completions` for `bash`, `zsh`, `fish`, and `powershell`, and automatic exclusion of `.venv`, `venv`, `env`, `.tox`, `.nox`, `.mypy_cache`, `.ruff_cache`, `node_modules`, `build`, `dist`, `site-packages`, and `.eggs` trees.
- Clear all 16 library clippy lints in `src/pyapply.rs`, `src/pyarena.rs`, and `src/pydump.rs`, preserve source-compatible `RunRequest` alongside `RunOptions` and `run_with_options`, harden `install.sh` token scoping and deterministic release archive reproducibility, and add macOS, Windows, and `cargo-deny` CI jobs.

## 0.60.0 on 2026-12-02

- Complete feature slices 45 through 55, growing the prefix-pinned Python defect registry to 264 seeds under `canaryfield-seeds/64` while preserving backward-compatible loading across all 64 pack formats.

## 0.50.0 on 2026-11-28

- Complete feature slice 44 across 63 closed verification rounds, growing the prefix-pinned Python defect registry to 220 seeds under `canaryfield-seeds/53` and publishing multi-platform release archives, `install.sh`, and documentation handbook.
