---
name: canaryfield
description: Plant real seeded Python defect classes into isolated scratch copies or throwaway git branches using canaryfield, score tests, linters, typecheckers, and review hooks side by side, and export canaryfield-seeds/64 packs.
---

# Canaryfield CI Gate Scoring Skill

Use `canaryfield` whenever you need to test whether a CI gate layer (unit tests, linters, typecheckers, custom hooks, or review scripts) actually catches real defect classes instead of waving them through.

## When to Use This Skill

- A test suite or CI pipeline passes on a codebase and you want empirical proof of which defect classes it catches (`caught`) versus misses (`waved-through`).
- You want to compare multiple gates side by side (`--gate tests=... --gate lint=... --gate types=...`) to measure overlap and shared blind spots.
- You want to discover available defect classes (`--list-classes`) or seed IDs (`--list-seeds`), or export the `canaryfield-seeds/64` pack (`--write-seed-pack`).

## Quick Commands

Score two gates in parallel over isolated scratch copies (`examples/demo-project` stays byte identical).

```sh
canaryfield \
  --target examples/demo-project \
  --gate "tests=python3 -m pytest -q" \
  --gate "compile=python3 -m py_compile sample.py" \
  --jobs 4 \
  --timeout 10
```

Fail CI (`exit 1`) whenever any gate fails baseline or waves any applicable defect through.

```sh
canaryfield \
  --target . \
  --gate "tests=pytest -q" \
  --jobs 4 \
  --check
```

Target specific defect classes or seeds on large repositories.

```sh
canaryfield --list-classes
canaryfield --list-seeds --json
canaryfield --target . --gate "tests=pytest -q" --defect-class "hidden failure" --seed seed-04 --jobs 4
```

Plant each applicable seed onto its own throwaway branch inside an isolated scratch git clone.

```sh
canaryfield --target . --plant git-branches --gate "tests=pytest -q"
```

## Interpreting Verdicts

- `caught` The gate exited `0` on the unplanted baseline and non-zero on the planted defect copy.
- `waved-through` The gate exited `0` on both the baseline and the planted defect copy. Inspect with `--seed <id> --keep-scratch --work-root <empty-directory>` to close the blind spot.
- `not-applicable` No eligible inspected non-test Python file (excluding skipped trees and symlinks) carried a matching AST site where the seed produced a valid compile-accepted change, while unparseable files are reported separately in `unparseable_files`.
- `gate-broken` The gate exited non-zero on the unplanted baseline copy and therefore caught nothing.
- `timed-out` The planted defect caused the gate to exceed `--timeout` seconds. On Unix, the runner kills the child process group before reaping the child and recording the timeout. On Windows, timeout teardown kills the direct gate process.

## Exit Codes

- `0` Scoring completed (and under `--check`, zero baseline failures, `waved-through`, `gate-broken`, or `timed-out` cells occurred).
- `1` `--check` was passed and at least one gate failed baseline or at least one seed cell landed in `waved-through`, `gate-broken`, or `timed-out`.
- `2` Argument refusal, unknown `--seed` / `--defect-class`, non-empty `--work-root`, or missing git repository in `git-branches` mode.
- `3` Target tree changed during the run (`target_unchanged: false`).
