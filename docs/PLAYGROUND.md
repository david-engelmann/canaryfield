# Live WASM Python Defect Lab Playground

Explore `canaryfield`'s 264-seed Python AST planter directly inside your browser with zero server calls, zero API keys, and zero local installation at `https://david-engelmann.github.io/canaryfield/playground/`.

## How the Playground Works

1. **Pure-Rust Engine Compiled to `wasm32-unknown-unknown`** The `playground/` crate wraps `canaryfield::scan_source_str` and `canaryfield::plant_source_str` with `wasm-bindgen` so CPython 3.12 lexing, parsing, AST mutation, unparsing, and `compile_accepts` validation run completely client-side.
2. **Six Curated Presets Plus Free-Form Editing** Load the repository's `examples/demo-project/sample.py` or switch across Auth Token Guard, Async Payment Retry, Pricing & Slice Rules, Match Policy Router, and Data Window Filter, or paste any Python module of your own.
3. **Instant Defect-Class Filtering and Line Diffs** Filter applicable plantings by defect class (`hidden failure`, `missing input`, `wrong predicate`, `boundary error`, `wrong branch`, and more), inspect exact removed and planted lines, preview typical gate blind spots across `py_compile`, `ruff`, `mypy`, and unit tests, and copy the exact `canaryfield --seed <id>` CLI command.

## Building and Testing Locally

```sh
cargo test --manifest-path playground/Cargo.toml --locked
wasm-pack build playground --target web --out-dir target/pkg --no-opt
```

To stage and preview the full handbook together with the `/playground/` app locally, run the documentation sync script and `mdbook serve`.

```sh
sh book/sync-docs.sh
mkdir -p book/build/playground
cp playground/web/index.html book/build/playground/
cp playground/target/pkg/*.js playground/target/pkg/*.wasm book/build/playground/
mdbook build book
```
