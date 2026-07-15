#!/usr/bin/env python3
"""Self-test oracle adapter — NOT a real CAVA oracle.

This adapter implements the same arbitrary `reference_stub` function as
`cava_diff::subject::reference_stub`, so running it against the `stub` subject
yields all matches. Its only purpose is to exercise the full subprocess TSV
protocol end to end (in tests / CI) without any external CAVA repo. Real oracles
are built from `adapter_template.py`.
"""
import sys


def reference_stub(exons, pos):
    span_start = exons[0][0]
    span_end = exons[-1][1]
    if pos < span_start or pos >= span_end:
        return None
    return f"stub:{pos - span_start}"


def main():
    for line in sys.stdin:
        if not line.strip():
            continue
        id_s, _strand, exons_s, _cds_s, pos_s = line.rstrip("\n").split("\t")
        exons = [tuple(int(x) for x in e.split(":")) for e in exons_s.split(",")]
        csn = reference_stub(exons, int(pos_s))
        sys.stdout.write(f"{id_s}\t{csn if csn is not None else ''}\n")
    sys.stdout.flush()


if __name__ == "__main__":
    main()
