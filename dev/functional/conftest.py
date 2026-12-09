"""Runs the original functional tests (tests/functional of thefuck) against local
shells instead of docker containers: `spawnu` starts the requested shell in a
pseudo-terminal with a fresh HOME and the implementation under test first on PATH.
"""
import os

import pexpect
import pytest


def pytest_configure(config):
    config.addinivalue_line("markers", "functional: mark test as functional")


@pytest.fixture
def TIMEOUT():
    return pexpect.TIMEOUT


@pytest.fixture
def spawnu(tmp_path):
    procs = []

    def spawn(_image, _dockerfile, command):
        home = tmp_path / 'home'
        (home / '.config' / 'fish').mkdir(parents=True, exist_ok=True)
        env = {
            'HOME': str(home),
            'PATH': '{}:{}'.format(os.environ['THEFUCK_BIN_DIR'], os.environ['PATH']),
            'TERM': 'xterm',
            'LANG': 'C.UTF-8',
            'USER': 'root',
        }
        proc = pexpect.spawn(command, env=env, cwd=str(home), encoding='utf-8',
                             timeout=float(os.environ.get('FUNCTIONAL_TIMEOUT', '10')),
                             dimensions=(24, 120))
        procs.append(proc)
        return proc

    yield spawn
    for proc in procs:
        proc.terminate(force=True)
