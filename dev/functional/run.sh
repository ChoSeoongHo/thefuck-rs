#!/bin/sh
# Runs the original functional tests (bash, zsh, fish, tcsh) against this port, and
# with IMPL=python against the original implementation for comparison.
# Run inside the dev image (dev/Dockerfile) with the repository mounted at /work:
#   docker run --rm -v "$PWD:/work" thefuck-rs-dev sh dev/functional/run.sh [pytest args]
set -e
PY=/ref/venv/bin/python
$PY -c 'import pexpect' 2>/dev/null || /ref/venv/bin/pip install -q pexpect
if [ "${IMPL:-rust}" = python ]; then
    export THEFUCK_BIN_DIR=/ref/venv/bin
else
    (cd /work && cargo build -q --bins)
    export THEFUCK_BIN_DIR="${CARGO_TARGET_DIR:-/work/target}/debug"
fi
SUITE=$(mktemp -d)
cp /work/dev/functional/conftest.py "$SUITE/"
cp /ref/thefuck/tests/functional/test_*.py "$SUITE/"
cd "$SUITE"
PYTHONPATH=/ref/thefuck $PY -m pytest -p no:cacheprovider -q -rA "$@"
