# Contributing to cava-rs

Thanks for your interest. A few ground rules keep this project honest.

## Principles

- **Strict, bottom-up port.** Port from the public
  [sicotteh/CAVA](https://github.com/sicotteh/CAVA) baseline (see
  `PROVENANCE.md`). Don't port a layer until the layers beneath it are done and
  green.
- **Full testing every step.** Every ported function is verified case-by-case
  against the Python oracle via the differential harness (epic P1). A change
  that touches ported logic must keep parity at zero unexplained mismatches.
- **Clean-room boundary.** cava-rs is derived solely from public CAVA. Do not
  contribute any logic, tests, or expected-value data from any non-public
  source.

## Before you open a PR

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all --all-features
```

CI runs the same checks plus a static `x86_64-unknown-linux-musl` build. All
must pass.

## Scope

Work is tracked as phase epics (`P0`–`P6`); see the
[epic issues](https://github.com/joshfactorial/cava-rs/issues?q=label%3Aepic).
Please reference the relevant epic in your PR.