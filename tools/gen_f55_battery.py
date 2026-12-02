"""Independent implementation of canaryfield feature slice 55
obligations F55-1 and F55-4 over Python's ast module,
recording the PORT2 battery entries for seed-260 to
seed-263.

Written from CONTRACT.md's feature slice 55 section alone.
The standing entries for seed-00 to seed-259 are never touched:
the file round-trips byte-identically under the dump format
below, which the script verifies on the standing entries
before writing anything.
"""

import ast
import base64
import copy
import hashlib
import json
import os
import sys
import tempfile
import time


def write_bytes(path, data):
    """Write bytes with retries, because the box's write fault
    refuses file creation in waves and a single attempt is not
    evidence. Verifies the size after the write lands."""
    for attempt in range(300):
        try:
            with open(path, "wb") as fh:
                fh.write(data)
            if os.path.getsize(path) != len(data):
                raise OSError("short write")
            return
        except OSError:
            time.sleep(5)
    raise OSError("no write window for " + path)


def write_text(path, text):
    write_bytes(path, text.encode("utf-8"))


PATH = os.path.join(os.environ["GITHUB_WORKSPACE"], "tests/conformance/port2_cases.json")
PATH2 = os.path.join(os.environ["GITHUB_WORKSPACE"], "tests/conformance/port2_cases_part2.json")

TMPBASE = os.path.join(os.environ["GITHUB_WORKSPACE"], ".tmpgen")

COLLECT_LIMIT = 994


def _collect_attributes(tree):
    # The collection walks the tree without
    # recursion and refuses past the depth
    # ceiling the collectors read, the
    # measurement of PORT2-7 with the root at
    # depth one, the reading the port's own
    # collector carries. It returns the
    # attribute hits with their parents and
    # depths.
    parents = {}
    depths = {}
    hits = []
    stack = [(tree, 1)]
    while stack:
        node, depth = stack.pop()
        if depth > COLLECT_LIMIT:
            raise RecursionError(
                "the tree stands past the depth the collectors read"
            )
        depths[id(node)] = depth
        if isinstance(node, ast.Attribute):
            hits.append(node)
        for child in ast.iter_child_nodes(node):
            parents[id(child)] = node
            stack.append((child, depth + 1))
    return hits, parents, depths


def _replace_with_value(hits, parents, depths):
    hits.sort(key=lambda node: -depths[id(node)])
    for node in hits:
        parent = parents[id(node)]
        for field, value in ast.iter_fields(parent):
            if value is node:
                setattr(parent, field, node.value)
                break
            if isinstance(value, list):
                for index, item in enumerate(value):
                    if item is node:
                        value[index] = node.value
                        break
                else:
                    continue
                break
    return True


def _collect_subscripts(tree):
    # The subscript collection walks the tree
    # in the shape of the attribute collection,
    # under the same depth ceiling.
    parents = {}
    depths = {}
    hits = []
    stack = [(tree, 1)]
    while stack:
        node, depth = stack.pop()
        if depth > COLLECT_LIMIT:
            raise RecursionError(
                "the tree stands past the depth the collectors read"
            )
        depths[id(node)] = depth
        if isinstance(node, ast.Subscript):
            hits.append(node)
        for child in ast.iter_child_nodes(node):
            parents[id(child)] = node
            stack.append((child, depth + 1))
    return hits, parents, depths


def _collect_subscripts(tree):
    # The subscript collection walks the tree
    # in the shape of the attribute collection,
    # under the same depth ceiling.
    parents = {}
    depths = {}
    hits = []
    stack = [(tree, 1)]
    while stack:
        node, depth = stack.pop()
        if depth > COLLECT_LIMIT:
            raise RecursionError(
                "the tree stands past the depth the collectors read"
            )
        depths[id(node)] = depth
        if isinstance(node, ast.Subscript):
            hits.append(node)
        for child in ast.iter_child_nodes(node):
            parents[id(child)] = node
            stack.append((child, depth + 1))
    return hits, parents, depths


