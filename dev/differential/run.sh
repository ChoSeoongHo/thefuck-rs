#!/bin/sh
# Differential check of the bundled rules against the original Python thefuck.
# Run inside the dev image (dev/Dockerfile) with the repository mounted at /work:
#   docker run --rm -v "$PWD:/work" thefuck-rs-dev sh dev/differential/run.sh [RULE,...]
# Set SETUP=git to evaluate inside a git repository with branches and files.
set -e
HERE=/work/dev/differential
OUT=${OUT:-/tmp/differential}
PY=/ref/venv/bin/python
mkdir -p "$OUT" /tmp/cache /tmp/config
(cd /ref/thefuck && CORPUS_OUT="$OUT/recorded.jsonl" PYTHONPATH="$HERE" \
    $PY -m pytest -q -p record_cmds tests --ignore=tests/functional >/dev/null)
$PY "$HERE/make_corpus.py" "$OUT/recorded.jsonl" "$OUT/corpus.jsonl"
(cd /work && cargo build -q --release --example differential)

WORKDIR=$(mktemp -d)
cd "$WORKDIR"
if [ "$SETUP" = git ]; then
    git init -q -b master && git config user.email dev@example.invalid && git config user.name dev
    echo hi > README.md && mkdir -p src && touch src/main.py notes.txt && git add -A && git commit -qm init
    git branch develop && git branch feature/test && echo change >> README.md
fi
export TF_SHELL=bash XDG_CACHE_HOME=/tmp/cache XDG_CONFIG_HOME=/tmp/config PYTHONHASHSEED=0
$PY "$HERE/rules_py.py" "$OUT/corpus.jsonl" "$1" > "$OUT/py.out" 2>/dev/null
"${CARGO_TARGET_DIR:-/work/target}/release/examples/differential" "$OUT/corpus.jsonl" "$1" > "$OUT/rs.out" 2>/dev/null
$PY "$HERE/compare.py" "$OUT/py.out" "$OUT/rs.out" "$OUT/corpus.jsonl" "${EXAMPLES:-3}"
