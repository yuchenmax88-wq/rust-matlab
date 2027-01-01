"""Independent exact voltage-dependency graph oracle for authored SI devices.
DFS connected components, component-set rank labels for deterministic root IDs.
No product matrix or solver consulted."""
from pathlib import Path
from fractions import Fraction as F
import json
D=Path(__file__).parent
X=2**64-1
ALL=['Static','Initial','BackwardEuler','Bdf2','Event'];TRANS=ALL[1:]
def dev(tag,f,t,p,s=X,q=X):return ([tag,f,t,s,q],p)
topologies=[
 ('R',1,[dev(0,0,1,[2])],ALL),
 ('G_positive',1,[dev(10,0,1,[F(1,2)])],ALL),
 ('G_positive_zero',1,[dev(10,0,1,[0])],ALL),
 ('G_negative_zero',1,[dev(10,0,1,[-0.0])],ALL),
 ('V',1,[dev(1,0,1,[0])],ALL),
 ('I_no_reference',1,[dev(2,1,0,[0])],ALL),
 ('diode',1,[dev(6,0,1,[1,1])],ALL),
 ('C_all_modes',1,[dev(4,0,1,[1,0])],TRANS),
 ('L_fixed_current_modes',1,[dev(5,0,1,[1,0])],TRANS),
 ('VCCS_sense_only',2,[dev(3,1,2,[-2],0,2)],ALL),
 ('VCCS_zero_gain',2,[dev(3,1,2,[-0.0],0,2)],ALL),
 ('VCVS_output_and_sense',2,[dev(7,1,2,[-2],0,2)],ALL),
 ('VCVS_zero_gain',2,[dev(7,1,2,[0],0,2)],ALL),
 ('CCVS_self_current_output',1,[dev(9,0,1,[0],0)],ALL),
 ('CCCS_no_reference',2,[dev(1,0,2,[0]),dev(8,1,2,[1],0)],ALL),
 ('R_island_open_ground_current',2,[dev(0,0,1,[1]),dev(10,1,2,[0]),dev(2,2,0,[0])],ALL),
 ('G0_controls_and_grounded_C',3,[dev(10,0,3,[-0.0]),dev(7,1,3,[2],0,1),dev(4,2,1,[1,0]),dev(3,2,3,[0],0,3)],TRANS),
 ('rank_ties_redundant',4,[dev(0,2,3,[1]),dev(0,0,1,[1]),dev(0,3,1,[1]),dev(0,2,4,[1]),dev(0,1,4,[1])],ALL),
 ('nonminimal_root',4,[dev(0,1,2,[1]),dev(0,2,3,[1]),dev(0,0,3,[1]),dev(0,1,4,[1])],ALL),
]
def edges(records,mode):
 for r,p in records:
  tag,f,t,s,q=r
  if tag in [0,1,4,6,7,9] or (tag==10 and p[0]!=0) or (tag==5 and mode in ['BackwardEuler','Bdf2']):yield f,t
  if tag in [3,7] and p[0]!=0:yield s,q
def model(n,records,mode):
 es=list(edges(records,mode));adj=[set() for _ in range(n+1)]
 for a,b in es:adj[a].add(b);adj[b].add(a)
 seen={n};stack=[n]
 while stack:
  for q in adj[stack.pop()]-seen:seen.add(q);stack.append(q)
 first=next((i for i in range(n) if i not in seen),None)
 # Independent explicit component sets carry root labels + rank values.
 # No parent pointer tree/path compression implementation in this oracle.
 comps=[({i},i,0) for i in range(n+1)];merges=0
 for a,b in es:
  x=next(c for c in comps if a in c[0]);y=next(c for c in comps if b in c[0])
  if x==y:continue
  if (x[2],-x[1])<(y[2],-y[1]):x,y=y,x
  comps.remove(x);comps.remove(y);comps.append((x[0]|y[0],x[1],x[2]+int(x[2]==y[2])));merges+=1
 ground=next(c[1] for c in comps if n in c[0]);comp=None if first is None else next(c[1] for c in comps if first in c[0])
 return dict(records=len(records),open=sum(r[0]==10 and p[0]==0 for r,p in records),edges=len(es),merged=merges,checked=n if first is None else first+1,ground=ground,node=first,component=comp)
out=[]
for name,n,records,modes in topologies:
 for mode in modes:
  r=model(n,records,mode);t=[w for row,_ in records for w in row];p=[float(x) for _,params in records for x in params];branches=sum(row[0] in [1,4,5,7,9] for row,_ in records)
  out.append(dict(name=name+'_'+mode,n=n,mode=mode,topology=t,params=p,unknowns=n+branches,**r))
(D/'reference.json').write_text(json.dumps(out,indent=2)+'\n')
def op(v):return 'None' if v is None else f'Some({v})'
def sl(v):
 return '&['+','.join('X' if x==X else str(x) for x in v)+']'
def fs(v):
 return '&['+','.join(repr(x) for x in v)+']'
rs=['// Independent authored device graph/DFS oracle and component rank labels.','const CASES:&[Case]=&[']
for c in out:
 parts=[f'name:"{c["name"]}"',f'n:{c["n"]}',f'mode:Method::{c["mode"]}',f't:{sl(c["topology"])}',f'p:{fs(c["params"])}',f'unknowns:{c["unknowns"]}']
 parts.extend(f'{k}:{c[k]}' for k in ['records','open','edges','merged','checked','ground'])
 parts.extend(f'{k}:{op(c[k])}' for k in ['node','component'])
 rs.append('Case{'+','.join(parts)+'},')
rs.append('];')
(D/'reference.rs').write_text('\n'.join(rs)+'\n')
print('exact fixture cases',len(out),'referenced',sum(c['node'] is None for c in out),'floating',sum(c['node'] is not None for c in out))
