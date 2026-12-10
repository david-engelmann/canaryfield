# Benchmarks

`examples/bench.rs` is a reproducible benchmark over `examples/demo-project/sample.py` and the full 264-seed `canaryfield-seeds/64` registry.

## Measured Results (`v0.62.0`, Apple Silicon `--release`)

| Workload | Shape | Measured Output |
| --- | --- | --- |
| `write_seed_pack` | Serialize full `canaryfield-seeds/64` JSON (`78,138` bytes, 50 iterations) | `0.411 ms/run` |
| `scan_source_str` | Pure-memory 264-seed AST scan over `sample.py` (`40` applicable plantings, 10 iterations) | `218.47 ms/run` (`1,208 seeds/sec`) |
| `copy_sweep_jobs_1` | End-to-end scratch-copy sweep across 264 seeds (`--jobs 1`, `true` gate) | `2.522 s` (`target_unchanged=true`) |
| `copy_sweep_jobs_4` | End-to-end scratch-copy sweep across 264 seeds (`--jobs 4`, `true` gate) | `0.927 s` (`target_unchanged=true`) |

## Reproduce Locally

```sh
cargo run --release --locked --example bench
```

Parallel execution (`--jobs 4`) cuts end-to-end `copy` mode elapsed time by more than 2.7x on `examples/demo-project` while cleaning up each per-seed scratch copy immediately and reassembling rows in deterministic `SEEDS` order.
