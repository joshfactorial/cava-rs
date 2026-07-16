# Differential test harness (epic P1)

The harness makes "strict port" *provable*: every ported function is diffed
case-by-case against the public CAVA reference, and any unexplained mismatch
fails the build. It lives in the `cava-diff` crate.

## Pipeline

```
case::generate(seed, count, transcripts)   deterministic seeded corpus over REAL transcripts
        │
        ├── subject (cava-rs)    subject::Subject  → Outcome::{Pending, Value}
        └── oracle(s) (CAVA)     oracle::Oracle    → id → Option<csn>
        │
   report::ParityReport          subject vs oracle; unexplained mismatch = fail
   report::DriftReport           sicotteh vs Rahman disagreement, recorded as data
   baseline::Baseline            machine-readable counts, emitted with --emit
```

- **Deterministic:** the same `--seed`/`--count`/corpus always produce the same
  cases (SplitMix64, no RNG crate), so a CI mismatch replays byte-for-byte and
  the committed baseline is reproducible.
- **Real corpus:** cases are built from real transcript DB lines
  (`crates/cava-diff/testdata/transcripts.tsv`, sampled from public sicotteh
  `cava_db`), not fabricated transcripts. Positions are 1-based genomic, swept
  across exon interiors, introns, boundaries, coding start/end, the UTRs, and
  just/far outside the transcript.
- **Honest pending state:** the real subject reports `Pending` until the P2
  coordinate core lands; parity runs surface `pending=N` rather than a fake pass.

## CLI

```sh
# Inspect the corpus:
cargo run -p cava-diff -- gen --seed 0 --count 20

# Diff against oracle(s); unavailable oracles are skipped, not failed:
cargo run -p cava-diff -- run --oracle both --emit baseline.json

# Self-test the plumbing with no external repo (built-in stub + fake oracle):
cargo run -p cava-diff -- run --subject stub --oracle fake --count 5000
```

`run` exits non-zero only on an **unexplained mismatch** on a compared case.
Flags: `--seed`, `--count`, `--oracle sicotteh|rahman|both|fake`,
`--subject core|stub`, `--transcripts PATH`, `--emit PATH` (baseline JSON),
`--emit-drift PATH` (full sicotteh-vs-Rahman divergence list as TSV).

## Oracles (external adapter processes)

Oracles are **not vendored** — the clean-room boundary means no oracle source
lives here. Each is driven through an adapter process over the TSV protocol; see
[`oracles/README.md`](../oracles/README.md).

| Oracle   | Role                      | Runtime  | Repo pin |
|----------|---------------------------|----------|----------|
| sicotteh | primary                   | Python 3 | `sicotteh/CAVA` @ `c585af4` (v2.0.14 line, 2025-12-17) |
| rahman   | secondary (drift)         | Python 2 | `RahmanTeam/CAVA` @ `113fbc2` (v1.2.3, 2017) |

Rahman is Python 2, so its adapter runs under a py2 interpreter (e.g. a conda
env). The two versions share the identical transcript-line format, so one corpus
feeds both.

## The recorded baseline

`crates/cava-diff/baseline/` holds the committed, deterministic baseline:

- `parity-baseline.json` — per-oracle parity counts + sicotteh-vs-Rahman drift
  counts (subject currently `pending` until P2).
- `drift-sicotteh-vs-rahman.tsv` — the full divergence list (2018→2025 drift),
  captured as data.

Regenerate with `scripts/regen-baseline.sh` (needs both oracle checkouts + a py2
interpreter for Rahman). CI's `baseline` job clones both oracles at the pinned
commits and re-runs, failing if the result drifts from the committed files.

## Next steps

1. **Implement the subject** — when P2's coordinate core is ported, replace the
   `TODO(P2)` in `subject::CoreSubject::annotate` with the real `cava_core` call.
   The same corpus then reports real matches/mismatches against sicotteh with no
   other harness change.
2. **Turn on the parity gate** — once the subject is live, the parity counts in
   the baseline become the real 0-mismatch target.
3. **Extend the corpus** — add variant-level cases (ref/alt, indels) by extending
   `CoordCase`/the protocol; the subject/oracle/report layers are agnostic.
