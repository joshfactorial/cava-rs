# Provenance & clean-room boundary

## What cava-rs is

`cava-rs` is a strict, test-driven Rust port of **CAVA** (Clinical Annotation of
VAriants), reimplemented bottom-up and verified differentially against the
Python reference on every layer.

## Baseline

- **Primary source / port baseline:** [`sicotteh/CAVA`](https://github.com/sicotteh/CAVA)
  at commit `c585af4a52150e0e5974fe8422b40c598963513d` (v2.0.0 line).
- **Secondary differential oracle:** [`RahmanTeam/CAVA`](https://github.com/RahmanTeam/CAVA)
  (original, last updated 2018) — used only to document behavioral drift over
  time, never as a source of ported code.

Both are MIT-licensed; see `NOTICE` for attribution and citation.

## Clean-room boundary (hard rule)

cava-rs is derived **exclusively from the public CAVA sources listed above.**
No code, test fixtures, or expected-value corpora from any non-public source
are used. Contributors must not introduce logic that did not originate from
those public sources.

## How faithfulness is enforced

Every ported function is checked case-by-case against the Python oracle via the
differential harness (epic P1). A layer is not considered done until it reaches
zero unexplained mismatches against sicotteh, and any divergence from the Rahman
oracle is recorded as data.