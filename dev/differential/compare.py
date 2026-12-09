"""Compares rules_py.py and `examples/differential.rs` outputs.

Usage: compare.py PY_OUT RS_OUT CORPUS [EXAMPLES_PER_RULE]
Exits with status 1 when a rule's metadata, match result or corrected
command differs. Exceptions compare by occurrence; differing exception
types/messages are listed separately for review.
"""
import json
import sys
from collections import defaultdict

NOT_MATCHED = (False, None)


def load(path):
    meta, results = {}, {}
    with open(path, encoding='utf-8') as f:
        for line in f:
            parts = line.rstrip('\n').split('\t')
            if parts[1] == 'META':
                meta[parts[0]] = json.loads(parts[2])
            else:
                results[(parts[0], int(parts[1]))] = (json.loads(parts[2]), json.loads(parts[3]))
    return meta, results


def without_exception_details(value):
    if isinstance(value, list) and value and value[0] == 'EXC':
        return 'EXC'
    return value


def main():
    py_out, rs_out, corpus_path = sys.argv[1:4]
    examples = int(sys.argv[4]) if len(sys.argv) > 4 else 3
    with open(corpus_path, encoding='utf-8') as f:
        corpus = [json.loads(line) for line in f]
    py_meta, py_results = load(py_out)
    rs_meta, rs_results = load(rs_out)

    diffs = defaultdict(list)
    exception_details = defaultdict(list)
    for rule in sorted(rs_meta):
        if py_meta.get(rule) != rs_meta[rule]:
            diffs[rule].append(('META', py_meta.get(rule), rs_meta[rule]))
    for key in sorted(set(py_results) | set(rs_results)):
        if key[0] not in rs_meta:
            continue
        py = py_results.get(key, NOT_MATCHED)
        rs = rs_results.get(key, NOT_MATCHED)
        if tuple(map(without_exception_details, py)) != tuple(map(without_exception_details, rs)):
            diffs[key[0]].append((corpus[key[1]], py, rs))
        elif py != rs:
            exception_details[key[0]].append((corpus[key[1]], py, rs))

    print('rules: %d, commands: %d, python matches: %d, rust matches: %d'
          % (len(rs_meta), len(corpus), len(py_results), len(rs_results)))
    print('MISMATCHES: %d in %d rules' % (sum(map(len, diffs.values())), len(diffs)))
    for rule, items in sorted(diffs.items()):
        print('== %s (%d)' % (rule, len(items)))
        for item in items[:examples]:
            print('   ', json.dumps(item, ensure_ascii=False)[:800])
    print('EXCEPTION DETAIL DIFFERENCES: %d in %d rules'
          % (sum(map(len, exception_details.values())), len(exception_details)))
    for rule, items in sorted(exception_details.items()):
        print('== %s (%d)' % (rule, len(items)))
        for item in items[:examples]:
            print('   ', json.dumps(item, ensure_ascii=False)[:500])
    sys.exit(1 if diffs else 0)


main()