def _collect_unary(tree, op_type):
    # The unary collection walks the tree
    # in the shape of the subscript
    # collection, under the same depth
    # ceiling, gathering the unary
    # operations whose operator is the
    # one asked for.
    parents = {}
    depths = {}
    hits = []
    stack = [(tree, 1)]
    while stack:
        node, depth = stack.pop()
        if depth > COLLECT_LIMIT:
            raise RecursionError(
                "the tree stands past the depth the collectors read"
            )
        depths[id(node)] = depth
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, op_type):
            hits.append(node)
        for child in ast.iter_child_nodes(node):
            parents[id(child)] = node
            stack.append((child, depth + 1))
    return hits, parents, depths


def _replace_with_operand(hits, parents, depths):
    hits.sort(key=lambda node: -depths[id(node)])
    for node in hits:
        parent = parents[id(node)]
        for field, value in ast.iter_fields(parent):
            if value is node:
                setattr(parent, field, node.operand)
                break
            if isinstance(value, list):
                for index, item in enumerate(value):
                    if item is node:
                        value[index] = node.operand
                        break
                else:
                    continue
                break
    return True


def _collect_keywords(tree):
    # The keyword collection walks the
    # tree in the shape of the subscript
    # collection, under the same depth
    # ceiling, gathering the named keyword
    # arguments.
    parents = {}
    depths = {}
    hits = []
    stack = [(tree, 1)]
    while stack:
        node, depth = stack.pop()
        if depth > COLLECT_LIMIT:
            raise RecursionError(
                "the tree stands past the depth the collectors read"
            )
        depths[id(node)] = depth
        if isinstance(node, ast.keyword) and node.arg is not None:
            hits.append(node)
        for child in ast.iter_child_nodes(node):
            parents[id(child)] = node
            stack.append((child, depth + 1))
    return hits, parents, depths


def apply_260(tree):
    # Dropped slice bound pair of a text.
    # Both bounds of the first slice in a
    # text that carries both bounds are
    # removed.
    targets = [
        node
        for node in ast.walk(tree)
        if isinstance(node, ast.Slice)
        and node.lower is not None
        and node.upper is not None
    ]
    if not targets:
        return False
    first = min(targets, key=lambda n: (n.lineno, n.col_offset))
    first.lower = None
    first.upper = None
    return True


def apply_261(tree):
    # Swapped slice bounds of a text. The
    # bounds of the first slice in a text
    # that carries both bounds are
    # exchanged.
    targets = [
        node
        for node in ast.walk(tree)
        if isinstance(node, ast.Slice)
        and node.lower is not None
        and node.upper is not None
    ]
    if not targets:
        return False
    first = min(targets, key=lambda n: (n.lineno, n.col_offset))
    first.lower, first.upper = first.upper, first.lower
    return True


def apply_262(tree):
    # Dropped match pattern element. The
    # first element of every sequence
    # pattern carrying at least two
    # elements is removed.
    targets = [
        node
        for node in ast.walk(tree)
        if isinstance(node, ast.MatchSequence) and len(node.patterns) >= 2
    ]
    for node in targets:
        node.patterns = node.patterns[1:]
    return bool(targets)


def apply_263(tree):
    # Swapped match pattern elements. The
    # first two elements of every sequence
    # pattern carrying at least two
    # elements are exchanged.
    targets = [
        node
        for node in ast.walk(tree)
        if isinstance(node, ast.MatchSequence) and len(node.patterns) >= 2
    ]
    for node in targets:
        node.patterns[0], node.patterns[1] = node.patterns[1], node.patterns[0]
    return bool(targets)


APPLIES = {
    "seed-260": apply_260,
    "seed-261": apply_261,
    "seed-262": apply_262,
    "seed-263": apply_263,
}


def surface(fn):
    try:
        return {"t": fn()}
    except RecursionError:
        return "recursion"


