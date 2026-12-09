"""Extends the recorded test-suite commands with variants: no output (`None`),
empty output, a `sudo ` prefix, and every script of an app combined with every
output recorded for that app.

Usage: make_corpus.py RECORDED_JSONL CORPUS_JSONL
"""
import json
import sys
from collections import defaultdict


def app_of(script):
    parts = script.split()
    if parts[:1] == ['sudo'] and len(parts) > 1:
        return parts[1]
    return parts[0] if parts else ''


def main():
    with open(sys.argv[1], encoding='utf-8') as f:
        base = [json.loads(line) for line in f]
    seen, corpus = set(), []

    def add(script, output):
        if (script, output) not in seen:
            seen.add((script, output))
            corpus.append({'script': script, 'output': output})

    for entry in base:
        add(entry['script'], entry['output'])
    for entry in base:
        add(entry['script'], None)
        add(entry['script'], '')
        if not entry['script'].startswith('sudo '):
            add('sudo ' + entry['script'], entry['output'])
    by_app = defaultdict(list)
    for entry in base:
        by_app[app_of(entry['script'])].append(entry)
    for entries in by_app.values():
        outputs = list(dict.fromkeys(e['output'] for e in entries if e['output']))
        for script in dict.fromkeys(e['script'] for e in entries):
            for output in outputs:
                add(script, output)
    with open(sys.argv[2], 'w', encoding='utf-8', newline='\n') as f:
        for entry in corpus:
            f.write(json.dumps(entry, ensure_ascii=False) + '\n')
    print('corpus: %d commands' % len(corpus))


main()
