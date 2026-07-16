#!/usr/bin/env python
"""Oracle adapter for RahmanTeam/CAVA (secondary/drift oracle, Python 2).

Rahman's 2017 CAVA is Python 2, so run this adapter under a Python 2 interpreter
(e.g. the `neat2` conda env):

    CAVA_RAHMAN_REPO=~/code/rahman-cava \\
    CAVA_RAHMAN_ADAPTER="conda run -n neat2 python oracles/rahman_adapter.py" \\
        cargo run -p cava-diff -- run --oracle rahman

Same TSV protocol as the sicotteh adapter (see docs/HARNESS.md). Rahman's
transformToCSNCoordinate returns a 2-tuple (x, y) -- no `nout` -- which is the
expected 2018->2025 drift vs sicotteh's 3-tuple.
"""
import os
import sys

REPO = os.environ.get("CAVA_RAHMAN_REPO", os.path.expanduser("~/code/rahman-cava"))
sys.path.insert(0, REPO)

from cava_.core import Transcript  # noqa: E402
from cava_.csn import transformToCSNCoordinate  # noqa: E402


def format_csn(result):
    """Format Rahman's 2-tuple (x, y) into the same canonical CSN string."""
    x, y = result
    s = "c." + str(x)
    if y:
        s += "%+d" % y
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
            t = Transcript(transcript_line, None)
            csn = format_csn(transformToCSNCoordinate(pos, t))
        except Exception:
            csn = ""
        out.write("%s\t%s\n" % (cid, csn))
    out.flush()


if __name__ == "__main__":
    main()
