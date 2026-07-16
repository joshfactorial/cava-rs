//! `cava-diff` — command-line driver for the differential harness (P1).
//!
//! Subcommands:
//!   gen   emit the seeded case corpus as TSV (inspect, or pipe into an adapter)
//!   run   diff the subject against oracle(s) and print a parity report
//!
//! Oracles are configured via environment variables holding an adapter command:
//!   CAVA_SICOTTEH_ADAPTER   primary oracle (sicotteh/CAVA v2.0.0)
//!   CAVA_RAHMAN_ADAPTER     secondary oracle (RahmanTeam/CAVA, 2018)
//! When an oracle's variable is unset it is reported as unavailable and skipped,
//! so the harness stays green in CI until the oracles are wired up.

use cava_diff::baseline::{Baseline, DriftBaseline, OracleBaseline, OracleStatus};
use cava_diff::case;
use cava_diff::oracle::{FakeOracle, Oracle, OracleResults, ProcessOracle};
use cava_diff::report::{DriftReport, ParityReport};
use cava_diff::subject::{CoreSubject, StubSubject, Subject};
use std::process::ExitCode;

const DEFAULT_SEED: u64 = 0;
const DEFAULT_COUNT: usize = 1000;
const MAX_EXAMPLES: usize = 20;
const DEFAULT_TRANSCRIPTS: &str = "crates/cava-diff/testdata/transcripts.tsv";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("cava-diff: {msg}");
            eprintln!();
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

const USAGE: &str = "\
usage:
  cava-diff gen [--seed N] [--count N] [--transcripts PATH]
  cava-diff run [--seed N] [--count N] [--oracle sicotteh|rahman|both|fake]
                [--subject core|stub] [--emit PATH] [--transcripts PATH]

env:
  CAVA_SICOTTEH_ADAPTER   command driving the primary oracle (sicotteh, v2.0.14 line)
  CAVA_RAHMAN_ADAPTER     command driving the secondary oracle (Rahman v1.2.3)";

fn run(args: &[String]) -> Result<ExitCode, String> {
    let (cmd, rest) = args
        .split_first()
        .ok_or_else(|| "missing subcommand".to_string())?;
    match cmd.as_str() {
        "gen" => cmd_gen(rest),
        "run" => cmd_run(rest),
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!("unknown subcommand {other:?}")),
    }
}

fn cmd_gen(args: &[String]) -> Result<ExitCode, String> {
    let opts = Opts::parse(args)?;
    let transcripts = load_transcripts(&opts.transcripts)?;
    let cases = case::generate(opts.seed, opts.count, &transcripts);
    println!("{}", case::CoordCase::TSV_HEADER);
    for c in &cases {
        println!("{}", c.to_tsv());
    }
    Ok(ExitCode::SUCCESS)
}

/// Load transcript DB lines from a file, skipping comments and blank lines.
fn load_transcripts(path: &str) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read transcripts from {path}: {e}"))?;
    let lines: Vec<String> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect();
    if lines.is_empty() {
        return Err(format!("no transcript lines found in {path}"));
    }
    Ok(lines)
}

