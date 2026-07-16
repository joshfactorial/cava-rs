//! Differential test cases: a real CAVA transcript (as its DB line) plus a
//! genomic position to annotate.
//!
//! The corpus is built from **real** transcript lines (public sicotteh/CAVA
//! `cava_db`, RefSeq/GRCh38) rather than fabricated transcripts, so the oracles
//! annotate genuine transcript geometry. The harness treats each transcript
//! line as opaque except for parsing exon/CDS bounds to place swept positions;
//! the full line is passed through to the oracle adapters verbatim.
//!
//! Positions are **1-based genomic** (CAVA's convention). The TSV line protocol
//! is `id <TAB> pos <TAB> <transcript line>` — the transcript line keeps its own
//! tabs, and an adapter rejoins columns 2.. to recover it. See `docs/HARNESS.md`.

use crate::prng::SplitMix64;

/// Parsed geometry of a transcript, used only to place swept positions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Features {
    pub strand: i64,
    /// Transcript start, 0-based (lowest genomic coordinate).
    pub tstart: i64,
    /// Transcript end, 1-based (highest genomic coordinate).
    pub tend: i64,
    /// Coding start, 1-based genomic.
    pub cds_start_g: i64,
    /// Coding end, 1-based genomic.
    pub cds_end_g: i64,
    /// Exons as `(start0based, end1based)`, in DB order.
    pub exons: Vec<(i64, i64)>,
}

/// Parse the geometry columns from a CAVA transcript DB line.
pub fn parse_features(line: &str) -> Option<Features> {
    let cols: Vec<&str> = line.split('\t').collect();
    if cols.len() < 13 {
        return None;
    }
    let strand = cols[5].parse().ok()?;
    let tstart = cols[6].parse().ok()?;
    let tend = cols[7].parse().ok()?;
    let cds_start_g = cols[9].parse().ok()?;
    let cds_end_g = cols[10].parse().ok()?;
    let mut exons = Vec::new();
    let mut i = 11;
    while i + 1 < cols.len() {
        exons.push((cols[i].parse().ok()?, cols[i + 1].parse().ok()?));
        i += 2;
    }
    if exons.is_empty() {
        return None;
    }
    Some(Features {
        strand,
        tstart,
        tend,
        cds_start_g,
        cds_end_g,
        exons,
    })
}

/// One differential case: annotate `pos` (1-based genomic) against the
/// transcript described by `transcript_line`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoordCase {
    pub id: u64,
    pub transcript_line: String,
    pub pos: i64,
}

impl CoordCase {
    /// Header describing the TSV column layout.
    pub const TSV_HEADER: &'static str = "id\tpos\ttranscript_line";

    /// Serialize to `id <TAB> pos <TAB> <transcript line>`. The transcript line
    /// contains its own tabs; adapters rejoin columns 2.. to recover it.
    pub fn to_tsv(&self) -> String {
        format!("{}\t{}\t{}", self.id, self.pos, self.transcript_line)
    }
}

/// Deterministically generate `count` cases from `seed` over the given
/// transcripts. Each case picks a transcript and a swept position across every
/// region class an oracle must handle — coding interior, intron, exon/intron
/// boundary, coding start/end, the UTRs, and just/far outside the transcript.
///
/// Transcripts without parseable geometry are skipped. Returns an empty vec if
/// none parse.
pub fn generate(seed: u64, count: usize, transcripts: &[String]) -> Vec<CoordCase> {
    let parsed: Vec<(&String, Features)> = transcripts
        .iter()
        .filter_map(|l| parse_features(l).map(|f| (l, f)))
        .collect();
    if parsed.is_empty() {
        return Vec::new();
    }

    let mut rng = SplitMix64::new(seed);
    (0..count)
        .map(|i| {
            let (line, features) = &parsed[rng.below(parsed.len() as u64) as usize];
            let pos = random_position(&mut rng, features);
            CoordCase {
                id: i as u64,
                transcript_line: (*line).clone(),
                pos,
            }
        })
        .collect()
}

