"""OFFLINE independent physics oracle. Takes one fresh output folder, no native executable."""
from pathlib import Path
import sys,json,csv,hashlib
from decimal import Decimal as D
F=Path(__file__).resolve().parent/'fixtures/g3_diode_bank';sys.path.insert(0,str(F))
h=lambda b:hashlib.sha256(b).hexdigest()
assert h((F/'frozen.sha256').read_bytes())=='c321d07af1d8e4b3ece7f5337e557c86162ac3277722d53c0548785315203939'
for item in (F/'frozen.sha256').read_text().splitlines():
 H,n=item.split();assert h((F/n).read_bytes())==H
import oracle
out=Path(sys.argv[1]);out.mkdir();manifest={}
for name in oracle.P:
 low=oracle.reference(name,512,'rk');high=oracle.reference(name,1024,'rk')
 diff=max(abs(a-b) for x,y in zip(low,high,strict=True) for col in ('x','u') for a,b in zip(x[col],y[col]));assert diff<D('2e-10'),(name,diff)
 for n in (8,32,128):
  be=oracle.reference(name,n,'be');exact=high[::128//n];rows=[]
  for c,v in zip(exact,be,strict=True):
   assert c['t']==v['t'];k=len(v['x']);labels=['C1_V','L1_A'] if k==2 else ['C1_V','C2_V','L1_A']
   row={'t':str(v['t']),'tick':v['tick'],'mem':str(v['mem']),'energy':str(v['energy'])}
   for j,label in enumerate(labels):
    row['x_'+label]=str(v['x'][j]);row['continuous_'+label]=str(c['x'][j]);row['u_'+str(j)]=str(v['u'][j]);row['prior_'+str(j)]=str(v['old'][j])
   for side in ('left','right'):
    src,res,sem=v[side];row[side+'_source_W']=str(src);row[side+'_resistor_W']=str(res)
    for j,triplet in enumerate(sem):
     for unit,value in zip(('V','A','W'),triplet):row[side+'_D'+str(j+1)+'_'+unit]=str(value)
   rows.append(row)
  tag=f'{name}-{n}';p=out/(tag+'.csv')
  with p.open('w') as fd:
   w=csv.DictWriter(fd,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
  manifest[tag]=dict(rows=len(rows),sha=h(p.read_bytes()),max_RK4_refinement_state_or_command_SI=str(diff))
 (out/'partial.json').write_text(json.dumps(manifest,indent=2)+'\n')
(out/'summary.json').write_text(json.dumps(manifest,indent=2)+'\n');(out/'partial.json').unlink()
print(json.dumps(dict(cases=len(manifest),max_refinement_SI=max(float(v['max_RK4_refinement_state_or_command_SI']) for v in manifest.values()))))
