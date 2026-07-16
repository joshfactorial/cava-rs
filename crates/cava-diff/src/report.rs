//! Comparison and reporting: turn subject + oracle outputs into a parity report
//! (pass/fail gate) and a drift report (data, never a failure).

use crate::case::CoordCase;
use crate::oracle::OracleResults;
use crate::subject::{Outcome, Subject};
use std::fmt::Write as _;

/// A single case where the subject and oracle disagreed. The `case` TSV is the
/// minimal repro: re-running with the same seed reproduces it exactly.
#[derive(Debug, Clone)]
pub struct MismatchRecord {
    pub case: String,
    pub subject: Option<String>,
    pub oracle: Option<String>,
}

/// Parity of the subject against one oracle over a corpus.
#[derive(Debug, Clone)]
pub struct ParityReport {
    pub oracle: String,
    pub subject: String,
    pub total: usize,
    pub matched: usize,
    pub mismatched: usize,
    /// Cases the subject cannot yet answer (subject layer pending).
    pub pending: usize,
    pub mismatches: Vec<MismatchRecord>,
}

impl ParityReport {
    /// Compare a subject against precomputed oracle results over `cases`.
    pub fn build(
        subject: &dyn Subject,
        oracle_label: &str,
        cases: &[CoordCase],
        oracle: &OracleResults,
    ) -> Self {
        let mut report = ParityReport {
            oracle: oracle_label.to_string(),
            subject: subject.label().to_string(),
            total: cases.len(),
            matched: 0,
            mismatched: 0,
            pending: 0,
            mismatches: Vec::new(),
        };

        for case in cases {
            match subject.annotate(case) {
                Outcome::Pending => report.pending += 1,
                Outcome::Value(subject_val) => {
                    let oracle_val = oracle.get(&case.id).cloned().flatten();
                    if subject_val == oracle_val {
                        report.matched += 1;
                    } else {
                        report.mismatched += 1;
                        report.mismatches.push(MismatchRecord {
                            case: case.to_tsv(),
                            subject: subject_val,
                            oracle: oracle_val,
                        });
                    }
                }
            }
        }
        report
    }

    /// The merge gate: any mismatch on an actually-compared case fails CI.
    /// Pending cases (subject not yet implemented) never fail.
    pub fn has_unexplained_mismatch(&self) -> bool {
        self.mismatched > 0
    }

    /// Human-readable summary. `max_examples` caps the printed mismatch list;
    /// the full count is always reported so truncation is never silent.
    pub fn render(&self, max_examples: usize) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "parity: subject={} vs oracle={}",
            self.subject, self.oracle
        );
        let _ = writeln!(
            out,
            "  total={} matched={} mismatched={} pending={}",
            self.total, self.matched, self.mismatched, self.pending
        );
        if self.pending == self.total && self.total > 0 {
            let _ = writeln!(
                out,
                "  (subject layer pending — no cases compared; implement the subject to activate parity)"
            );
        }
        if !self.mismatches.is_empty() {
            let shown = self.mismatches.len().min(max_examples);
            let _ = writeln!(out, "  first {shown} mismatch(es):");
            for m in self.mismatches.iter().take(max_examples) {
                let _ = writeln!(
                    out,
                    "    case[{}] subject={:?} oracle={:?}",
                    m.case, m.subject, m.oracle
                );
            }
            if self.mismatches.len() > max_examples {
                let _ = writeln!(
                    out,
                    "    ... and {} more (re-run the same seed to reproduce)",
                    self.mismatches.len() - max_examples
                );
            }
        }
        out
    }
}

/// A case where two oracles disagree — captured as data on 2018→2025 behavioral
/// drift, never a build failure.
#[derive(Debug, Clone)]
pub struct DriftRecord {
    pub case: String,
    pub primary: Option<String>,
    pub secondary: Option<String>,
}

/// Drift between a primary and secondary oracle over the same corpus.
#[derive(Debug, Clone)]
pub struct DriftReport {
    pub primary: String,
    pub secondary: String,
    pub total: usize,
    pub agreed: usize,
    pub diverged: Vec<DriftRecord>,
}

impl DriftReport {
    pub fn build(
        primary_label: &str,
        secondary_label: &str,
        cases: &[CoordCase],
        primary: &OracleResults,
        secondary: &OracleResults,
    ) -> Self {
        let mut report = DriftReport {
            primary: primary_label.to_string(),
            secondary: secondary_label.to_string(),
            total: cases.len(),
            agreed: 0,
            diverged: Vec::new(),
        };
        for case in cases {
            let p = primary.get(&case.id).cloned().flatten();
            let s = secondary.get(&case.id).cloned().flatten();
            if p == s {
                report.agreed += 1;
            } else {
                report.diverged.push(DriftRecord {
                    case: case.to_tsv(),
                    primary: p,
                    secondary: s,
                });
            }
        }
        report
    }

    pub fn render(&self, max_examples: usize) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "drift: {} vs {} — agreed={} diverged={} (recorded as data, not a failure)",
            self.primary,
            self.secondary,
            self.agreed,
            self.diverged.len()
        );
        for d in self.diverged.iter().take(max_examples) {
            let _ = writeln!(
                out,
                "    case[{}] {}={:?} {}={:?}",
                d.case, self.primary, d.primary, self.secondary, d.secondary
            );
        }
        if self.diverged.len() > max_examples {
            let _ = writeln!(
                out,
                "    ... and {} more",
                self.diverged.len() - max_examples
            );
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{FakeOracle, Oracle};
    use crate::subject::{StubSubject, Subject};

    #[test]
    fn stub_vs_fake_is_all_matches() {
        let cases = crate::case::generate(10, 500, &crate::case::test_corpus());
        let oracle = FakeOracle.annotate_batch(&cases).unwrap();
        let report = ParityReport::build(&StubSubject, "fake", &cases, &oracle);
        assert_eq!(report.matched, cases.len());
        assert_eq!(report.mismatched, 0);
        assert_eq!(report.pending, 0);
        assert!(!report.has_unexplained_mismatch());
    }

    #[test]
    fn detects_a_planted_mismatch() {
        // A subject that flips one case's answer must be caught.
        struct WrongOnId0;
        impl Subject for WrongOnId0 {
            fn label(&self) -> &str {
                "wrong"
            }
            fn annotate(&self, case: &CoordCase) -> Outcome {
                if case.id == 0 {
                    Outcome::Value(Some("WRONG".into()))
                } else {
                    Outcome::Value(crate::subject::reference_stub(case))
                }
            }
        }
        let cases = crate::case::generate(11, 100, &crate::case::test_corpus());
        let oracle = FakeOracle.annotate_batch(&cases).unwrap();
        let report = ParityReport::build(&WrongOnId0, "fake", &cases, &oracle);
        assert_eq!(report.mismatched, 1);
        assert!(report.has_unexplained_mismatch());
        assert_eq!(report.mismatches[0].subject, Some("WRONG".into()));
    }

    #[test]
    fn pending_subject_never_fails() {
        let cases = crate::case::generate(12, 50, &crate::case::test_corpus());
        let oracle = FakeOracle.annotate_batch(&cases).unwrap();
        let report = ParityReport::build(&crate::subject::CoreSubject, "fake", &cases, &oracle);
        assert_eq!(report.pending, cases.len());
        assert!(!report.has_unexplained_mismatch());
    }
}
