"""Regenerate frozen, independent Decimal references without invoking RUAT."""
from pathlib import Path
import csv,hashlib,json,sys
f=Path(__file__).resolve().parent/'fixtures/g3_scheduled_bank';sys.path.insert(0,str(f));import oracle
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
for line in (f/'frozen.sha256').read_text().splitlines():
 h,n=line.split();assert sha(f/n)==h
out=Path(sys.argv[1]);out.mkdir();meta={}
for name in oracle.CASES:
 for n in (8,32,128):
  key=f'{name}_{n}';p=out/(key+'.csv');r=oracle.reference(name,n)
  with p.open('w',newline='') as w:
   writer=csv.DictWriter(w,fieldnames=list(r[0][0])+['continuous_C1_V','continuous_L1_A']);writer.writeheader()
   for be,ct in r:writer.writerow(dict(**be,continuous_C1_V=ct['state_C1_V'],continuous_L1_A=ct['state_L1_A']))
  meta[key]=dict(rows=len(r),sha=sha(p))
(out/'summary.json').write_text(json.dumps(meta,indent=2)+'\n');print(json.dumps(meta))
