<p align="center">
  <a href="https://github.com/david-engelmann/canaryfield">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/canaryfield-lockup-dark.svg">
      <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/canaryfield-lockup-light.svg" alt="canaryfield" height="58">
    </picture>
  </a>
</p>

<h3 align="center">Plant 264 defect seeds into scratch copies and score which CI gates catch each one.</h3>

<p align="center">A gate's catch rate is usually an assumption because nothing continuously sends known bad changes through your pipeline to check whether CI refuses them. <code>canaryfield</code> plants structural Python defects from a 264-seed registry into isolated scratch copies or throwaway git branches, runs tests, linters, typecheckers, and review hooks side by side, and scores every gate catch and every blind spot.</p>

<p align="center">
  <a href="https://david-engelmann.github.io/canaryfield/playground/"><b>Live WASM Defect Lab</b></a> |
  <a href="https://github.com/david-engelmann/canaryfield/blob/main/docs/GUIDE.md">Operator Guide</a> |
  <a href="https://david-engelmann.github.io/canaryfield/">Published Handbook</a> |
  <a href="https://github.com/david-engelmann/canaryfield/blob/main/docs/CI.md">GitHub Action</a> |
  <a href="https://github.com/david-engelmann/canaryfield/blob/main/examples/README.md">Examples</a> |
  <a href="https://github.com/david-engelmann/canaryfield/blob/main/docs/ARCHITECTURE.md">Architecture</a> |
  <a href="https://github.com/david-engelmann/canaryfield/blob/main/docs/FORMATS.md">Wire Formats</a> |
  <a href="https://github.com/david-engelmann/canaryfield/releases/tag/v0.62.0">Releases</a>
</p>

<p align="center">
  <a href="https://github.com/david-engelmann/canaryfield/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/canaryfield/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://david-engelmann.github.io/canaryfield/"><img src="https://img.shields.io/badge/handbook-12%20chapters-d97706" alt="Published Handbook"></a>
  <a href="https://david-engelmann.github.io/canaryfield/playground/"><img src="https://img.shields.io/badge/playground-WASM-f59e0b" alt="WASM Playground"></a>
  <a href="https://crates.io/crates/canaryfield"><img src="https://img.shields.io/crates/v/canaryfield.svg" alt="crates.io"></a>
  <a href="https://docs.rs/canaryfield"><img src="https://docs.rs/canaryfield/badge.svg" alt="docs.rs"></a>
  <a href="https://github.com/david-engelmann/canaryfield/releases/tag/v0.62.0"><img src="https://img.shields.io/badge/release-v0.62.0-b45309" alt="Release v0.62.0"></a>
  <a href="https://github.com/david-engelmann/canaryfield/blob/main/Cargo.toml"><img src="https://img.shields.io/badge/MSRV-1.80-informational" alt="MSRV 1.80"></a>
  <a href="https://github.com/david-engelmann/canaryfield/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="MIT License"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/hero-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/hero-light.svg" alt="canaryfield AST defect planting to multi-gate catch matrix overview" width="900">
  </picture>
</p>

<p align="center">
  Try the compiled Rust Python 3.12 AST planter directly in browser memory with zero server calls on the <a href="https://david-engelmann.github.io/canaryfield/playground/"><b>Live WASM Python Defect Lab</b></a> (six curated presets covering exception widening, async retry logic, match patterns, slice bounds, and live line diffs across all 264 seeds).
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/money-shot.gif" alt="canaryfield terminal showcase over synthetic examples" width="900">
</p>

<p align="center"><sub>Every terminal line above comes from running the compiled canaryfield v0.62.0 release binary against examples/demo-project.</sub></p>

## Run it in 30 seconds

Clone the repository, install the prebuilt release binary, and score two gates side by side over the synthetic `examples/demo-project` target (`tests` runs `pytest` while `compile` only byte-compiles `sample.py`). The demo suite uses `pytest` (`python3 -m pip install pytest`), and `examples/demo-project` itself is never modified.

