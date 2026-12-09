"""pytest plugin: records every Command(script, output) built by the original test suite."""
import json
import os

from thefuck import types

_orig_init = types.Command.__init__
_seen = set()
_corpus = []


def _recording_init(self, script, output):
    _orig_init(self, script, output)
    if isinstance(script, str) and (output is None or isinstance(output, str)):
        key = (script, output)
        if key not in _seen:
            _seen.add(key)
            _corpus.append({'script': script, 'output': output})


types.Command.__init__ = _recording_init


def pytest_sessionfinish(session, exitstatus):
    with open(os.environ['CORPUS_OUT'], 'w', encoding='utf-8') as f:
        for entry in _corpus:
            f.write(json.dumps(entry, ensure_ascii=False) + '\n')
