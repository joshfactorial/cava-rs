# Differential test harness (epic P1)

The harness is how "strict port" is made *provable*: every ported function is
diffed case-by-case against the public CAVA reference, and any unexplained
mismatch fails the build. It lives in the `cava-diff` crate.

## Pipeline

```
case::generate(seed, count)      deterministic seeded corpus of coordinate cases
        │
        ├── subject (cava-rs)    subject::Subject  → Outcome::{Pending, Value}
        └── oracle(s) (CAVA)     oracle::Oracle    → id → Option<csn>
        │
   report::ParityReport          per-oracle parity; unexplained mismatch = fail
   report::DriftReport           sicotteh vs Rahman disagreement, recorded as data
```

- **Deterministic:** the same `--seed` always produces the same corpus, so a CI
  mismatch replays byte-for-byte locally (SplitMix64, no RNG crate).
- **Minimal repro:** every mismatch prints the offending case as a TSV line.
- **Honest pending state:** until the P2 coordinate core lands, the real subject
  reports `Pending` and parity runs report `pending=N` rather than faking a pass.

## CLI

```sh
# Inspect the generated corpus:
cargo run -p cava-diff -- gen --seed 0 --count 20

# Run parity against oracle(s) (unavailable oracles are skipped, not failed):
cargo run -p cava-diff -- run --oracle both --count 20000

# Self-test the plumbing with no external repo (built-in stub + fake oracle):
cargo run -p cava-diff -- run --subject stub --oracle fake --count 5000
```

`run` exits non-zero only on an **unexplained mismatch** on a compared case.
Pending cases and unavailable oracles never fail the build.

## Oracles (external adapter processes)

Oracles are **not vendored** — the clean-room boundary means no oracle source or
private-fork data lives in this repo. Instead the harness drives each reference
through an adapter process configured by an environment variable:

| Oracle   | Role                         | Env var                 |
|----------|------------------------------|-------------------------|
| sicotteh | primary (CAVA v2.0.0)        | `CAVA_SICOTTEH_ADAPTER` |
| rahman   | secondary drift (CAVA 2018)  | `CAVA_RAHMAN_ADAPTER`   |

The variable holds a command line (whitespace-split), e.g.
`CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py"`. See
[`oracles/README.md`](../oracles/README.md) for the TSV protocol and how to
write an adapter.

## What to do next (open work in P1/P2)

1. **Write the oracle adapters** — copy `oracles/adapter_template.py`, bridge it
   to sicotteh v2.0.0 (and Rahman 2018), and confirm
   `run --oracle both` produces results.
2. **Implement the subject** — when the P2 coordinate core is ported, replace the
   `TODO(P2)` in `subject::CoreSubject::annotate` with the real `cava_core` call.
   The same corpus then starts reporting real matches/mismatches with no other
   harness change.
3. **Turn on the real CI gate** — swap the self-test steps in `.github/workflows/ci.yml`
   (`differential` job) for the real `run --oracle both`, and record baseline
   parity counts.

## Extending the corpus

`case::generate` currently sweeps transcript geometry and position classes
(in-exon, intron, boundary, just-outside, far-outside). To add variant-level
cases (ref/alt substitutions, indels), add fields to `CoordCase`, extend
`to_tsv`/the adapter protocol, and add a generator arm — the subject/oracle/report
layers are agnostic to what a case contains.
