#!/usr/bin/env python3
"""Public CPQR demo gate; frozen from independent synthetic RNE/quote reference.

Transport normalization is limited to universal newline handling. All raw
binary64 words, source/factor digests, counts, and framing are exact.
"""
import json
import subprocess
import sys

EXPECTED = [
    "A0402_FACTOR|source=8a92f1f4d8066ffc6141f1a210b08f9006fd2c5fe0b9f579d2a854e9e539ea2c|factor=535e496dbd34a77d141591170732bcc5f59130f69d56fe15229d02e3f191b2b9|resident=240|work=3303|polls=53|rank=3|condition=not_estimated",
    "A0402_SOLVE|name=first|x=3feffffffffffffc,bffffffffffffffa,4008000000000000|residual=400b70db3fa3c145|resident=336|work=1954|polls=29|adoptions=1/1",
    "A0402_SOLVE|name=second|x=bff0000000000002,4010000000000001,4000000000000002|residual=3ffb70db3fa3c14c|resident=336|work=1954|polls=29|adoptions=1/1",
    "A0402_SOLVE|name=paired|x=3feffffffffffffc,bffffffffffffffa,4008000000000000,bff0000000000002,4010000000000001,4000000000000002|residual=400b70db3fa3c145,3ffb70db3fa3c14c|resident=400|work=2171|polls=49|adoptions=1/1",
    "A0402_PASS|same_immutable_factor|no_refactor|pair_atomic",
]

def check(stdout, stderr, code):
    assert code == 0, code
    assert not stderr, stderr
    assert stdout == "\n".join(EXPECTED) + "\n", stdout

def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: runtime-qr-v1.py path/to/typed_qr_factor")
    p = subprocess.run([sys.argv[1]], capture_output=True, text=True,
                       encoding="utf-8", timeout=60, check=False)
    check(p.stdout, p.stderr, p.returncode)
    # Fail closed: one numerical bit, one provenance bit, extra line,
    # stderr, nonzero exit must each refuse.
    for triple in [(p.stdout.replace("3feffffffffffffc", "3feffffffffffffd", 1), "", 0),
                   (p.stdout.replace("source=8a92", "source=9a92", 1), "", 0),
                   (p.stdout + "\n", "", 0), (p.stdout, "error", 0),
                   (p.stdout, "", 1)]:
        try:
            check(*triple)
        except AssertionError:
            pass
        else:
            raise AssertionError("negative transport or evidence control accepted")
    print(json.dumps(dict(status="pass", factors=1, solves=3,
                          x_words=12, residual_words=4, negative_controls=5,
                          scope="public synthetic ordinary binary64; no timing or MATLAB comparison"),
                     sort_keys=True))
if __name__ == "__main__":
    main()
