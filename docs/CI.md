# GitHub Actions and CI

Wire `canaryfield` directly into GitHub Actions using the repository's composite Action `david-engelmann/canaryfield@v0.62.0` (`action.yml`) or by invoking the verified binary from `install.sh`.

## Reusable Composite Action (`action.yml`)

The composite Action downloads and SHA-256-verifies the `canaryfield` binary, runs all configured gates in parallel, writes a formatted Markdown catch matrix directly to `$GITHUB_STEP_SUMMARY`, and enforces `--check` when requested.

```yaml
name: canaryfield-gate-audit

on:
  pull_request:
  schedule:
    - cron: "0 6 * * 1"
  workflow_dispatch:

permissions:
  contents: read

jobs:
  audit-gates:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: "3.12"
      - name: Install project test and lint tools
        run: python -m pip install pytest ruff
      - name: Score CI gates against planted defects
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

## Action Inputs

| Input | Required | Default | Description |
| --- | --- | --- | --- |
| `target` | No | `.` | Target Python directory or git repository to plant into |
| `gates` | Yes | | Newline-separated `NAME=COMMAND` gate definitions |
| `plant` | No | `copy` | Planting strategy (`copy` or `git-branches`) |
| `seeds` | No | `""` | Optional newline- or comma-separated `--seed` filters |
| `defect-classes` | No | `""` | Optional newline-separated `--defect-class` filters |
| `jobs` | No | `4` | Parallel worker count in `copy` mode |
| `timeout` | No | `30` | Per-gate timeout in seconds |
| `check` | No | `true` | Exit `1` when baseline fails or any cell is `waved-through`, `gate-broken`, or `timed-out` |
| `version` | No | `v0.62.0` | Release tag to install |
| `summary` | No | `true` | Append Markdown catch matrix to `$GITHUB_STEP_SUMMARY` |
| `json-out` | No | `""` | Optional file path for the JSON catch report |

## Action Outputs

- `exit-code` Exit status returned by `canaryfield` (`0`, `1`, `2`, or `3`).
- `catch-summary` Compact per-gate summary of `caught` and `waved-through` counts.
- `json-report` Path to the generated JSON catch-table document.

## Direct Binary Invocation in GitHub Actions

For `git-branches` audits or artifact archiving without the composite Action, install the release binary via `install.sh` and upload `--out` reports directly.

```yaml
- name: Install canaryfield
  run: |
    curl -fsSL https://raw.githubusercontent.com/david-engelmann/canaryfield/main/install.sh | sh
    echo "$HOME/.local/bin" >> "$GITHUB_PATH"
- name: Run canaryfield sweep
  run: |
    canaryfield \
      --target . \
      --gate "tests=python -m pytest -q" \
      --gate "compile=python -m py_compile sample.py" \
      --jobs 4 \
      --out ./canaryfield-out
```
