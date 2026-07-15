//! Differential test cases: a transcript model plus a genomic position to
//! annotate. Cases are the shared unit exchanged with every oracle and with the
//! subject-under-test.
//!
//! Serialization uses a dependency-free tab-separated line protocol (one case
//! per line) so an oracle adapter can be written in any language. See
//! `docs/HARNESS.md` and `oracles/adapter_template.py`.

use crate::prng::SplitMix64;
use cava_core::{Interval, Strand};

/// A minimal transcript: exons in ascending genomic order plus the coding
/// region bounds. Coordinates are 0-based half-open, matching `cava_core`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptModel {
    pub strand: Strand,
    /// Exons, ascending and non-overlapping.
    pub exons: Vec<Interval>,
    /// Coding region genomic bounds `[start, end)`.
    pub cds: Interval,
}

impl TranscriptModel {
    /// Genomic span from the first exon start to the last exon end.
    pub fn span(&self) -> Interval {
        let start = self.exons.first().map(|e| e.start).unwrap_or(0);
        let end = self.exons.last().map(|e| e.end).unwrap_or(0);
        Interval::new(start, end)
    }
}

/// One differential case: transform `pos` against `transcript` and compare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoordCase {
    pub id: u64,
    pub transcript: TranscriptModel,
    pub pos: i64,
}

impl CoordCase {
    /// Header describing the TSV column layout.
    pub const TSV_HEADER: &'static str = "id\tstrand\texons\tcds\tpos";

    /// Serialize to one tab-separated line: `id  strand  exons  cds  pos`,
    /// where `exons` is a comma list of `start:end` and `cds` is `start:end`.
    pub fn to_tsv(&self) -> String {
        let strand = match self.transcript.strand {
            Strand::Plus => "+",
            Strand::Minus => "-",
        };
        let exons = self
            .transcript
            .exons
            .iter()
            .map(|e| format!("{}:{}", e.start, e.end))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{}\t{}\t{}\t{}:{}\t{}",
            self.id, strand, exons, self.transcript.cds.start, self.transcript.cds.end, self.pos
        )
    }
}

/// Deterministically generate `count` cases from `seed`.
///
/// The sweep deliberately spreads positions across every region class an oracle
/// must handle — inside exons, inside introns, in the UTRs, on exon/intron
/// boundaries, and outside the transcript span — so parity is exercised at the
/// edges, not just the easy interior.
pub fn generate(seed: u64, count: usize) -> Vec<CoordCase> {
    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|i| {
            let transcript = random_transcript(&mut rng);
            let pos = random_position(&mut rng, &transcript);
            CoordCase {
                id: i as u64,
                transcript,
                pos,
            }
        })
        .collect()
}

fn random_transcript(rng: &mut SplitMix64) -> TranscriptModel {
    let strand = if rng.boolean() {
        Strand::Plus
    } else {
        Strand::Minus
    };
    let n_exons = rng.range_i64(1, 6) as usize;

    // Build ascending, non-overlapping exons separated by intron gaps.
    let mut exons = Vec::with_capacity(n_exons);
    let mut cursor = rng.range_i64(1_000, 10_000);
    for _ in 0..n_exons {
        let exon_len = rng.range_i64(20, 300);
        let start = cursor;
        let end = start + exon_len;
        exons.push(Interval::new(start, end));
        let intron_gap = rng.range_i64(50, 2_000);
        cursor = end + intron_gap;
    }

    // Coding region: a sub-window of the exonic span, leaving room for UTRs.
    let span = Interval::new(exons[0].start, exons[exons.len() - 1].end);
    let cds_start = rng.range_i64(span.start, span.start + (span.len() / 3).max(1));
    let cds_end = rng.range_i64(span.end - (span.len() / 3).max(1), span.end);
    let cds = if cds_end > cds_start {
        Interval::new(cds_start, cds_end)
    } else {
        Interval::new(span.start, span.end)
    };

    TranscriptModel { strand, exons, cds }
}

fn random_position(rng: &mut SplitMix64, tx: &TranscriptModel) -> i64 {
    let span = tx.span();
    // Weighted region classes (see module docs).
    match rng.below(6) {
        // Inside a random exon.
        0 | 1 => {
            let e = &tx.exons[rng.below(tx.exons.len() as u64) as usize];
            rng.range_i64(e.start, e.end)
        }
        // Inside an intron (between two exons), if any.
        2 if tx.exons.len() > 1 => {
            let i = rng.below((tx.exons.len() - 1) as u64) as usize;
            rng.range_i64(tx.exons[i].end, tx.exons[i + 1].start)
        }
        // Exon/intron boundary.
        3 => {
            let e = &tx.exons[rng.below(tx.exons.len() as u64) as usize];
            if rng.boolean() {
                e.start
            } else {
                e.end - 1
            }
        }
        // Just outside the transcript span.
        4 => {
            if rng.boolean() {
                span.start - rng.range_i64(1, 25)
            } else {
                span.end + rng.range_i64(0, 25)
            }
        }
        // Far outside, or interior fallback for single-exon transcripts.
        _ => {
            if rng.boolean() {
                span.start - rng.range_i64(25, 5_000)
            } else {
                span.end + rng.range_i64(25, 5_000)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_is_deterministic() {
        let a = generate(123, 500);
        let b = generate(123, 500);
        assert_eq!(a, b);
    }

    #[test]
    fn different_seeds_differ() {
        let a = generate(1, 200);
        let b = generate(2, 200);
        assert_ne!(a, b);
    }

    #[test]
    fn transcripts_are_well_formed() {
        for case in generate(99, 1000) {
            let tx = &case.transcript;
            assert!(!tx.exons.is_empty());
            // Exons ascending and non-overlapping.
            for w in tx.exons.windows(2) {
                assert!(w[0].end <= w[1].start, "exons overlap: {:?}", tx.exons);
            }
            for e in &tx.exons {
                assert!(!e.is_empty());
            }
            assert!(!tx.cds.is_empty());
        }
    }

    #[test]
    fn tsv_round_trip_shape() {
        let case = &generate(5, 1)[0];
        let line = case.to_tsv();
        assert_eq!(line.split('\t').count(), 5);
        assert!(line.starts_with("0\t"));
    }
}
