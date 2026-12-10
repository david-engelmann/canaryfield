# Frequently Asked Questions

## Does Canaryfield ever touch my working directory or git branches?

No. Both `--plant copy` and `--plant git-branches` operate strictly inside temporary scratch directories (or `--work-root`), skipping `.venv`, `venv`, `node_modules`, `build`, `dist`, `site-packages`, and cache trees, and Canaryfield hashes the `--target` tree before and after execution to report `"target_unchanged": true`.

## Why are some seeds marked `not-applicable`?

Each registered seed (`264` under `canaryfield-seeds/64`) targets a specific Python AST construct (for example `async def` / `await`, `match` / `case` sequence patterns, `try` / `else` blocks, f-string format specs, or starred unpacking). If your target codebase contains zero occurrences of that construct, the seed cannot be planted honestly and is recorded as `not-applicable` rather than inflating or deflating catch percentages.

## What is the difference between `--plant copy` and `--plant git-branches`?

`--plant copy` writes each planted tree into a plain scratch directory (parallelizable via `--jobs N`, removing each per-seed scratch folder once scored unless `--keep-scratch` is passed) for fast scoring of test suites and compilers. `--plant git-branches` initializes a scratch git clone and commits each planted seed onto its own branch so diff-aware gates (`git diff main...HEAD` linters, secret scanners, or PR review hooks) can be scored identically to real pull requests.

## How do I enforce catch thresholds in CI or focus on one defect family?

Pass `--check` to exit `1` whenever a baseline gate fails or any evaluated seed is `waved-through`, `gate-broken`, or `timed-out`, and combine it with repeatable `--seed ID` or `--defect-class CLASS` flags to enforce strict regression gates on targeted bug families while tracking the full 264-seed matrix on scheduled runs.

## How do I inspect the exact code change a `waved-through` seed made?

Pass `--keep-scratch` and `--work-root /tmp/cf-inspect`. Canaryfield leaves the planted scratch copies or scratch clone intact after printing the catch table so you can `diff -u` any surviving seed against the clean target and write the missing test or lint rule.
