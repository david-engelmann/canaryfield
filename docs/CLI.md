# Command Line Reference

`canaryfield` ships as one static binary with zero runtime dependencies. Long options follow standard POSIX double-dash syntax, valued long options also accept `=VALUE`, and long option names support unambiguous prefix matching.

## Synopsis

```text
canaryfield [-h] [-V] [--target TARGET] [--gate NAME=COMMAND]
            [--plant {copy,git-branches}] [--write-seed-pack PATH]
            [--out OUT] [--json] [--check] [--timeout TIMEOUT]
            [--work-root WORK_ROOT] [--keep-scratch] [--seed ID]
            [--defect-class CLASS] [--jobs N] [--list-seeds]
            [--list-classes] [--completions SHELL]
```

## Run Options

| Flag | Default | Description |
| --- | --- | --- |
| `--target TARGET` | required | Target Python directory or git repository to copy and plant into (never modified in place) |
| `--gate NAME=COMMAND` | required (repeatable) | Named gate command run against the unplanted baseline and every applicable seed |
| `--plant {copy,git-branches}` | `copy` | Planting strategy (`copy` for parallel scratch trees, `git-branches` for a scratch git clone) |
| `--jobs N` | `1` | Positive worker thread count for `--plant copy` (results reassemble in canonical `SEEDS` order) |
| `--seed ID` | all 264 seeds | Repeatable seed filter such as `seed-00` or `seed-16` |
| `--defect-class CLASS` | all classes | Repeatable defect taxonomy filter such as `"hidden failure"` |
| `--timeout TIMEOUT` | `120` | Integer per-gate execution timeout in seconds |
| `--work-root WORK_ROOT` | OS temp dir | Empty parent directory for scratch copies or scratch git clone |
| `--keep-scratch` | `false` | Retain planted scratch copies or scratch git branches after the run |
| `--out OUT` | unset | Directory to write `catch-table.txt` and `catch-table.json` into |
| `--json` | `false` | Print sorted-key JSON to standard output instead of text |
| `--check` | `false` | Exit `1` whenever a baseline gate fails or any cell is `waved-through`, `gate-broken`, or `timed-out` |

## Discovery and Utility Doors

| Flag | Output | Notes |
| --- | --- | --- |
| `-h`, `--help` | Usage and flag summary | Exits `0` |
| `-V`, `--version` | `canaryfield <version>` | Exits `0` |
| `--list-seeds` | All 264 seeds (`id`, `defect_class`, `name`) | Accepts `--json`, cannot combine with run or pack options |
| `--list-classes` | Sorted defect classes with seed counts | Accepts `--json`, cannot combine with run or pack options |
| `--write-seed-pack PATH` | Writes `canaryfield-seeds/64` JSON pack | Exits `0` |
| `--completions SHELL` | `bash`, `zsh`, `fish`, or `powershell` script | Cannot combine with run or discovery options |

## Exit Codes

| Code | Meaning |
| --- | --- |
| `0` | Completed cleanly (and under `--check`, zero blind spots or broken baselines occurred) |
| `1` | `--check` detected a baseline failure or a `waved-through`, `gate-broken`, or `timed-out` cell, or standard output could not be written (including `--list-seeds`, `--list-classes`, help, completions, or reports even without `--check`) |
| `2` | Argument refusal, unknown `--seed` or `--defect-class`, invalid `--work-root`, or non-git target under `--plant git-branches` |
| `3` | Live `--target` tree changed during the run (`target_unchanged` evaluated to `false`) |
