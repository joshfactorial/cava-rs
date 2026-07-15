//! File I/O for cava-rs: FASTA (faidx), BGZF/tabix, and VCF.
//!
//! Implemented in pure Rust via `noodles` in epic P4 — deliberately **not**
//! `rust-htslib`, which links C htslib and would break the static-musl
//! single-binary build. This crate is a placeholder until then.

/// Placeholder marker so the crate has a public surface before P4 lands.
pub const IO_BACKEND: &str = "noodles (pending P4)";

#[cfg(test)]
mod tests {
    #[test]
    fn backend_named() {
        assert!(super::IO_BACKEND.contains("noodles"));
    }
}
