# Oracle adapters

The differential harness (`cava-diff`, epic P1) diffs cava-rs against reference
CAVA implementations. Those references are driven through **adapter processes**
so that no oracle source lives in this repo (clean-room boundary — see
`PROVENANCE.md`).

## Files

- `sicotteh_adapter.py` — primary oracle (sicotteh/CAVA, **Python 3**). Bridges
  to `cava.utils.csn.transformToCSNCoordinate` (3-tuple `(x,y,nout)`).
- `rahman_adapter.py` — secondary/drift oracle (RahmanTeam/CAVA, **Python 2**).
  Bridges to `cava_.csn.transformToCSNCoordinate` (2-tuple `(x,y)`).
- `selftest_adapter.py` — **not a real oracle.** Mirrors the harness's arbitrary
  `reference_stub` so the subprocess protocol can be exercised in CI without any
  external repo.
- `adapter_template.py` — starting point for a new adapter.

The adapters import only Python stdlib (no pysam/numpy), so they need only a
checkout of the target CAVA on `sys.path` (set via `CAVA_SICOTTEH_REPO` /
`CAVA_RAHMAN_REPO`).

## TSV line protocol

One request per line on **stdin**:

```
id <TAB> pos <TAB> <transcript line>
```

- `pos` — 1-based genomic position to annotate
- `transcript line` — a CAVA transcript DB line; it contains its own tabs, so an
  adapter recovers it by rejoining columns `2..`

One response per line on **stdout**: `id <TAB> csn` (empty `csn` = no annotation).

## Running

```sh
# primary only
CAVA_SICOTTEH_REPO=~/code/sicotteh-cava \
CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py" \
    cargo run -p cava-diff -- run --oracle sicotteh

# both, for the sicotteh-vs-Rahman drift baseline (Rahman needs a Python 2 env)
CAVA_SICOTTEH_REPO=~/code/sicotteh-cava \
CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py" \
CAVA_RAHMAN_REPO=~/code/rahman-cava \
CAVA_RAHMAN_ADAPTER="/path/to/py2/bin/python oracles/rahman_adapter.py" \
    cargo run -p cava-diff -- run --oracle both \
      --emit crates/cava-diff/baseline/parity-baseline.json \
      --emit-drift crates/cava-diff/baseline/drift-sicotteh-vs-rahman.tsv
```

The adapter command string is split on whitespace, so `interpreter script`
forms (including `conda run -n env python script`) work; avoid arguments that
themselves contain spaces. To regenerate the committed baseline, use
`scripts/regen-baseline.sh`.
