# Benchmarks

`examples/bench.rs` is a reproducible synthetic-workload benchmark over `examples/demo-project/sample.py` and the full 264-seed `canaryfield-seeds/64` registry.

## Audited Samples (`v0.62.0`, `aarch64-apple-darwin`, `--release --locked`)

- **Command** `cargo run --release --locked --example bench`
- **No-op gate correctness assertions enforced by `examples/bench.rs` before printing** `clean_exits["noop"] == 0`, `target_unchanged == true`, and all `40` applicable plantings evaluate to `waved-through` (all remaining `224` seeds are `not-applicable`).
- **Ratio definition** One-worker elapsed time (`copy_sweep_jobs_1`) divided by four-worker elapsed time (`copy_sweep_jobs_4`) on the synthetic no-op-gate (`true`) copy workload only, not a general speedup claim for external test suites.

| Workload | Shape | Measured Output (Sample A) | Measured Output (Sample B) |
| --- | --- | --- | --- |
| `write_seed_pack` | Serialize full `canaryfield-seeds/64` JSON (`78,138` bytes, 50 iterations) | `0.905 ms/run` | `0.735 ms/run` |
| `scan_source_str` | Pure-memory 264-seed AST scan over `sample.py` (`40` applicable plantings, 10 iterations) | `483.00 ms/run` (`547 seeds/sec`) | `993.58 ms/run` (`266 seeds/sec`) |
| `copy_sweep_jobs_1` | End-to-end scratch-copy sweep across 264 seeds (`--jobs 1`, `true` gate) | `3.857 s` (`target_unchanged=true`) | `6.208 s` (`target_unchanged=true`) |
| `copy_sweep_jobs_4` | End-to-end scratch-copy sweep across 264 seeds (`--jobs 4`, `true` gate) | `1.378 s` (`target_unchanged=true`, `2.80x`) | `1.047 s` (`target_unchanged=true`, `5.93x`) |

## Reproduce Locally

```sh
cargo run --release --locked --example bench
```

Parallel execution (`--jobs 4`) yielded `2.80x` (`3.857 s / 1.378 s`) in Sample A and `5.93x` (`6.208 s / 1.047 s`) in Sample B on the shared Apple Silicon development box for the observed no-op-gate workload while cleaning up each per-seed scratch copy immediately and reassembling rows in deterministic `SEEDS` order.
