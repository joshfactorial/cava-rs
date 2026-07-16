//! Differential test harness for cava-rs (epic P1).
//!
//! The harness generates a deterministic, seeded corpus of coordinate cases,
//! runs each case through the cava-rs subject-under-test and through one or more
//! external CAVA oracles, and reports parity (a merge gate) plus oracle-to-oracle
//! drift (data). It is the mechanism that makes "strict port" provable.
//!
//! Pipeline: [`case::generate`] → [`subject`] + [`oracle`] → [`report`].
//!
//! Clean-room note: oracles are external adapter processes; no oracle source or
//! private-fork data lives in this crate. See `docs/HARNESS.md`.

pub mod baseline;
pub mod case;
pub mod oracle;
pub mod prng;
pub mod report;
pub mod subject;
