#!/usr/bin/env python3
"""Self-test oracle adapter — NOT a real CAVA oracle.

This adapter implements the same arbitrary `reference_stub` function as
`cava_diff::subject::reference_stub`, so running it against the `stub` subject
yields all matches. Its only purpose is to exercise the full subprocess TSV
protocol end to end (in tests / CI) without any external CAVA repo. Real oracles
are `sicotteh_adapter.py` / `rahman_adapter.py`.

Protocol: reads `id <TAB> pos <TAB> <transcript line>` (transcript line keeps its
own tabs; columns 2.. rejoin to recover it), writes `id <TAB> csn`.
"""
import sys


def reference_stub(transcript_line, pos):
    cols = transcript_line.split("\t")
    tstart = int(cols[6])  # 0-based transcript start
    tend = int(cols[7])    # 1-based transcript end
    # 1-based transcript span is [tstart+1, tend].
    if pos < tstart + 1 or pos > tend:
        return None
    return "stub:%d" % (pos - tstart)


def main():
    for line in sys.stdin:
        if not line.strip():
            continue
        cols = line.rstrip("\n").split("\t")
        cid, pos = cols[0], int(cols[1])
        transcript_line = "\t".join(cols[2:])
        csn = reference_stub(transcript_line, pos)
        sys.stdout.write("%s\t%s\n" % (cid, csn if csn is not None else ""))
    sys.stdout.flush()


if __name__ == "__main__":
    main()
