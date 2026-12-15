#!/usr/bin/env python3
"""Compares two dumps line by line and prints one JSON line of aggregates: lines compared, lines
that differ, and the differences counted by "<event class> <key path>". Never prints a value.

    conformance-compare.py <php.ndjson> <rust.ndjson>
    conformance-compare.py --summary <report.jsonl>   # sums the lines the first form printed
"""

import json
import sys
from collections import Counter


def label(dump):
    if not isinstance(dump, dict):
        return "<not an object>"
    if "error" in dump and len(dump) == 1:
        return "error:" + str(dump["error"])
    return str(dump.get("event"))


def differing_keys(php, rust, path=""):
    """The key paths whose values differ; class names only, never values."""
    if isinstance(php, dict) and isinstance(rust, dict):
        if list(php) != list(rust):
            return [path + "{keys}"]
        keys = []
        for key in php:
            keys.extend(differing_keys(php[key], rust[key], path + "." + key if path else key))
        return keys
    if isinstance(php, list) and isinstance(rust, list) and len(php) == len(rust):
        keys = []
        for php_item, rust_item in zip(php, rust):
            keys.extend(differing_keys(php_item, rust_item, path + "[]"))
        return sorted(set(keys))
    if json.dumps(php) == json.dumps(rust) and type(php) is type(rust):
        return [path + "{bytes}"]
    return [path or "<line>"]


def compare(php_path, rust_path):
    lines = differing = 0
    kinds = Counter()
    with open(php_path, "rb") as php_file, open(rust_path, "rb") as rust_file:
        while True:
            php_line = php_file.readline()
            rust_line = rust_file.readline()
            if not php_line and not rust_line:
                break
            lines += 1
            if php_line == rust_line:
                continue
            differing += 1
            if not php_line or not rust_line:
                kinds["<line count>"] += 1
                continue
            try:
                php, rust = json.loads(php_line), json.loads(rust_line)
            except ValueError:
                kinds["<invalid json>"] += 1
                continue
            php_label, rust_label = label(php), label(rust)
            if php_label != rust_label:
                kinds["php " + php_label + " / rust " + rust_label] += 1
                continue
            for key in differing_keys(php, rust):
                kinds[php_label + " " + key] += 1
    print(json.dumps({"lines": lines, "differing": differing, "kinds": kinds}))


def summary(report_path):
    lines = differing = files = 0
    kinds = Counter()
    with open(report_path) as report:
        for line in report:
            entry = json.loads(line)
            files += 1
            lines += entry["lines"]
            differing += entry["differing"]
            kinds.update(entry["kinds"])
    print(json.dumps({"files": files, "lines": lines, "differing": differing,
                      "kinds": dict(kinds.most_common())}, indent=2))
    sys.exit(1 if differing else 0)


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--summary":
        summary(sys.argv[2])
    elif len(sys.argv) == 3:
        compare(sys.argv[1], sys.argv[2])
    else:
        sys.exit(__doc__)
