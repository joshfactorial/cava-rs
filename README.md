# cava-rs

A strict, test-driven Rust port of [CAVA](https://github.com/sicotteh/CAVA)
(Clinical Annotation of VAriants), built bottom-up and verified differentially
against the Python reference at every step.

> **Status: early scaffolding.** The workspace builds and CI is green, but the
> annotation pipeline is not yet implemented. Follow the
> [epics](https://github.com/joshfactorial/cava-rs/issues?q=label%3Aepic) for
> progress.

## Why

CAVA is a widely used clinical variant annotator, but its reference
implementations are hard to deploy (a compiled `pysam`/htslib stack pinned to an
old Python), carry no CI, and encode coordinates in a stringly-typed, error-prone
form. cava-rs aims to show what a modern rewrite buys:

- **Correctness** — a typed coordinate model and exhaustive matching that turn
  whole classes of latent bugs into compile errors, all locked down by
  differential tests against the Python reference.
- **Deployment** — a single statically linked binary (`x86_64-unknown-linux-musl`)
  with no interpreter, no htslib, and nothing to compile on the target.
- **Confidence** — real CI (build, `fmt`, `clippy`, tests, differential harness)
  from the first commit.

## Workspace layout

| Crate | Role |
|-------|------|
| `cava-core` | Pure CSN coordinate & annotation logic — no I/O |
| `cava-io` | FASTA / BGZF / tabix / VCF, pure-Rust via `noodles` (no htslib) |
| `cava-cli` | The `cava-rs` command-line binary |

## Build

```sh
cargo build --release
cargo test --all
# static binary:
cargo build --release --target x86_64-unknown-linux-musl -p cava-cli
```

## Roadmap

Work is organized as phase epics: P0 foundation & CI → P1 differential harness
→ P2 coordinate core → P3 annotation layers → P4 pure-Rust I/O → P5 CLI parity &
packaging → P6 launch. See the
[epic issues](https://github.com/joshfactorial/cava-rs/issues?q=label%3Aepic).

## Provenance & license

cava-rs is a clean-room port derived solely from the public MIT-licensed CAVA.
See [`PROVENANCE.md`](PROVENANCE.md) and [`NOTICE`](NOTICE).

Licensed under either of [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE) at your option. If you use cava-rs or CAVA in
published work, please cite Münz et al., *Genome Medicine* 7:76 (2015),
doi:10.1186/s13073-015-0195-6.
