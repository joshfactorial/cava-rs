#!/usr/bin/env bash
# Regenerate the committed differential baseline from the two CAVA oracles.
#
# Requires local checkouts of both oracles and a Python 2 interpreter for Rahman
# (e.g. a conda env). Override paths via env vars:
#   CAVA_SICOTTEH_REPO   default ~/code/sicotteh-cava   (Python 3)
#   CAVA_RAHMAN_REPO     default ~/code/rahman-cava     (Python 2)
#   RAHMAN_PY            default python2                (e.g. .../envs/neat2/bin/python)
#   SEED (0), COUNT (5000)
#
# The seed/count MUST match what the committed baseline was generated with, or
# the diff in CI will (correctly) fail.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${CAVA_SICOTTEH_REPO:=$HOME/code/sicotteh-cava}"
: "${CAVA_RAHMAN_REPO:=$HOME/code/rahman-cava}"
: "${RAHMAN_PY:=python2}"
: "${SEED:=0}"
: "${COUNT:=5000}"

export CAVA_SICOTTEH_REPO CAVA_RAHMAN_REPO
export CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py"
export CAVA_RAHMAN_ADAPTER="$RAHMAN_PY oracles/rahman_adapter.py"

cargo run -q -p cava-diff -- run \
  --subject core --oracle both --seed "$SEED" --count "$COUNT" \
  --emit crates/cava-diff/baseline/parity-baseline.json \
  --emit-drift crates/cava-diff/baseline/drift-sicotteh-vs-rahman.tsv

echo "baseline regenerated (seed=$SEED count=$COUNT)"
