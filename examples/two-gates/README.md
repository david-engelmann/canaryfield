# Two gates over one field

This example runs the slice 1 demo project through two gates in a single run. The tests gate runs the project test suite. The compile gate only checks that every file still compiles.

The catch table carries one column per gate and the gates honestly disagree. The test suite catches twenty eight of the forty seeds that plant into the demo project, and two hundred and twenty four of the two hundred and sixty four seeds do not apply at all. The compile gate catches none of them because every planted defect still parses. A seed can therefore be caught and waved through in the same run and both verdicts are true at once.

Regenerate the tables from the repo root with one command, the canaryfield binary standing built by cargo and on the path.

canaryfield --target examples/demo-project --gate "tests=python3 -m pytest -q" --gate "compile=python3 -m py_compile sample.py" --timeout 10 --out examples/two-gates