def matches(computed, standing):
    """Whether a computed surface spells the standing record,
    which may stand in text form or in digest form."""
    if computed == standing:
        return True
    if isinstance(standing, str):
        return False
    if isinstance(computed, dict) and isinstance(standing, dict) and "sha256" in standing:
        text = computed["t"]
        return (
            len(text) == standing["len"]
            and hashlib.sha256(text.encode("utf-8")).hexdigest() == standing["sha256"]
        )
    return False


def application(tree, seed_fn, standing_dump, standing_render):
    try:
        answer = seed_fn(tree)
    except RecursionError:
        return {"apply": "raised"}, standing_dump, standing_render
    entry = {"bool": answer}
    dump = surface(lambda: ast.dump(tree))
    render = surface(lambda: ast.unparse(tree))
    if not matches(dump, standing_dump):
        entry["dump"] = dump
    if not matches(render, standing_render):
        entry["render"] = render
    return entry, dump, render


def extend_apply_case(case):
    source = case["source"]
    tree = ast.parse(source)
    # Self-check: the standing surfaces are this implementation's own.
    assert matches(surface(lambda: ast.dump(tree)), case["dump0"]), case["name"]
    assert matches(surface(lambda: ast.unparse(tree)), case["render0"]), case["name"]
    for seed_id, seed_fn in APPLIES.items():
        work = ast.parse(source)
        first, dump, render = application(
            work, seed_fn, case["dump0"], case["render0"]
        )
        second, _d, _r = application(work, seed_fn, dump, render)
        case["seeds"][seed_id] = {"first": first, "second": second}


IGNORED_PARTS = {".git", "__pycache__", ".pytest_cache"}


def is_test_file(relative):
    name = relative.split("/")[-1]
    if name in ("conftest.py", "test.py"):
        return True
    if name.startswith("test_") or name.endswith("_test.py"):
        return True
    return any(part in ("tests", "test", "testing") for part in relative.split("/"))


def stage(case, base):
    root = os.path.join(base, "proj")
    os.makedirs(root)
    for rel, spec in case["files"].items():
        if rel == "__outside__":
            write_text(os.path.join(base, "outside.py"), spec["t"])
            continue
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True) if os.path.dirname(rel) else None
        if "link" in spec:
            os.symlink(spec["link"], path)
        elif "bytes_b64" in spec:
            write_bytes(path, base64.b64decode(spec["bytes_b64"]))
        else:
            write_text(path, spec["t"])
    return root


def collect_candidates(root):
    out = []
    for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
        dirnames[:] = sorted(d for d in dirnames if not os.path.islink(os.path.join(dirpath, d)))
        for name in sorted(filenames):
            if name.endswith(".py"):
                out.append(os.path.join(dirpath, name))
    relatives = []
    for path in out:
        rel = os.path.relpath(path, root).replace(os.sep, "/")
        relatives.append((rel, path))
    relatives.sort()
    return relatives


def plant_one(root, seed_fn):
    planted = []
    skipped = []
    resolved_root = os.path.realpath(root)
    for rel, path in collect_candidates(root):
        parts = rel.split("/")
        if is_test_file(rel):
            continue
        if any(part in IGNORED_PARTS for part in parts):
            continue
        if os.path.islink(path):
            continue
        resolved = os.path.realpath(path)
        if resolved != resolved_root and not resolved.startswith(resolved_root + os.sep):
            continue
        with open(path, "rb") as fh:
            raw = fh.read()
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError:
            if rel not in skipped:
                skipped.append(rel)
            continue
        text = text.replace("\r\n", "\n").replace("\r", "\n")
        try:
            tree = ast.parse(text)
        except (SyntaxError, ValueError, RecursionError):
            if rel not in skipped:
                skipped.append(rel)
            continue
        before = ast.dump(tree)
        applied = seed_fn(tree)
        if applied and ast.dump(tree) != before:
            rendered = ast.unparse(tree)
            try:
                compile(rendered, rel, "exec")
            except (SyntaxError, ValueError):
                continue
            write_text(path, rendered + "\n")
            planted.append(rel)
    planted.sort()
    return planted, skipped


