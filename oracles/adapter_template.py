#!/usr/bin/env python3
"""Oracle adapter template for the cava-diff differential harness (P1).

The harness drives a reference CAVA implementation through an adapter process
that speaks a dependency-free TSV line protocol. See the working adapters
`sicotteh_adapter.py` (Python 3) and `rahman_adapter.py` (Python 2) for real
examples, and `docs/HARNESS.md` for the full design.

Protocol
--------
stdin  (one request per line): id <TAB> pos <TAB> <transcript line>
  pos             : 1-based genomic position to annotate
  transcript line : a CAVA transcript DB line (keeps its own tabs) — rejoin
                    columns 2.. to recover it
stdout (one response per line): id <TAB> csn
  csn : the CSN string the oracle produces; leave EMPTY for "no annotation".

Emit exactly one response per request. Order does not matter (matched on id).
Read until EOF; keep the process alive for the whole batch.
"""
import os
import sys

# Point at a local checkout of the target CAVA; then `sys.path.insert` it and
# import its transcript model + transform.
REPO = os.environ.get("CAVA_REPO", os.path.expanduser("~/code/your-cava"))
sys.path.insert(0, REPO)


def annotate(transcript_line, pos):
    """Return the oracle's CSN string for one case, or None for no annotation.

    TODO: construct the target CAVA's Transcript from `transcript_line`, run its
    genomic->CSN transform on `pos`, and format the result. Do NOT reimplement
    CSN logic here — bridge to the reference so the harness can diff against it.
    """
    raise NotImplementedError("wire this adapter to the target CAVA oracle")


def main():
    out = sys.stdout
    for line in sys.stdin:
        if not line.strip():
            continue
        cols = line.rstrip("\n").split("\t")
        cid, pos = cols[0], int(cols[1])
        transcript_line = "\t".join(cols[2:])
        try:
            csn = annotate(transcript_line, pos)
        except Exception:
            csn = None
        out.write("%s\t%s\n" % (cid, csn if csn is not None else ""))
    out.flush()


if __name__ == "__main__":
    main()
