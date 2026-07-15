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

use cava_diff::case;
use cava_diff::oracle::{FakeOracle, Oracle, OracleResults, ProcessOracle};
use cava_diff::report::{DriftReport, ParityReport};
use cava_diff::subject::{CoreSubject, StubSubject, Subject};
use std::process::ExitCode;

const DEFAULT_SEED: u64 = 0;
const DEFAULT_COUNT: usize = 1000;
const MAX_EXAMPLES: usize = 20;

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
  cava-diff gen [--seed N] [--count N]
  cava-diff run [--seed N] [--count N] [--oracle sicotteh|rahman|both|fake]
                [--subject core|stub]

env:
  CAVA_SICOTTEH_ADAPTER   command driving the primary oracle (sicotteh v2.0.0)
  CAVA_RAHMAN_ADAPTER     command driving the secondary oracle (Rahman 2018)";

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
    let cases = case::generate(opts.seed, opts.count);
    println!("{}", case::CoordCase::TSV_HEADER);
    for c in &cases {
        println!("{}", c.to_tsv());
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_run(args: &[String]) -> Result<ExitCode, String> {
    let opts = Opts::parse(args)?;
    let cases = case::generate(opts.seed, opts.count);
    let subject: Box<dyn Subject> = match opts.subject.as_str() {
        "core" => Box::new(CoreSubject),
        "stub" => Box::new(StubSubject),
        other => return Err(format!("unknown --subject {other:?} (core|stub)")),
    };

    println!(
        "cava-diff run: seed={} count={} subject={} oracle={}",
        opts.seed, opts.count, opts.subject, opts.oracle
    );

    // Resolve the requested oracles; unavailable ones are noted and skipped.
    let mut oracle_outputs: Vec<(String, OracleResults)> = Vec::new();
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

    for r in wanted {
        match r {
            Resolved::Fake => {
                let out = FakeOracle
                    .annotate_batch(&cases)
                    .map_err(|e| format!("fake oracle failed: {e}"))?;
                oracle_outputs.push(("fake".to_string(), out));
            }
            Resolved::Available(o) => {
                let label = o.label().to_string();
                let out = o
                    .annotate_batch(&cases)
                    .map_err(|e| format!("oracle '{label}' failed: {e}"))?;
                oracle_outputs.push((label, out));
            }
            Resolved::Unavailable { label, var } => {
                println!("oracle '{label}' unavailable (set {var}); skipping");
            }
        }
    }

    if oracle_outputs.is_empty() {
        println!("no oracles available — nothing compared (this is not a failure)");
        return Ok(ExitCode::SUCCESS);
    }

    // Parity: subject vs each available oracle.
    let mut any_mismatch = false;
    for (label, out) in &oracle_outputs {
        let report = ParityReport::build(subject.as_ref(), label, &cases, out);
        print!("{}", report.render(MAX_EXAMPLES));
        any_mismatch |= report.has_unexplained_mismatch();
    }

    // Drift: primary vs secondary, when both real oracles ran.
    if let (Some(p), Some(s)) = (
        oracle_outputs.iter().find(|(l, _)| l == "sicotteh"),
        oracle_outputs.iter().find(|(l, _)| l == "rahman"),
    ) {
        let drift = DriftReport::build(&p.0, &s.0, &cases, &p.1, &s.1);
        print!("{}", drift.render(MAX_EXAMPLES));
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
}

impl Opts {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut opts = Opts {
            seed: DEFAULT_SEED,
            count: DEFAULT_COUNT,
            oracle: "both".to_string(),
            subject: "core".to_string(),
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
                other => return Err(format!("unexpected argument {other:?}")),
            }
        }
        Ok(opts)
    }
}
