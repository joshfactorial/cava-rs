//! The subject-under-test: the cava-rs implementation being diffed against the
//! oracles.
//!
//! The real subject ([`CoreSubject`]) bridges to `cava_core`'s coordinate
//! transform. That transform is ported in **P2**, so today it reports
//! [`Outcome::Pending`] — the harness runs end to end and counts those cases as
//! pending rather than fabricating a pass. When P2 lands, wire the marked TODO
//! below to the real `cava_core` entry point and the same corpus starts
//! reporting real matches/mismatches with no other harness change.

use crate::case::CoordCase;

/// What the subject produced for a case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The subject layer is not implemented yet (the ported function it needs
    /// does not exist in `cava_core` at this phase).
    Pending,
    /// The subject produced a value (`None` = no annotation).
    Value(Option<String>),
}

/// A cava-rs implementation under test.
pub trait Subject {
    fn label(&self) -> &str;
    fn annotate(&self, case: &CoordCase) -> Outcome;
}

/// The real subject: cava-rs's own coordinate core.
#[derive(Debug, Default, Clone)]
pub struct CoreSubject;

impl Subject for CoreSubject {
    fn label(&self) -> &str {
        "cava-core"
    }

    fn annotate(&self, _case: &CoordCase) -> Outcome {
        // TODO(P2): replace with the real call once the coordinate core is
        // ported, e.g.:
        //
        //     let features = cava_diff::case::parse_features(&_case.transcript_line);
        //     let csn = cava_core::transform_to_csn(features, _case.pos);
        //     Outcome::Value(csn.map(|c| c.to_string()))
        //
        // Until then, report Pending so parity runs are honest.
        Outcome::Pending
    }
}

/// A deterministic stub subject that agrees with [`crate::oracle::FakeOracle`]
/// by construction. Used only to self-test the harness pipeline (never a real
/// parity check).
#[derive(Debug, Default, Clone)]
pub struct StubSubject;

impl Subject for StubSubject {
    fn label(&self) -> &str {
        "stub"
    }

    fn annotate(&self, case: &CoordCase) -> Outcome {
        Outcome::Value(reference_stub(case))
    }
}

/// Shared reference used by both the stub subject and the fake oracle so a
/// `stub`/`fake` self-test yields all matches. This is deliberately *not* a CSN
/// implementation — it is an arbitrary deterministic function whose only job is
/// to exercise the comparison and report code paths. It must stay in lockstep
/// with `oracles/selftest_adapter.py`.
pub fn reference_stub(case: &CoordCase) -> Option<String> {
    let f = crate::case::parse_features(&case.transcript_line)?;
    // 1-based transcript span is `[tstart+1, tend]`.
    if case.pos < f.tstart + 1 || case.pos > f.tend {
        None
    } else {
        Some(format!("stub:{}", case.pos - f.tstart))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_subject_is_pending_until_p2() {
        let case = &crate::case::generate(1, 1, &crate::case::test_corpus())[0];
        assert_eq!(CoreSubject.annotate(case), Outcome::Pending);
    }

    #[test]
    fn stub_matches_reference() {
        for case in crate::case::generate(2, 300, &crate::case::test_corpus()) {
            assert_eq!(
                StubSubject.annotate(&case),
                Outcome::Value(reference_stub(&case))
            );
        }
    }
}
