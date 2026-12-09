"""Evaluates every original rule on every corpus command (Python side of the differential check).

Usage: rules_py.py CORPUS_JSONL [RULE,...]
Output lines: `rule\tMETA\tjson` and, for each non-false match, `rule\tindex\tmatch\tnew_command`.
"""
import json
import os
import sys

from thefuck.types import Command
from thefuck.conf import load_source
import thefuck.rules

RULES_DIR = os.path.dirname(thefuck.rules.__file__)


def exc_value(e):
    return ['EXC', type(e).__name__, '{}: {}'.format(type(e).__name__, e)]


def normalize(result):
    if isinstance(result, str):
        return ['S', result]
    if isinstance(result, (list, tuple)):
        return ['L', list(result)]
    if result is False:
        return ['S', 'False']
    return ['O', repr(result)]


def main():
    corpus = [json.loads(l) for l in open(sys.argv[1], encoding='utf-8')]
    only = sys.argv[2].split(',') if len(sys.argv) > 2 and sys.argv[2] else None
    out = sys.stdout
    names = sorted(f[:-3] for f in os.listdir(RULES_DIR) if f.endswith('.py') and f != '__init__.py')
    for name in names:
        if only and name not in only:
            continue
        module = load_source(name, os.path.join(RULES_DIR, name + '.py'))
        requires_output = getattr(module, 'requires_output', True)
        try:
            enabled = bool(getattr(module, 'enabled_by_default', True))
        except Exception as e:
            enabled = exc_value(e)
        meta = {'enabled': enabled, 'priority': getattr(module, 'priority', 1000),
                'requires_output': requires_output,
                'side_effect': getattr(module, 'side_effect', None) is not None}
        out.write('{}\tMETA\t{}\n'.format(name, json.dumps(meta, separators=(',', ':'), ensure_ascii=False)))
        for i, entry in enumerate(corpus):
            if entry['output'] is None and requires_output:
                continue
            command = Command(entry['script'], entry['output'])
            try:
                m = bool(module.match(command))
            except Exception as e:
                m = exc_value(e)
            g = None
            if m is True:
                try:
                    g = normalize(module.get_new_command(command))
                except Exception as e:
                    g = exc_value(e)
            if m is not False:
                out.write('{}\t{}\t{}\t{}\n'.format(
                    name, i, json.dumps(m, separators=(',', ':'), ensure_ascii=False),
                    json.dumps(g, separators=(',', ':'), ensure_ascii=False)))


main()
