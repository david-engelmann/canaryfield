# Examples

`demo-project` is a small Python tree used by the README Quickstart and by `two-gates`. `test_sample.py` is a pytest suite, so the tests gate is `python3 -m pytest -q` (the demo suite needs pytest, for example from `python3 -m pip install pytest`).

`two-gates` holds the committed catch table from that Quickstart over the current 260 seed registry. The full table in `two-gates/catch-table.txt` matches the README command when it is run from the repo root.

```sh
canaryfield \
  --target examples/demo-project \
  --gate "tests=python3 -m pytest -q" \
  --gate "compile=python3 -m py_compile sample.py" \
  --timeout 10 \
  --out examples/two-gates
```

`seed-pack.json` is the versioned `canaryfield-seeds/63` pack written by `--write-seed-pack`. `catch-table.txt` and `catch-table.json` at this directory's root are the single-gate companion tables the seat regenerates with each registry slice.
