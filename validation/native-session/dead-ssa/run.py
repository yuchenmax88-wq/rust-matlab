#!/usr/bin/env python3
"""Supplement root-approved R2 dead SSA lifetime assertion; reuse frozen primary runner."""
from pathlib import Path
import importlib.util,sys
P=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('primary',P.parent/'run.py')
primary=importlib.util.module_from_spec(spec);spec.loader.exec_module(primary)
base=primary.check_success
def check_peak(g,w,raw,owners,counters,caps):
 base(g,w,raw,owners,counters,caps)
 primary.check(g['receipt']['resident_peak_bytes']==w['exact_peak'],('exact transient peak',g['receipt']['resident_peak_bytes'],w['exact_peak']))
primary.check_success=check_peak
primary.P=P
if __name__=='__main__':sys.exit(primary.main())
