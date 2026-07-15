//! Core CSN coordinate and annotation logic for cava-rs.
//!
//! Pure computation only — no file or network I/O (that lives in `cava-io`).
//! This crate is filled in by epics P2 (coordinate core) and P3 (annotation
//! layers). It is a clean-room reimplementation derived solely from the public
//! sicotteh/CAVA (MIT); see `PROVENANCE.md`.

/// Genomic strand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strand {
    Plus,
    Minus,
}

/// A half-open genomic interval `[start, end)`, 0-based.
///
/// cava-rs uses a single half-open convention internally, deliberately
/// collapsing the mixed 0-/1-based arithmetic the reference implementation
/// carries. Downstream coordinate work (P2) builds on this type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub start: i64,
    pub end: i64,
}

impl Interval {
    /// Construct a half-open interval `[start, end)`.
    pub fn new(start: i64, end: i64) -> Self {
        Interval { start, end }
    }

    /// Number of bases spanned; zero for an empty or inverted interval.
    pub fn len(&self) -> i64 {
        (self.end - self.start).max(0)
    }

    /// True when the interval spans no bases.
    pub fn is_empty(&self) -> bool {
        self.end <= self.start
    }

    /// True when `pos` lies within `[start, end)`.
    pub fn contains(&self, pos: i64) -> bool {
        self.start <= pos && pos < self.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_len_and_contains() {
        let iv = Interval::new(100, 110);
        assert_eq!(iv.len(), 10);
        assert!(iv.contains(100));
        assert!(!iv.contains(110));
        assert!(!iv.is_empty());
    }

    #[test]
    fn empty_and_inverted_intervals() {
        assert!(Interval::new(5, 5).is_empty());
        assert_eq!(Interval::new(5, 5).len(), 0);
        assert_eq!(Interval::new(10, 4).len(), 0);
    }

    #[test]
    fn strands_differ() {
        assert_ne!(Strand::Plus, Strand::Minus);
    }
}