```sh
git clone https://github.com/david-engelmann/canaryfield.git
cd canaryfield
curl -fsSL https://raw.githubusercontent.com/david-engelmann/canaryfield/main/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
canaryfield \
  --target examples/demo-project \
  --gate "tests=python3 -m pytest -q" \
  --gate "compile=python3 -m py_compile sample.py" \
  --jobs 4 \
  --timeout 10
```

The command prints the deterministic 264-seed matrix (matching `examples/two-gates/catch-table.txt` byte for byte). Representative rows and exact summary counts are shown below.

```
canaryfield catch table
=======================

target           examples/demo-project
target unchanged true
clean exit for gate tests is 0
clean exit for gate compile is 0

seed      name                                                    planted file  tests           compile
--------  ------------------------------------------------------  ------------  --------------  --------------
seed-00   stale version string                                    sample.py     caught          waved-through
seed-04   swallowed exception                                     sample.py     caught          waved-through
seed-07   dropped call argument                                   sample.py     waved-through   waved-through
seed-16   widened exception handler                               sample.py     waved-through   waved-through
seed-28   swapped raised error                                    sample.py     caught          waved-through
seed-77   dropped parameter default                               sample.py     waved-through   waved-through
seed-119  dropped exception type                                  sample.py     waved-through   waved-through
seed-190  dropped last return value list element                  sample.py     waved-through   waved-through

summary per gate
  tests  caught 28  waved-through 12  not-applicable 224  gate-broken 0
  compile  caught 0  waved-through 40  not-applicable 224  gate-broken 0
```

`tests` catches `28` planted defects and waves `12` through, while `compile` catches `0` and waves all `40` applicable plantings through. Add `--check` to exit `1` whenever any baseline gate fails or any evaluated cell lands in `waved-through`, `gate-broken`, or `timed-out`.

```sh
canaryfield \
  --target examples/demo-project \
  --gate "tests=python3 -m pytest -q" \
  --gate "compile=python3 -m py_compile sample.py" \
  --jobs 4 \
  --check > /dev/null; echo "exit $?"
```

```
exit 1
```

Discover all `264` seeds with `--list-seeds`, inspect defect taxonomy counts with `--list-classes`, filter runs with `--seed ID` or `--defect-class CLASS`, export `canaryfield-seeds/64` with `--write-seed-pack PATH`, or plant each seed on its own throwaway git branch with `--plant git-branches`.

## What this is

A gate's catch rate is usually an assumption, because nothing continuously plants known bad changes to test the harness end to end. Canaryfield plants defects drawn from real defect classes as scratch copies or throwaway branches, runs them through the real CI commands, and records per gate which seeds were caught and which sailed past. Over time it builds the bad-change corpus that unique catches, overlap, and enforcement integrity depend on.

| Area | In scope | Out of scope |
| --- | --- | --- |
| Seed registry | 264 prefix-pinned Python 3.12 AST defect seeds (spanning 33 distinct defect classes) across `canaryfield-seeds/1` through `canaryfield-seeds/64` | Non-Python target languages or runtime chaos injection |
| Isolation | Parallel temporary scratch copies (`--plant copy`, `--jobs N`) or throwaway branches (`--plant git-branches`), skipping `.venv`, `venv`, `node_modules`, and caches | Mutating `--target` in place (`target_unchanged` SHA-256 check fails at exit `3` if anything shifts) |
| Gate evaluation | Repeatable `--gate NAME=COMMAND` runners (tests, linters, typecheckers, hooks) with clean baseline verification, bounded stderr excerpts, and Unix process-group timeouts | Rewriting your test suite or judging whether individual unit tests are tautological (`ostensible`) |
| Verdicts and discovery | `caught`, `waved-through`, `not-applicable`, `gate-broken`, `timed-out`, text and `--json` reports, `--check` CI gating, `--list-seeds`, `--list-classes` | Deciding which tests earn their CI runtime (`greenharvest`) or whether checks ran at all (`stillgate`) |
| Platforms | Pure-Rust CLI and library on Linux, macOS, and Windows plus in-browser `wasm32` (`plant_source_str` / `scan_source_str`) | Cloud telemetry or hosted execution |

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/how-it-works-light.svg" alt="How canaryfield plants defects and scores CI gates" width="900">
  </picture>
