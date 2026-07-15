# Oracle adapters

The differential harness (`cava-diff`, epic P1) diffs cava-rs against reference
CAVA implementations. Those references are driven through **adapter processes**
so that no oracle source lives in this repo (clean-room boundary — see
`PROVENANCE.md`).

## Files

- `adapter_template.py` — copy this to build a real adapter; fill in the one
  `annotate()` TODO that bridges to the target CAVA.
- `selftest_adapter.py` — **not a real oracle.** Implements the harness's
  arbitrary `reference_stub` so the subprocess protocol can be exercised in CI
  without any external repo. Do not treat its output as CAVA behavior.

Real adapters (e.g. `sicotteh_adapter.py`, `rahman_adapter.py`) are yours to add
and are intentionally not committed until they exist.

## TSV line protocol

One request per line on **stdin**:

```
id <TAB> strand <TAB> exons <TAB> cds <TAB> pos
```

- `strand` — `+` or `-`
- `exons` — comma-separated half-open 0-based `start:end` pairs, ascending
- `cds` — half-open 0-based `start:end`
- `pos` — integer 0-based genomic position to annotate

One response per line on **stdout**:

```
id <TAB> csn
```

- `csn` — the CSN string the oracle produced; **empty** means "no annotation"
  (e.g. a position the oracle treats as outside the transcript).

Emit exactly one response per request. Order is irrelevant (the harness matches
on `id`). Read until EOF; keep the process alive for the whole batch.

## Wiring an adapter

```sh
CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py" \
CAVA_RAHMAN_ADAPTER="python3 oracles/rahman_adapter.py" \
    cargo run -p cava-diff -- run --oracle both --count 20000
```

The command string is split on whitespace, so plain `interpreter script args`
forms work; avoid arguments that themselves contain spaces.
