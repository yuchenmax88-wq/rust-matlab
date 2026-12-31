"""Frozen N2d6c actual resource replay. Parent raw baselines were produced
by the published N2d6b release before candidate evaluation; no re-solving
or constructed report substitutes for actual stdout/stderr."""
import argparse
import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
ORIGINAL = "exact-original-defect-refinement"
PROJECTED = "exact-original-projected-defect-refinement"
WIDE_DECK = "41b52407a6aafae498e216daf2eebe41c675d4e92438048c28dabbfed8603eb4"

def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def read(path):
    with path.open("rb") as f:
        return [json.loads(line) for line in f]

def run(args, dest, name):
    path = dest / (name + ".ndjson")
    with path.open("wb") as out, path.with_suffix(".stderr").open("wb") as err:
        actual = subprocess.run(args, stdout=out, stderr=err)
    path.with_suffix(".status").write_text(str(actual.returncode) + "\n")
    return path, actual.returncode, path.with_suffix(".stderr").read_text()

def normalize_only_label_bytes(original, projected):
    assert original[0]["policy"]["direction_profile"] == ORIGINAL
    assert projected[0]["policy"]["direction_profile"] == PROJECTED
    original[0]["policy"]["direction_profile"] = PROJECTED
    if original[-1]["kind"] == "end":
        for key in ("response_before_end", "payload_before_end"):
            original[-1][key] += 10
    assert original == projected

def main():
    p = argparse.ArgumentParser()
    p.add_argument("cli", type=Path)
    p.add_argument("--source", required=True, type=Path)
    p.add_argument("--logs", required=True, type=Path)
    p.add_argument("--scale", choices=["none", "range"], default="range")
    a = p.parse_args()
    s = a.source.resolve()
    a.logs.mkdir(exist_ok=False, parents=True)
    out = a.logs.resolve()
    sys.path.insert(0, str(s / "validation/native-vccs-physical"))
    import verify_vccs_full as v
    baseline = json.loads((ROOT / "parent_baselines.json").read_text())
    cli = str(a.cli.resolve())
    summary = {}
    cases = [
        ("rc6-strict",s/"validation/native-physics-refined/fixtures/rc_ramp.nvmna","binary",["--observe-all"],False,v.CAP),
        ("rc6-refined",s/"validation/native-physics-refined/fixtures/rc_ramp.nvmna","binary",["--observe-all"],True,v.CAP),
        ("rc18-strict",s/"validation/native-physics-viewer/storage-refusal.nvmna.txt","text",["--observe-all"],False,v.CAP),
        ("rc18-refined",s/"validation/native-physics-viewer/storage-refusal.nvmna.txt","text",["--observe-all"],True,v.CAP),
        ("positive-single",s/"validation/native-vccs-physical/fixtures/positive.nvmna","binary",["--observe","0"],False,v.CAP)
    ]
    if a.scale == "range":
        deck = out/"wide.nvmna"
        v.write_binary(deck,v.scalemodel())
        assert digest(deck) == WIDE_DECK
        cases.append(("wide",deck,"binary",["--observe-range","99999:4"],False,v.LARGE))
    for name,deck,fmt,sel,refine,caps in cases:
        results = {}
        base = [cli,"native-physics",str(deck),"--format",fmt]+sel+caps+(["--physical-refinement"] if refine else [])
        for profile in ("original","projected"):
            path,status,err=run(base + (["--original-defect"] if profile=="original" else []),out,name+"-"+profile)
            if name=="rc18-strict":
                assert status==2 and "reason=StorageLaw" in err and "accepted_prefix=8 emitted_prefix=8" in err and "ordinal=8" in err,err
            else:
                assert status==0 and err=="", (name,profile,err)
            sha=digest(path)
            check=baseline.get(path.name)
            if check:
                assert sha==check["sha256"], (path.name,sha,check["sha256"])
                assert path.stat().st_size==check["bytes"]
            results[profile]=read(path)
        assert (out/(name+"-projected.ndjson")).stat().st_size==(out/(name+"-original.ndjson")).stat().st_size+10
        normalize_only_label_bytes(results["original"],results["projected"])
        summary[name]={"bytes_original":(out/(name+"-original.ndjson")).stat().st_size,"bytes_default":(out/(name+"-projected.ndjson")).stat().st_size,"work":results["projected"][-1].get("work_spent"),"peak":results["projected"][-1].get("peak_resident_bytes"),"states":sum(row["kind"] in ("state_end","accepted") for row in results["projected"])}
        if name=="wide":
            # This is the actual 100k equilibrium; no requested directions,
            # exactly equal owner IDs, work, peak and all observed values.
            assert all(all(x==0 for x in row["nonlinear"].values())
                       for row in results["projected"] if row["kind"]=="state_begin")
            assert summary[name]["work"]==2223944492 and summary[name]["peak"]==72800288
            assert summary[name]["states"]==5
            v.score(out/(name+"-projected.ndjson"),"scale",v.scalemodel(),True,"99999:4")
        if name=="rc18-refined":
            repairs=[row for row in results["projected"] if row["kind"]=="physical_refinement"]
            assert len(repairs)==1 and repairs[0]["ordinal"]==8 and repairs[0]["witness"]["defect_upper_bits"]=="3cb0000000000000"
            assert repairs[0]["decision_within"] and repairs[0]["decision_strict_descent"]
    (out/"summary.json").write_text(json.dumps(summary,indent=2)+"\n")
    print(json.dumps(summary,indent=2))

if __name__=="__main__":
    main()