fn random_position(rng: &mut SplitMix64, f: &Features) -> i64 {
    // Exons sorted by genomic start, for boundary/intron placement.
    let mut sorted = f.exons.clone();
    sorted.sort_by_key(|e| e.0);

    match rng.below(6) {
        // Coding interior of a random exon (1-based positions `start+1..=end`).
        0 | 1 => {
            let (s, e) = sorted[rng.below(sorted.len() as u64) as usize];
            rng.range_i64(s + 1, e + 1)
        }
        // Intron between two consecutive exons, if any.
        2 if sorted.len() > 1 => {
            let k = rng.below((sorted.len() - 1) as u64) as usize;
            let intron_lo = sorted[k].1 + 1; // first base past this exon (1-based)
            let intron_hi = sorted[k + 1].0; // last base before next exon (1-based)
            rng.range_i64(intron_lo, intron_hi + 1)
        }
        // Landmarks: coding start/end and exon boundaries.
        3 => {
            let (s, e) = sorted[rng.below(sorted.len() as u64) as usize];
            match rng.below(4) {
                0 => f.cds_start_g,
                1 => f.cds_end_g,
                2 => s + 1,
                _ => e,
            }
        }
        // Just outside the transcript span.
        4 => {
            if rng.boolean() {
                f.tstart - rng.range_i64(0, 25)
            } else {
                f.tend + rng.range_i64(1, 25)
            }
        }
        // Far outside (also the fallback for single-exon transcripts).
        _ => {
            if rng.boolean() {
                f.tstart - rng.range_i64(25, 5_000)
            } else {
                f.tend + rng.range_i64(25, 5_000)
            }
        }
    }
}

/// A small corpus of real transcript lines (from `testdata/transcripts.tsv`)
/// shared across the crate's unit tests.
#[cfg(test)]
pub(crate) fn test_corpus() -> Vec<String> {
    vec![
        // OR4F5, + strand, single exon.
        "NM_001005484.1\tOR4F5\t79501\t+/0.9kb/1/0.9kb/305\t1\t1\t69090\t70008\t1\t69091\t70008\t69090\t70008"
            .to_string(),
        // OR4F29, - strand, single exon.
        "NM_001005221.2\tOR4F29\t729759\t-/0.9kb/1/0.9kb/312\t1\t-1\t450739\t451678\t1\t451678\t450740\t450739\t451678"
            .to_string(),
        // SAMD11, + strand, 14 exons.
        "NM_152486.2\tSAMD11\t148398\t+/16.0kb/14/2.6kb/681\t1\t1\t925739\t944581\t203\t925942\t944153\t925740\t925800\t925921\t926013\t930154\t930336\t931038\t931089\t935771\t935896\t939039\t939129\t939274\t939460\t941143\t941306\t942135\t942251\t942409\t942488\t942558\t943058\t943252\t943377\t943697\t943808\t943907\t944581"
            .to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLUS_1EXON: &str =
        "NM_001005484.1\tOR4F5\t79501\t+/0.9kb/1/0.9kb/305\t1\t1\t69090\t70008\t1\t69091\t70008\t69090\t70008";

    fn corpus() -> Vec<String> {
        test_corpus()
    }

    #[test]
    fn parses_geometry() {
        let f = parse_features(PLUS_1EXON).unwrap();
        assert_eq!(f.strand, 1);
        assert_eq!(f.tstart, 69090);
        assert_eq!(f.tend, 70008);
        assert_eq!(f.exons, vec![(69090, 70008)]);
        assert!(parse_features("too\tfew\tcols").is_none());
    }

    #[test]
    fn generation_is_deterministic() {
        let c = corpus();
        assert_eq!(generate(123, 500, &c), generate(123, 500, &c));
    }

    #[test]
    fn different_seeds_differ() {
        let c = corpus();
        assert_ne!(generate(1, 200, &c), generate(2, 200, &c));
    }

    #[test]
    fn empty_corpus_yields_nothing() {
        assert!(generate(1, 100, &[]).is_empty());
        assert!(generate(1, 100, &["bad line".to_string()]).is_empty());
    }

    #[test]
    fn tsv_round_trip_shape() {
        let case = &generate(5, 1, &corpus())[0];
        let line = case.to_tsv();
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols[0], "0");
        assert_eq!(cols[1], case.pos.to_string());
        // id + pos + at least the 13 transcript columns (more for multi-exon).
        assert!(cols.len() >= 2 + 13);
        // Columns 2.. rejoin to the original transcript line.
        assert_eq!(cols[2..].join("\t"), case.transcript_line);
    }
}
