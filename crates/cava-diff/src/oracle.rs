//! Oracles: reference implementations the Rust port is diffed against.
//!
//! The primary oracle is sicotteh/CAVA v2.0.0; the secondary is
//! RahmanTeam/CAVA (2018), used to capture behavioral drift. Neither is vendored
//! here — each is driven through an external adapter process that speaks the TSV
//! line protocol (see `docs/HARNESS.md`). This keeps the clean-room boundary
//! intact: the harness never contains oracle source, only talks to it.

use crate::case::CoordCase;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// Map from case id to the oracle's CSN string (`None` = no annotation, e.g. a
/// position the oracle treats as outside the transcript).
pub type OracleResults = HashMap<u64, Option<String>>;

/// A reference implementation that can annotate a batch of cases.
pub trait Oracle {
    /// Short human label used in reports (e.g. `sicotteh`, `rahman`).
    fn label(&self) -> &str;
    /// Annotate every case, returning a result keyed by case id.
    fn annotate_batch(&self, cases: &[CoordCase]) -> io::Result<OracleResults>;
}

/// An oracle driven by an external adapter process over the TSV line protocol.
///
/// The harness writes one `CoordCase` TSV line per case to the child's stdin and
/// reads one `id<TAB>csn` line per case from its stdout (empty `csn` = `None`).
#[derive(Debug, Clone)]
pub struct ProcessOracle {
    label: String,
    program: Vec<String>,
}

impl ProcessOracle {
    /// Build from an explicit program and arguments.
    pub fn new(label: impl Into<String>, program: Vec<String>) -> Self {
        Self {
            label: label.into(),
            program,
        }
    }

    /// Build from an environment variable holding the adapter command line,
    /// e.g. `CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py"`.
    /// Returns `None` (oracle unavailable) when the variable is unset or empty.
    pub fn from_env(label: impl Into<String>, var: &str) -> Option<Self> {
        let cmd = std::env::var(var).ok()?;
        let program: Vec<String> = cmd.split_whitespace().map(str::to_string).collect();
        if program.is_empty() {
            None
        } else {
            Some(Self::new(label, program))
        }
    }
}

impl Oracle for ProcessOracle {
    fn label(&self) -> &str {
        &self.label
    }

    fn annotate_batch(&self, cases: &[CoordCase]) -> io::Result<OracleResults> {
        let mut child = Command::new(&self.program[0])
            .args(&self.program[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;

        // Feed stdin from a separate thread so a large request can't deadlock
        // against a child that starts writing stdout before we finish writing.
        let mut stdin = child.stdin.take().expect("piped stdin");
        let lines: Vec<String> = cases.iter().map(CoordCase::to_tsv).collect();
        let writer = std::thread::spawn(move || -> io::Result<()> {
            for line in &lines {
                writeln!(stdin, "{line}")?;
            }
            Ok(())
        });

        let stdout = child.stdout.take().expect("piped stdout");
        let mut results = OracleResults::new();
        for line in BufReader::new(stdout).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let (id, csn) = parse_response(&line).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("adapter '{}' produced malformed line: {line:?}", self.label),
                )
            })?;
            results.insert(id, csn);
        }

        writer
            .join()
            .map_err(|_| io::Error::other("adapter stdin writer panicked"))??;
        let status = child.wait()?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "adapter '{}' exited with {status}",
                self.label
            )));
        }
        Ok(results)
    }
}

/// Parse one `id<TAB>csn` response line. Empty `csn` maps to `None`.
fn parse_response(line: &str) -> Option<(u64, Option<String>)> {
    let mut parts = line.splitn(2, '\t');
    let id: u64 = parts.next()?.trim().parse().ok()?;
    let csn = parts.next().unwrap_or("");
    let csn = if csn.is_empty() {
        None
    } else {
        Some(csn.to_string())
    };
    Some((id, csn))
}

/// A built-in deterministic oracle used to self-test the harness pipeline
/// without any external repo. It agrees with [`crate::subject::StubSubject`] by
/// construction, so a `stub`/`fake` run reports all matches — proving the
/// generate → annotate → compare → report plumbing end to end.
#[derive(Debug, Default, Clone)]
pub struct FakeOracle;

impl Oracle for FakeOracle {
    fn label(&self) -> &str {
        "fake"
    }

    fn annotate_batch(&self, cases: &[CoordCase]) -> io::Result<OracleResults> {
        Ok(cases
            .iter()
            .map(|c| (c.id, crate::subject::reference_stub(c)))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_response_variants() {
        assert_eq!(
            parse_response("3\tc.12A>G"),
            Some((3, Some("c.12A>G".into())))
        );
        assert_eq!(parse_response("7\t"), Some((7, None)));
        assert_eq!(parse_response("7"), Some((7, None)));
        assert_eq!(parse_response("x\tfoo"), None);
    }

    #[test]
    fn fake_oracle_covers_all_cases() {
        let cases = crate::case::generate(3, 250, &crate::case::test_corpus());
        let out = FakeOracle.annotate_batch(&cases).unwrap();
        assert_eq!(out.len(), cases.len());
        for c in &cases {
            assert!(out.contains_key(&c.id));
        }
    }

    #[test]
    fn from_env_unset_is_unavailable() {
        // A variable we control and leave unset.
        assert!(ProcessOracle::from_env("x", "CAVA_DIFF_DEFINITELY_UNSET_VAR").is_none());
    }
}
