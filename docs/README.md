# canaryfield Documentation

Canaryfield asks whether your CI harness actually catches real defects by planting 264 registered Python defect seeds (spanning 33 distinct defect classes) into isolated scratch copies and scoring every gate.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/how-it-works-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/how-it-works-light.svg" alt="How canaryfield works" width="900">
  </picture>
</p>

## Handbook Contents

- [Operator Guide](GUIDE.md) Step-by-step installation, environment setup, and day-two usage patterns.
- [CLI Reference](CLI.md) Complete synopsis, run options, `--list-seeds` / `--list-classes`, and exit codes.
- [GitHub Actions and CI](CI.md) Reusable `action.yml` inputs, `$GITHUB_STEP_SUMMARY` matrix, and workflow templates.
- [WASM Playground](PLAYGROUND.md) Zero-server browser Python Defect Lab backed by `wasm32-unknown-unknown`.
- [Examples](../examples/README.md) Synthetic targets, single-gate vs two-gate catch tables, and `canaryfield-seeds/64`.
- [Architecture](ARCHITECTURE.md) Internal pipeline stages, pure-Rust parser bounds, isolation invariants, and Gate Truth suite boundaries.
- [Benchmarks](BENCHMARKS.md) Reproducible throughput and `--jobs` parallel scaling results from `examples/bench.rs`.
- [Wire Formats](FORMATS.md) Deterministic JSON and human-readable report schemas, status enumerations, and stability rules.
- [Comparison](COMPARISON.md) Technical comparison against traditional coverage, linters, mutation frameworks, and sibling Gate Truth tools.
- [FAQ](FAQ.md) Direct answers to common engineering, performance, and CI adoption questions.
- [Changelog](../CHANGELOG.md) Release milestone summaries.
- [Security Policy](../SECURITY.md) Execution model and private vulnerability reporting.
- [Contributing](../CONTRIBUTING.md) Contract-first development rules and exact-final-head local gates.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/gate-truth-arc-dark.svg">
    <img src="https://raw.githubusercontent.com/david-engelmann/canaryfield/main/docs/media/gate-truth-arc-light.svg" alt="Gate Truth verification suite" width="900">
  </picture>
</p>
