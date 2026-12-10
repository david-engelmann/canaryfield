# Canaryfield Operator Guide

Canaryfield asks whether the harness catches planted defects. Given a target codebase and one or more named gate commands (unit tests, linters, typecheckers, custom policy scripts), Canaryfield plants defects from its versioned Python defect registry (`264` seeds under `canaryfield-seeds/64`) into isolated scratch copies or throwaway git branches, runs every gate against every planting, and emits a deterministic catch matrix naming which defects were caught and which were waved through.

## Installation

### Prebuilt Release Archive

On Linux (`x86_64`, `aarch64`) and macOS (`aarch64`, `x86_64`), install a prebuilt binary with the checksum-verifying installer script.

```sh
curl -fsSL https://raw.githubusercontent.com/david-engelmann/canaryfield/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
```

Pin a specific release tag by setting `CANARYFIELD_VERSION` (for example `CANARYFIELD_VERSION=v0.62.0`). Because `install.sh` does not edit shell profile files, ensure `$HOME/.local/bin` (or `$CANARYFIELD_INSTALL_DIR`) stands on `PATH`. On Windows (`x86_64-pc-windows-msvc`), run `install.ps1` to verify the `.zip` checksum and install `canaryfield.exe`, or use Homebrew (`brew install --formula packaging/homebrew/canaryfield.rb`) on macOS and Linux.

### Building from Source or `cargo-binstall`

With a Rust 1.80 or newer toolchain installed, install directly from source or via `cargo-binstall`.

```sh
cargo install --git https://github.com/david-engelmann/canaryfield --locked
cargo binstall --git https://github.com/david-engelmann/canaryfield canaryfield
```

## Command Line Interface

```
canaryfield [-h | --help] [-V | --version] [--target TARGET] [--gate NAME=COMMAND]
            [--plant {copy,git-branches}] [--write-seed-pack PATH] [--out OUT]
            [--json] [--check] [--timeout TIMEOUT] [--work-root WORK_ROOT]
            [--keep-scratch] [--seed ID] [--defect-class CLASS] [--jobs N]
            [--list-seeds] [--list-classes] [--completions {bash,zsh,fish,powershell}]
```

Options

- `-h`, `--help` Print the help summary to standard output and exit `0`.
- `-V`, `--version` Print `canaryfield <version>` to standard output and exit `0`.
- `--target TARGET` Path to the Python repository or directory to copy and plant defects into. Never modified in place (`target_unchanged` is verified on every run). Tree hashing, scratch copying, and AST discovery automatically skip `.git`, `__pycache__`, `.pytest_cache`, `.venv`, `venv`, `env`, `.tox`, `.nox`, `.mypy_cache`, `.ruff_cache`, `node_modules`, `build`, `dist`, `site-packages`, and `.eggs`.
- `--gate NAME=COMMAND` Repeatable named gate command executed inside each planted scratch copy (`sh -c COMMAND` on Unix inside its own process group with null standard input, `cmd /D /S /C` on Windows). First runs against the unplanted copy to record the gate's clean baseline exit code and prints a warning with a concise stderr excerpt when a baseline gate exits non-zero.
- `--plant {copy,git-branches}` Planting strategy, defaulting to `copy` (fresh scratch directories) or `git-branches` (one throwaway git branch per applicable seed inside a local scratch clone).
- `--write-seed-pack PATH` Write the current `canaryfield-seeds/64` registry pack JSON to `PATH` and exit `0`.
- `--out OUT` Directory into which `catch-table.txt` and `catch-table.json` are written.
- `--json` Print the sorted-key JSON catch report to standard output instead of the text table.
- `--check` Exit `1` after rendering the report when any gate fails its clean baseline (`clean_exits` non-zero) or any evaluated cell is `waved-through`, `gate-broken`, or `timed-out`.
- `--timeout TIMEOUT` Integer per-gate-invocation timeout in seconds, defaulting to `120` (non-positive integers clamp the deadline to `0` seconds).
- `--work-root WORK_ROOT` Custom empty parent directory for scratch copies (defaults to a fresh `0700` OS temporary directory).
- `--keep-scratch` Retain planted scratch copies or scratch git branches after the run so engineers can inspect surviving defect diffs directly. Without `--keep-scratch`, copy mode removes each seed's scratch directory as soon as its gates finish.
- `--seed ID` Repeatable seed identifier filter (such as `--seed seed-00 --seed seed-28`). Unknown seed identifiers exit `2`.
- `--defect-class CLASS` Repeatable defect taxonomy filter (such as `--defect-class "hidden failure"`). When combined with `--seed`, evaluates the intersection in canonical registry order. Unknown defect classes exit `2`.
- `--jobs N` Parallel worker count for `--plant copy` (positive integer, defaulting to `1`). Results reassemble in canonical `SEEDS` order so text and JSON outputs stay byte-identical to `--jobs 1`.
- `--list-seeds` Print all 264 registered seeds (`id`, `defect_class`, `name`, or sorted-key JSON with `--json`) and exit `0`.
- `--list-classes` Print sorted unique defect classes with exact seed counts (`text` or `--json`) and exit `0`.
- `--completions SHELL` Print a shell completion script for `bash`, `zsh`, `fish`, or `powershell` and exit `0`. Cannot be combined with run, discovery, or pack options.