fn cmd_run(args: &[String]) -> Result<ExitCode, String> {
    let opts = Opts::parse(args)?;
    let transcripts = load_transcripts(&opts.transcripts)?;
    let cases = case::generate(opts.seed, opts.count, &transcripts);
    let subject: Box<dyn Subject> = match opts.subject.as_str() {
        "core" => Box::new(CoreSubject),
        "stub" => Box::new(StubSubject),
        other => return Err(format!("unknown --subject {other:?} (core|stub)")),
    };

    println!(
        "cava-diff run: seed={} count={} subject={} oracle={}",
        opts.seed, opts.count, opts.subject, opts.oracle
    );

    // Resolve the requested oracles; unavailable ones are recorded and skipped.
    let wanted = match opts.oracle.as_str() {
        "fake" => vec![Resolved::Fake],
        "sicotteh" => vec![resolve("sicotteh", "CAVA_SICOTTEH_ADAPTER")],
        "rahman" => vec![resolve("rahman", "CAVA_RAHMAN_ADAPTER")],
        "both" => vec![
            resolve("sicotteh", "CAVA_SICOTTEH_ADAPTER"),
            resolve("rahman", "CAVA_RAHMAN_ADAPTER"),
        ],
        other => {
            return Err(format!(
                "unknown --oracle {other:?} (sicotteh|rahman|both|fake)"
            ))
        }
    };

    let mut baseline_oracles: Vec<OracleBaseline> = Vec::new();
    let mut compared: Vec<(String, OracleResults)> = Vec::new();
    let mut any_mismatch = false;

    for r in wanted {
        let (label, oracle): (String, Box<dyn Oracle>) = match r {
            Resolved::Fake => ("fake".to_string(), Box::new(FakeOracle)),
            Resolved::Available(o) => (o.label().to_string(), Box::new(o)),
            Resolved::Unavailable { label, var } => {
                println!("oracle '{label}' unavailable (set {var}); skipping");
                baseline_oracles.push(OracleBaseline {
                    label,
                    status: OracleStatus::Unavailable,
                });
                continue;
            }
        };
        let out = oracle
            .annotate_batch(&cases)
            .map_err(|e| format!("oracle '{label}' failed: {e}"))?;
        let report = ParityReport::build(subject.as_ref(), &label, &cases, &out);
        print!("{}", report.render(MAX_EXAMPLES));
        any_mismatch |= report.has_unexplained_mismatch();
        baseline_oracles.push(OracleBaseline {
            label: label.clone(),
            status: OracleStatus::Compared {
                total: report.total,
                matched: report.matched,
                mismatched: report.mismatched,
                pending: report.pending,
            },
        });
        compared.push((label, out));
    }

    if compared.is_empty() {
        println!("no oracles available — nothing compared (this is not a failure)");
    }

    // Drift: primary vs secondary, when both real oracles ran.
    let drift_baseline = match (
        compared.iter().find(|(l, _)| l == "sicotteh"),
        compared.iter().find(|(l, _)| l == "rahman"),
    ) {
        (Some(p), Some(s)) => {
            let drift = DriftReport::build(&p.0, &s.0, &cases, &p.1, &s.1);
            print!("{}", drift.render(MAX_EXAMPLES));
            if let Some(path) = &opts.emit_drift {
                let mut tsv = String::from("case\tsicotteh\trahman\n");
                for d in &drift.diverged {
                    tsv.push_str(&format!(
                        "{}\t{}\t{}\n",
                        d.case,
                        d.primary.as_deref().unwrap_or(""),
                        d.secondary.as_deref().unwrap_or("")
                    ));
                }
                std::fs::write(path, tsv)
                    .map_err(|e| format!("failed to write drift to {path}: {e}"))?;
                println!("recorded {} drift records -> {path}", drift.diverged.len());
            }
            Some(DriftBaseline {
                primary: drift.primary,
                secondary: drift.secondary,
                total: drift.total,
                agreed: drift.agreed,
                diverged: drift.diverged.len(),
            })
        }
        _ => None,
    };

    // Record the baseline (this is what the CI differential job archives).
    let baseline = Baseline {
        seed: opts.seed,
        count: opts.count,
        subject: opts.subject.clone(),
        oracle_arg: opts.oracle.clone(),
        oracles: baseline_oracles,
        drift: drift_baseline,
    };
    if let Some(path) = &opts.emit {
        std::fs::write(path, baseline.to_json())
            .map_err(|e| format!("failed to write baseline to {path}: {e}"))?;
        println!("recorded baseline -> {path}");
    }

    Ok(if any_mismatch {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

enum Resolved {
    Fake,
    Available(ProcessOracle),
    Unavailable { label: String, var: String },
}

fn resolve(label: &str, var: &str) -> Resolved {
    match ProcessOracle::from_env(label, var) {
        Some(o) => Resolved::Available(o),
        None => Resolved::Unavailable {
            label: label.to_string(),
            var: var.to_string(),
        },
    }
}

struct Opts {
    seed: u64,
    count: usize,
    oracle: String,
    subject: String,
    emit: Option<String>,
    emit_drift: Option<String>,
    transcripts: String,
}

impl Opts {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut opts = Opts {
            seed: DEFAULT_SEED,
            count: DEFAULT_COUNT,
            oracle: "both".to_string(),
            subject: "core".to_string(),
            emit: None,
            emit_drift: None,
            transcripts: DEFAULT_TRANSCRIPTS.to_string(),
        };
        let mut it = args.iter();
        while let Some(flag) = it.next() {
            let mut value = || {
                it.next()
                    .cloned()
                    .ok_or_else(|| format!("{flag} requires a value"))
            };
            match flag.as_str() {
                "--seed" => opts.seed = value()?.parse().map_err(|_| "invalid --seed")?,
                "--count" => opts.count = value()?.parse().map_err(|_| "invalid --count")?,
                "--oracle" => opts.oracle = value()?,
                "--subject" => opts.subject = value()?,
                "--emit" => opts.emit = Some(value()?),
                "--emit-drift" => opts.emit_drift = Some(value()?),
                "--transcripts" => opts.transcripts = value()?,
                other => return Err(format!("unexpected argument {other:?}")),
            }
        }
        Ok(opts)
    }
}
