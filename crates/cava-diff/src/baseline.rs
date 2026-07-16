//! Machine-readable baseline record.
//!
//! A baseline captures the parity counts (and oracle-to-oracle drift) for one
//! harness run in a stable, deterministic JSON shape. It is what the CI
//! `differential` job records on every run: a committed reference baseline is
//! regenerated and diffed to catch regressions, and the current run's baseline
//! is uploaded as an artifact.
//!
//! Serialization is hand-rolled (the workspace is dependency-free) with fixed
//! field order, so the same inputs produce byte-identical output — a committed
//! baseline can be verified by regeneration.

use std::fmt::Write as _;

/// Per-oracle outcome in a baseline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OracleStatus {
    /// The oracle's adapter was not configured, so nothing was compared.
    Unavailable,
    /// The subject was compared against the oracle.
    Compared {
        total: usize,
        matched: usize,
        mismatched: usize,
        pending: usize,
    },
}

/// One oracle's line in the baseline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleBaseline {
    pub label: String,
    pub status: OracleStatus,
}

/// Oracle-to-oracle drift counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftBaseline {
    pub primary: String,
    pub secondary: String,
    pub total: usize,
    pub agreed: usize,
    pub diverged: usize,
}

/// A full baseline record for one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Baseline {
    pub seed: u64,
    pub count: usize,
    pub subject: String,
    pub oracle_arg: String,
    pub oracles: Vec<OracleBaseline>,
    pub drift: Option<DriftBaseline>,
}

impl Baseline {
    /// Render as canonical, pretty-printed JSON (trailing newline included).
    pub fn to_json(&self) -> String {
        let mut o = String::new();
        let _ = writeln!(o, "{{");
        let _ = writeln!(o, "  \"seed\": {},", self.seed);
        let _ = writeln!(o, "  \"count\": {},", self.count);
        let _ = writeln!(o, "  \"subject\": \"{}\",", esc(&self.subject));
        let _ = writeln!(o, "  \"oracle_arg\": \"{}\",", esc(&self.oracle_arg));
        if self.oracles.is_empty() {
            let _ = writeln!(o, "  \"oracles\": [],");
        } else {
            let _ = writeln!(o, "  \"oracles\": [");
            for (i, ob) in self.oracles.iter().enumerate() {
                let comma = if i + 1 < self.oracles.len() { "," } else { "" };
                match &ob.status {
                    OracleStatus::Unavailable => {
                        let _ = writeln!(
                            o,
                            "    {{ \"label\": \"{}\", \"status\": \"unavailable\" }}{comma}",
                            esc(&ob.label)
                        );
                    }
                    OracleStatus::Compared {
                        total,
                        matched,
                        mismatched,
                        pending,
                    } => {
                        let _ = writeln!(
                            o,
                            "    {{ \"label\": \"{}\", \"status\": \"compared\", \"total\": {total}, \"matched\": {matched}, \"mismatched\": {mismatched}, \"pending\": {pending} }}{comma}",
                            esc(&ob.label)
                        );
                    }
                }
            }
            let _ = writeln!(o, "  ],");
        }
        match &self.drift {
            None => {
                let _ = writeln!(o, "  \"drift\": null");
            }
            Some(d) => {
                let _ = writeln!(
                    o,
                    "  \"drift\": {{ \"primary\": \"{}\", \"secondary\": \"{}\", \"total\": {}, \"agreed\": {}, \"diverged\": {} }}",
                    esc(&d.primary),
                    esc(&d.secondary),
                    d.total,
                    d.agreed,
                    d.diverged
                );
            }
        }
        let _ = writeln!(o, "}}");
        o
    }
}

/// Minimal JSON string escaping for the small set of values we emit.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_is_deterministic_and_shaped() {
        let b = Baseline {
            seed: 0,
            count: 3,
            subject: "stub".into(),
            oracle_arg: "fake".into(),
            oracles: vec![OracleBaseline {
                label: "fake".into(),
                status: OracleStatus::Compared {
                    total: 3,
                    matched: 3,
                    mismatched: 0,
                    pending: 0,
                },
            }],
            drift: None,
        };
        let a = b.to_json();
        assert_eq!(a, b.to_json());
        assert!(a.contains("\"matched\": 3"));
        assert!(a.ends_with("}\n"));
    }

    #[test]
    fn unavailable_oracle_renders() {
        let b = Baseline {
            seed: 1,
            count: 10,
            subject: "core".into(),
            oracle_arg: "both".into(),
            oracles: vec![OracleBaseline {
                label: "sicotteh".into(),
                status: OracleStatus::Unavailable,
            }],
            drift: None,
        };
        assert!(b.to_json().contains("\"status\": \"unavailable\""));
    }
}