</p>

## Install

Releases carry prebuilt `.tar.gz` archives for Linux and macOS (`x86_64` and `aarch64`) plus a Windows `x86_64` `.zip` archive on the [Releases](https://github.com/david-engelmann/canaryfield/releases) page. Every archive carries a `.sha256` file, combined `SHA256SUMS`, and GitHub SLSA build provenance attestation.

```sh
# Linux & macOS (SHA-256 verified)
curl -fsSL https://raw.githubusercontent.com/david-engelmann/canaryfield/main/install.sh | sh

# Homebrew tap (macOS & Linux, SHA-256 verified)
brew install david-engelmann/tap/canaryfield

# From crates.io or cargo-binstall (Rust 1.80+)
cargo install canaryfield --locked
cargo binstall canaryfield
```

On Windows PowerShell, use `install.ps1` to verify and install the `x86_64-pc-windows-msvc` `.zip` release and add its bin directory to `PATH`.

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1
$env:PATH = "$env:LOCALAPPDATA\canaryfield\bin;$env:PATH"
```

From a local checkout, `cargo build --release --locked` leaves the binary at `target/release/canaryfield`, and `canaryfield --completions bash` (or `zsh`, `fish`, `powershell`) prints a shell completion script.

## GitHub Action and Scheduled Canary Runs

Wire `canaryfield` directly into GitHub Actions with `david-engelmann/canaryfield@v0.62.0` (`action.yml`), which installs the SHA-256-verified release binary, evaluates seed plantings in parallel across all configured gates, writes a Markdown catch matrix to `$GITHUB_STEP_SUMMARY`, and exits `1` under `check: "true"` when blind spots appear.

```yaml
- name: Audit CI gates against planted defects
  uses: david-engelmann/canaryfield@v0.62.0
  with:
    target: .
    gates: |
      tests=python -m pytest -q
      lint=ruff check .
    jobs: "4"
    timeout: "30"
    check: "true"
    json-out: canaryfield-report.json
```

See [GitHub Actions and CI](https://github.com/david-engelmann/canaryfield/blob/main/docs/CI.md) for scheduled workflow templates, `--defect-class` gating, and `--plant git-branches` setups.

## Benchmarks and Verification

Measured with `cargo run --release --locked --example bench` (`v0.62.0`, `aarch64-apple-darwin`, `--release --locked`) over `examples/demo-project/sample.py` and the full 264-seed registry with verified baseline and no-op `waved-through` assertions.

| Workload | Input shape | Measured output |
| --- | --- | --- |
| `write_seed_pack` | Serialize `canaryfield-seeds/64` (`78,138` bytes, 50 iters) | `0.905 ms/run` (`0.735 ms/run` repeat) |
| `scan_source_str` | Pure-memory 264-seed AST scan (`40` applicable plantings) | `483.00 ms/run` (`547 seeds/sec`) |
| `copy_sweep_jobs_1` | End-to-end 264-seed copy sweep (`--jobs 1`, `true` gate) | `3.857 s` (`target_unchanged=true`) |
| `copy_sweep_jobs_4` | End-to-end 264-seed copy sweep (`--jobs 4`, `true` gate) | `1.378 s` (`2.80x` single-worker / 4-worker no-op ratio) |

Run the full local verification suite from a clean checkout.

```sh
cargo test --locked
cargo fmt --check
cargo clippy --offline --lib --bins --examples --test launch_pins --test port8_pins --test port6_pins --test port6_conformance --test setup -- -D warnings
cargo check --locked --target wasm32-unknown-unknown --lib
cargo test --manifest-path playground/Cargo.toml --locked
cargo package --locked
```

## The Gate Truth Suite

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite architecture" width="900">
  </picture>
</p>

| Tool | Question answered | Primary evidence |
| --- | --- | --- |
| [stillgate](https://github.com/david-engelmann/stillgate) | Did the required check actually run? | Branch protection, workflow YAML, and job history |
| [finaltree](https://github.com/david-engelmann/finaltree) | What tree did CI actually evaluate? | Commit and tree lineage across merge queues |
| [blindgate](https://github.com/david-engelmann/blindgate) | What files did the gate actually read? | Linux `strace` descriptor and path reconstruction |
| [ostensible](https://github.com/david-engelmann/ostensible) | Can the test actually fail? | Static tautology scan and 4-family `pytest` mutants |
| [canaryfield](https://github.com/david-engelmann/canaryfield) | Does the harness catch planted defects? | 264 seeded Python defects across 33 defect classes evaluated against real gates |
| [greenharvest](https://github.com/david-engelmann/greenharvest) | Which tests earn their CI runtime? | Exact rational catch value per second of execution |

## Documentation

| If you want to... | Read |
| --- | --- |
| Try the 264-seed AST planter in browser memory | [Live WASM Defect Lab](https://david-engelmann.github.io/canaryfield/playground/) and [Playground Guide](https://github.com/david-engelmann/canaryfield/blob/main/docs/PLAYGROUND.md) |
| Browse the 12-chapter searchable handbook | [Published Handbook](https://david-engelmann.github.io/canaryfield/) |
| Install, configure workflows, or inspect every flag | [Operator Guide](https://github.com/david-engelmann/canaryfield/blob/main/docs/GUIDE.md), [CLI Reference](https://github.com/david-engelmann/canaryfield/blob/main/docs/CLI.md), and [GitHub Actions Guide](https://github.com/david-engelmann/canaryfield/blob/main/docs/CI.md) |
| Reproduce examples, catch tables, and benchmarks | [Examples](https://github.com/david-engelmann/canaryfield/blob/main/examples/README.md) and [Benchmarks](https://github.com/david-engelmann/canaryfield/blob/main/docs/BENCHMARKS.md) |
| Understand parser bounds, engine isolation, and schemas | [Architecture](https://github.com/david-engelmann/canaryfield/blob/main/docs/ARCHITECTURE.md) and [Wire Formats](https://github.com/david-engelmann/canaryfield/blob/main/docs/FORMATS.md) |
| Compare `canaryfield` against linters, coverage, and mutators | [Comparison](https://github.com/david-engelmann/canaryfield/blob/main/docs/COMPARISON.md) and [FAQ](https://github.com/david-engelmann/canaryfield/blob/main/docs/FAQ.md) |
| Review roadmap, conduct, security, and contribution gates | [Roadmap](https://github.com/david-engelmann/canaryfield/blob/main/ROADMAP.md), [Security Policy](https://github.com/david-engelmann/canaryfield/blob/main/SECURITY.md), [Code of Conduct](https://github.com/david-engelmann/canaryfield/blob/main/CODE_OF_CONDUCT.md), and [Contributing](https://github.com/david-engelmann/canaryfield/blob/main/CONTRIBUTING.md) |

## Status

The local seed is done and the repository stands on GitHub. The `403` refusals recorded on 31 October 2026 during initial remote setup no longer hold, and all work lands through pull requests against `main`. The executable contract lives in [CONTRACT.md](CONTRACT.md), and `AGENTS.md` stands in this repository copied verbatim from the canonical template above its marked line with `canaryfield`'s annex below it.

`canaryfield` runs as a zero-dependency pure-Rust library crate, CLI, and `wasm32` browser playground (`canaryfield-playground`), while the historical Python reference package has been retired after recording the `PORT1` through `PORT6` conformance suites. Every example fixture in this repository is synthetic, and proving runs executed by the owner against scratch clones of real project trees are reported as numbers only and never committed here.

Pinned formats stand at `canaryfield-seeds/1` through `canaryfield-seeds/64` across `264` prefix-pinned defect seeds, and the committed examples regenerate byte identical through the CLI on every head.

## Licence

MIT. See LICENSE.
