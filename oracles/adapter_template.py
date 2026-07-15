#!/usr/bin/env python3
"""Oracle adapter template for the cava-rs differential harness (P1).

The harness (`cava-diff`) drives a reference CAVA implementation through an
adapter process that speaks a simple, dependency-free TSV line protocol. Copy
this file to e.g. `sicotteh_adapter.py` / `rahman_adapter.py`, fill in the TODO,
and point the harness at it:

    CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py" \\
        cargo run -p cava-diff -- run --oracle sicotteh

Protocol
--------
stdin  (one request per line): id <TAB> strand <TAB> exons <TAB> cds <TAB> pos
  strand : "+" or "-"
  exons  : comma-separated half-open 0-based "start:end" pairs, ascending
  cds    : half-open 0-based "start:end"
  pos    : integer 0-based genomic position to annotate
stdout (one response per line): id <TAB> csn
  csn    : the CSN string the oracle produces; leave EMPTY for "no annotation"
           (e.g. a position the oracle treats as outside the transcript).

Emit exactly one response line per request. Order does not matter; the harness
matches on id. Keep the process long-lived: read until EOF.
"""
import sys


def annotate(strand, exons, cds, pos):
    """Return the oracle's CSN string for one case, or None for no annotation.

    TODO: replace this body with a real call into the target CAVA implementation
    (sicotteh v2.0.0 or RahmanTeam 2018). Import its transcript model, build a
    transcript from (strand, exons, cds), run its genomic->CSN transform on pos,
    and return the CSN string (or None). Do NOT reimplement CSN logic here — this
    adapter's only job is to bridge to the reference so the harness can diff
    against it.
    """
    raise NotImplementedError("wire this adapter to the target CAVA oracle")


def parse(line):
    id_s, strand, exons_s, cds_s, pos_s = line.rstrip("\n").split("\t")
    exons = [tuple(int(x) for x in e.split(":")) for e in exons_s.split(",")]
    cds = tuple(int(x) for x in cds_s.split(":"))
    return int(id_s), strand, exons, cds, int(pos_s)


def main():
    out = sys.stdout
    for line in sys.stdin:
        if not line.strip():
            continue
        cid, strand, exons, cds, pos = parse(line)
        csn = annotate(strand, exons, cds, pos)
        out.write(f"{cid}\t{csn if csn is not None else ''}\n")
        out.flush()


if __name__ == "__main__":
    main()