Exit codes

- `0` Scoring completed with `target_unchanged` verified `true` (and zero blind spots or broken baselines when `--check` is set), or `--write-seed-pack`, `--completions`, `--version`, or `--help` succeeded.
- `1` `--check` detected a non-zero baseline gate or a `waved-through`, `gate-broken`, or `timed-out` cell, or standard output failed while writing.
- `2` Usage refusal, missing `--target` or `--gate`, unknown `--seed` or `--defect-class`, non-positive `--jobs`, non-integer `--timeout`, invalid seed pack, or unreadable target directory.
- `3` Target tree invariance violation when `target_unchanged` evaluates to `false`.

## Quickstart Multi-Gate Comparison

Clone the repository and score two gates side-by-side (`tests` vs `compile`) over the synthetic `examples/demo-project` target.

```sh
git clone https://github.com/david-engelmann/canaryfield.git
cd canaryfield
canaryfield \
  --target examples/demo-project \
  --gate "tests=python3 -m pytest -q" \
  --gate "compile=python3 -m py_compile sample.py" \
  --jobs 4 \
  --timeout 10
```

The demo suite is written for pytest, for example from `python3 -m pip install pytest`. On the `264`-seed `canaryfield-seeds/64` registry, `40` seeds plant into `examples/demo-project/sample.py`. The `tests` gate catches `28` and waves through `12` (`dropped call argument`, `removed collection element`, `widened exception handler`, `swapped sequence literal elements`, `dropped parameter default`, `dropped raised error message`, `dropped exception type`, `dropped last list element`, `dropped last call argument`, `dropped last return value list element`, `dropped first return value list element`, `dropped last return value`), while `compile` catches `0` and waves through all `40`.

## Scheduled GitHub Actions Harness Audit

```yaml
name: canaryfield-harness-audit

on:
  schedule:
    - cron: "0 6 * * 1"
  workflow_dispatch:

permissions:
  contents: read

jobs:
  score-gates:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: "3.12"
      - name: Install project test and lint dependencies
        run: python -m pip install pytest ruff
      - name: Install canaryfield
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        run: |
          curl -fsSL https://raw.githubusercontent.com/david-engelmann/canaryfield/main/install.sh | sh
          echo "$HOME/.local/bin" >> "$GITHUB_PATH"
      - name: Score pytest and ruff gates against planted defects
        run: |
          canaryfield \
            --target . \
            --gate "pytest=python -m pytest -q" \
            --gate "ruff=ruff check ." \
            --jobs 4 \
            --timeout 30 \
            --out /tmp/canaryfield-out
          cat /tmp/canaryfield-out/catch-table.txt
      - uses: actions/upload-artifact@v4
        with:
          name: canaryfield-catch-table
          path: /tmp/canaryfield-out/*
```
