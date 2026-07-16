#!/usr/bin/env python3
"""Oracle adapter for sicotteh/CAVA (primary oracle, Python 3).

Bridges the cava-diff harness to sicotteh's genomic->CSN coordinate transform.
Point the harness at it:

    CAVA_SICOTTEH_REPO=~/code/sicotteh-cava \\
    CAVA_SICOTTEH_ADAPTER="python3 oracles/sicotteh_adapter.py" \\
        cargo run -p cava-diff -- run --oracle sicotteh

Protocol (see docs/HARNESS.md): reads `id <TAB> pos <TAB> <transcript line>` on
stdin (the transcript line keeps its own tabs; columns 2.. rejoin to recover
it), writes `id <TAB> csn` on stdout. Empty csn = no annotation.
"""
import os
import sys

REPO = os.environ.get("CAVA_SICOTTEH_REPO", os.path.expanduser("~/code/sicotteh-cava"))
sys.path.insert(0, REPO)

from cava.utils.core import Transcript  # noqa: E402
from cava.utils.csn import transformToCSNCoordinate  # noqa: E402


def format_csn(result):
    """Format sicotteh's 3-tuple (x, y, nout) into a canonical CSN string."""
    x, y, nout = result
    s = "c." + str(x)
    if y:
        s += "%+d" % y
    if nout:
        s += "_out%d" % nout
    return s


def main():
    out = sys.stdout
    for line in sys.stdin:
        if not line.strip():
            continue
        cols = line.rstrip("\n").split("\t")
        cid, pos = cols[0], int(cols[1])
        transcript_line = "\t".join(cols[2:])
        try:
            t = Transcript(transcript_line)
            csn = format_csn(transformToCSNCoordinate(pos, t))
        except Exception:
            csn = ""  # oracle produced no annotation for this position
        out.write("%s\t%s\n" % (cid, csn))
    out.flush()


if __name__ == "__main__":
    main()