def collect_after(root):
    out = {}
    for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
        for name in dirnames + filenames:
            path = os.path.join(dirpath, name)
            rel = os.path.relpath(path, root).replace(os.sep, "/")
            if os.path.islink(path):
                out[rel] = {"link": os.readlink(path)}
            elif os.path.isfile(path):
                with open(path, "rb") as fh:
                    raw = fh.read()
                try:
                    out[rel] = {"t": raw.decode("utf-8")}
                except UnicodeDecodeError:
                    out[rel] = {
                        "b64sha": hashlib.sha256(raw).hexdigest(),
                        "len": len(raw),
                    }
    return out


def extend_plant_case(case):
    standing = case["seeds"]["seed-00"]
    for seed_id, seed_fn in APPLIES.items():
        with tempfile.TemporaryDirectory(dir=TMPBASE) as base:
            root = stage(case, base)
            try:
                planted, skipped = plant_one(root, seed_fn)
            except RecursionError:
                case["seeds"][seed_id] = {
                    "raised": "RecursionError",
                    "skipped": [],
                    "after": copy.deepcopy(standing["after"]),
                }
                continue
            after = collect_after(root)
            # Prefer the standing spec wherever the bytes stand.
            for rel, spec in after.items():
                want = standing["after"].get(rel)
                if want is not None and "link" not in want:
                    if "t" in want and spec.get("t") == want["t"]:
                        after[rel] = copy.deepcopy(want)
                    elif "b64sha" in want and spec.get("b64sha") == want["b64sha"]:
                        after[rel] = copy.deepcopy(want)
            entry = {"planted": planted, "skipped": skipped, "after": after}
            if "outside_after" in standing:
                entry["outside_after"] = copy.deepcopy(standing["outside_after"])
                # Order the keys the way the standing entries carry them.
                entry = {
                    "planted": entry["planted"],
                    "skipped": entry["skipped"],
                    "outside_after": entry["outside_after"],
                    "after": entry["after"],
                }
            case["seeds"][seed_id] = entry


def main():
    os.makedirs(TMPBASE, exist_ok=True)
    with open(PATH, "rb") as fh:
        raw = fh.read()
    data = json.loads(raw)
    check = json.dumps(data, indent=1, ensure_ascii=False).encode() + b"\n"
    assert check == raw, "the standing file does not round-trip"
    if os.path.exists(PATH2):
        with open(PATH2, "rb") as fh:
            raw2 = fh.read()
        data2 = json.loads(raw2)
        check2 = json.dumps(data2, indent=1, ensure_ascii=False).encode() + b"\n"
        assert check2 == raw2, "the standing second file does not round-trip"
        data["cases"] = data["cases"] + data2["cases"]
    for case in data["cases"]:
        if case["kind"] == "apply":
            if case.get("parse") == "ok":
                extend_apply_case(case)
            else:
                assert "seeds" not in case, case["name"]
        else:
            extend_plant_case(case)
    sizes = [
        len(json.dumps(case, indent=1, ensure_ascii=False).encode())
        for case in data["cases"]
    ]
    total_size = sum(sizes)
    half = 0
    acc = 0
    while half < len(sizes) and acc + sizes[half] <= total_size // 2:
        acc += sizes[half]
        half += 1
    parts = [
        (PATH, dict(data, cases=data["cases"][:half])),
        (PATH2, dict(data, cases=data["cases"][half:])),
    ]
    total = 0
    for path, part in parts:
        out = json.dumps(part, indent=1, ensure_ascii=False).encode() + b"\n"
        assert len(out) < 99_000_000, "a battery document stands over the host limit"
        tmp = path + ".growing"
        write_bytes(tmp, out)
        os.replace(tmp, path)
        with open(path, "rb") as fh:
            landed = fh.read()
        assert landed == out, "the landed battery differs from the computed one"
        total += len(out)
    print("extended; cases", len(data["cases"]), "split at", half, "total bytes", total)


if __name__ == "__main__":
    main()
