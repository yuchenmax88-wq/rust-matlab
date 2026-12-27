#!/usr/bin/env python3
"""Public synthetic Cholesky demo, exact frozen ordinary F64 reference."""
import json
import subprocess
import sys

EXPECTED = [
    "A0403_FACTOR|source=39ecfed7e7a778f51dd888f802274c1516ffa786f45706c9c08c51bcde1fc629|factor=b5ca259400cb368f8f28cd2ef19947eb47dfa63d709d5b935e6fedabd6d54693|resident=120|work=2679|polls=27|condition=not_estimated",
    "A0403_SOLVE|name=first|x=3ff0000000000000,c000000000000000,4008000000000000|resident=168|work=1983|polls=18|adoptions=1",
    "A0403_SOLVE|name=second|x=bff0000000000000,4010000000000000,4000000000000000|resident=168|work=1983|polls=18|adoptions=1",
    "A0403_SOLVE|name=paired|x=3ff0000000000000,c000000000000000,4008000000000000,bff0000000000000,4010000000000000,4000000000000000|resident=216|work=2231|polls=29|adoptions=1",
    "A0403_PASS|same_immutable_factor|no_refactor|atomic_X",
]

def check(stdout, stderr, code):
    assert code == 0, code
    assert not stderr, stderr
    assert stdout == "\n".join(EXPECTED) + "\n", stdout

def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: runtime-chol-v1.py path/to/typed_chol_factor")
    p = subprocess.run([sys.argv[1]], capture_output=True, text=True,
                       encoding="utf-8", timeout=60, check=False)
    check(p.stdout, p.stderr, p.returncode)
    for triple in [(p.stdout.replace("3ff0000000000000", "3ff0000000000001", 1), "", 0),
                   (p.stdout.replace("source=39ec", "source=49ec", 1), "", 0),
                   (p.stdout + "\n", "", 0), (p.stdout, "error", 0),
                   (p.stdout, "", 1)]:
        try:
            check(*triple)
        except AssertionError:
            pass
        else:
            raise AssertionError("negative transport or evidence control accepted")
    print(json.dumps(dict(status="pass", factors=1, solves=3, x_words=12,
                          negative_controls=5, scope="public synthetic ordinary binary64; no timing"),
                     sort_keys=True))
if __name__ == "__main__":
    main()
