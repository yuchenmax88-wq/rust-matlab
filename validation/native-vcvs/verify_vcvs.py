"""Independent VCVS rational circuit fixtures and actual native CLI scorer.
No product parser, solver, tolerance tables, or candidate source import.
"""
import argparse,hashlib,json,struct,subprocess
from fractions import Fraction as F
from pathlib import Path
D=Path(__file__).resolve().parent;NA=2**64-1
CAP=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576']
LARGE=['--resident-bytes','1073741824','--work-credits','100000000000','--payload-bytes','536870912','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','67108864','--response-bytes','268435456']
POLICY='exact-original-projected-defect-refinement';REL=F(64,2**52)
def r(tag,a,b,s=None):return (tag,a,b,*(s if s else (NA,NA)))
def model(n,rec,par,order,knots,amps,tags,targets,guess):
 return dict(n=n,rec=rec,par=par,ord=order,knots=knots,amps=amps,tags=tags,targets=targets,guess=guess)
def fixed(g,v,R=2):
 return model(2,[r(1,1,2),r(7,0,2,(1,2)),r(0,0,2)],[[99],[g],[R]],[0],[0,1],[v,v],[0],[0],[g*v,v,0,-F(g)*F(v)/R])
def mixed(v,tags,ts):
 return model(2,[r(1,1,2),r(7,0,2,(1,2)),r(0,0,2),r(4,0,2),r(5,0,2)],[[99],[1],[1],[1,0],[1,0]],[0],ts,v,tags,ts,[0,0,0,0,0,0])
def models():
 p=fixed(F(3,2),2)
 return {
  'positive':p,
  'negative':fixed(-2,F(3,2)),
  'negative_zero':fixed(-0.0,3),
  # Floating independent sense source between n2 and n3; symmetric load
  # anchors both voltages. Output also floating between n0,n1 with loads.
  'differential':model(4,[r(1,2,3),r(7,0,1,(2,3)),r(0,0,4),r(0,1,4),r(0,2,4),r(0,3,4)],[[99],[-2],[1],[1],[1],[1]],[0],[0,1],[2,2],[0],[0],[-2,2,1,-1,-1,2]),
  # Vout=2*(Vout−Vs) -> Vout=2*Vs; overlapping stamp terms must add.
  'overlap':model(2,[r(1,1,2),r(7,0,2,(0,1)),r(0,0,2)],[[99],[2],[1]],[0],[0,1],[1,1],[0],[0],[2,1,0,-2]),
  # I source injects 3 A, R absorbs 2 A, VCVS absorbs 1 A (2 W).
  'absorb':model(2,[r(1,1,2),r(7,0,2,(1,2)),r(0,0,2),r(2,2,0)],[[99],[2],[1],[3]],[0],[0,1],[1,1],[0],[0],[2,1,0,1]),
  'mixed_fixed':mixed([0,2,5,1],[0,1,2,2],[0,1,2,3]),
  'mixed_unequal':mixed([0,2,3],[0,1,2],[0,1,F(3,2)]),
  'invalid_sense':{**p,'rec':[r(1,1,2),r(7,0,2,(1,1)),r(0,0,2)]},
  'invalid_output':{**p,'rec':[r(1,1,2),r(7,0,0,(1,2)),r(0,0,2)]},
  'invalid_drive':{**p,'ord':[1],'amps':[1,1]},
 }
def derivative(y,p,k,m,o=None):
 h=F(m['targets'][k])-F(m['targets'][k-1]);delta=F(y)-F(p)
 if m['tags'][k]==1:return delta/h
 hp=F(m['targets'][k-1])-F(m['targets'][k-2]);ratio=h/hp
 return ((1+2*ratio)/(1+ratio)*delta-ratio*ratio/(1+ratio)*(F(p)-F(o)))/h
def trajectory(m,name):
 if name.startswith('invalid'):return []
 if not name.startswith('mixed'):return [[F(j) for j in m['guess']]]
 out=[[F(j) for j in m['guess']]]
 for k,amp in enumerate(m['amps'][1:],1):
  v=F(amp);prev=out[-1];older=out[-2] if k>1 else None
  C=derivative(v,prev[0],k,m,older[0] if older else None)
  h=F(m['targets'][k])-F(m['targets'][k-1])
  if m['tags'][k]==1:L=prev[5]+h*v
  else:
   hp=F(m['targets'][k-1])-F(m['targets'][k-2]);ratio=h/hp
   L=prev[5]+(h*v+ratio*ratio/(1+ratio)*(prev[5]-older[5]))/((1+2*ratio)/(1+ratio))
  out.append([v,v,F(0),-v-C-L,C,L])
 return out
def physical(m,x,k,prev=None,older=None):
 n=m['n'];vol=lambda x,i:F(0) if i==n else F(x[i]);branch=n;kcl=[F(0)]*n
 p={'source_delivered_w':F(0),'resistor_absorbed_w':F(0),'capacitor_absorbed_w':F(0),'inductor_absorbed_w':F(0),'capacitor_stored_j':F(0),'inductor_stored_j':F(0)}
 tag_names={4:'capacitor',5:'inductor'};h=None if not k else F(m['targets'][k])-F(m['targets'][k-1]);fixed=k>1 and h==F(m['targets'][k-1])-F(m['targets'][k-2]);storage={}
 for j,(rec,pa) in enumerate(zip(m['rec'],m['par'])):
  tag,a,b,s,t=rec;v=vol(x,a)-vol(x,b)
  par=F(m['amps'][k if len(m['knots'])==len(m['targets']) else 0] if j==m['ord'][0] else pa[0])
  if tag in (1,4,5,7):i=F(x[branch]);branch+=1
  elif tag==0:i=v/par
  elif tag==2:i=par
  else:raise AssertionError(tag)
  if tag==1:assert v==par
  if tag==7:assert v==par*(vol(x,s)-vol(x,t))
  if a!=n:kcl[a]+=i
  if b!=n:kcl[b]-=i
  w=v*i
  if tag in (1,2,7):p['source_delivered_w']-=w
  elif tag==0:p['resistor_absorbed_w']+=w
  else:
   name=tag_names[tag];y=v if tag==4 else i
   p[name+'_absorbed_w']+=w;p[name+'_stored_j']+=par*y*y/2
   if k:
    py=(vol(prev,a)-vol(prev,b)) if tag==4 else F(prev[branch-1])
    oy=((vol(older,a)-vol(older,b)) if tag==4 else F(older[branch-1])) if older else None
    assert (i if tag==4 else v)==par*derivative(y,py,k,m,oy)
    change=par*(y*y-py*py)/2;defect=h*w-change
    gchange=gdiss=F(0)
    if m['tags'][k]==2 and fixed:
     G=lambda q,z:par*(q*q+(2*q-z)**2)/4
     gchange=G(y,py)-G(py,oy);gdiss=par*(y-2*py+oy)**2/4
    storage[name]=(change,defect,gchange,gdiss)
   else:assert y==F(pa[1])
 assert branch==len(x) and all(a==0 for a in kcl)
 assert p['source_delivered_w']==p['resistor_absorbed_w']+p['capacitor_absorbed_w']+p['inductor_absorbed_w']
 if not k:p['energy']=None
 else:
  e=dict(kind='be' if m['tags'][k]==1 else ('bdf2-fixed' if fixed else 'bdf2-variable'),source_work_j=h*p['source_delivered_w'],resistor_work_j=h*p['resistor_absorbed_w'])
  for name in ('capacitor','inductor'):
   change,defect,gchange,gdiss=storage.get(name,(F(0),)*4)
   e[name+'_change_j']=change
   e[name+('_be_damping_j' if e['kind']=='be' else '_discrete_defect_j')]=defect
   if e['kind']=='bdf2-fixed':e.update({name+'_g_change_j':gchange,name+'_g_dissipation_j':gdiss})
  assert h*p['source_delivered_w']==h*p['resistor_absorbed_w']+sum(a+b for a,b,_,_ in storage.values())
  p['energy']=e
 return p
def spec():
 out={}
 for name,m in models().items():
  xs=trajectory(m,name)
  if xs:out[name]=[dict(x=list(map(str,x)),physical=physical(m,x,k,xs[k-1] if k else None,xs[k-2] if k>1 else None)) for k,x in enumerate(xs)]
 return out
def write_binary(p,m):
 with p.open('wb') as f:
  def uq(x):f.write(struct.pack('<%dQ'%len(x),*x))
  def fq(x):f.write(struct.pack('<%dd'%len(x),*map(float,x)))
  f.write(b'NVMNA001');uq([m['n'],len(m['rec']),sum(map(len,m['par'])),len(m['ord']),len(m['knots']),len(m['targets']),len(m['guess'])])
  for a in m['rec']:uq(a)
  for a in m['par']:fq(a)
  uq(m['ord']);fq(m['knots']);fq(m['amps']);fq(m['targets']);uq(m['tags']);fq(m['guess'])
def write_text(p,m,invalid_unit=False):
 name={0:'R',1:'V',2:'I',4:'C',5:'L',7:'VCVS'};units={0:['ohm'],1:['V'],2:['A'],4:['F','V'],5:['H','A'],7:['1']}
 u=lambda v:str(float(v));term=lambda i:'gnd' if i==m['n'] else str(i)
 h=f"NVMNATEXT1 {m['n']} {len(m['rec'])} {sum(map(len,m['par']))} {len(m['ord'])} {len(m['knots'])} {len(m['targets'])} {len(m['guess'])}\n[topology]\n"
 for a in m['rec']:h+=name[a[0]]+' '+' '.join(term(i) for i in a[1:5 if a[0]==7 else 3])+'\n'
 h+='[parameters]\n'
 for i,(a,b) in enumerate(zip(m['rec'],m['par'])):
  uu=['V'] if invalid_unit and a[0]==7 else units[a[0]]
  h+=str(i)+' '+' '.join(u(v)+' '+z for v,z in zip(b,uu))+'\n'
 h+='[driven]\n'+'\n'.join(map(str,m['ord']))+'\n[knots]\n'+'\n'.join(u(v)+' s' for v in m['knots'])+'\n[amplitudes]\n'+'\n'.join(u(v)+' '+units[m['rec'][m['ord'][i%len(m['ord'])]][0]][0] for i,v in enumerate(m['amps']))+'\n[targets]\n'+'\n'.join(u(v)+' s' for v in m['targets'])+'\n[methods]\n'+' '.join(['Initial','BE','BDF2'][i] for i in m['tags'])+'\n[guess]\n'+'\n'.join(u(v)+' '+('V' if i<m['n'] else 'A') for i,v in enumerate(m['guess']))+'\n[end]\n';p.write_text(h)
def scale_model(N=100000):
 n=N+1;rec=[r(1,N,n)];par=[[99]]
 for k in range(N):rec.extend([r(7,k,n,(N,n)),r(0,k,n)]);par.extend([[1],[1]])
 for k in range(1,N):rec.append(r(0,k-1,k));par.append([1])
 return model(n,rec,par,[0],[0,2],[1,1],[0,1,2],[0,1,2],[1]*n+[0]+[-1]*N)
def sha(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def bits(x):return struct.pack('>d',float(x)).hex()
def close(a,b):
 a=F.from_float(float(a));b=F(b);assert abs(a-b)<=F(256,2**52)*abs(b),(a,b)
def actual_equations(m,x,k):
 n=m['n'];a=n;v=lambda i:F(0) if i==n else F.from_float(x[i]);kcl=[[] for _ in range(n)]
 for j,(rec,pa) in enumerate(zip(m['rec'],m['par'])):
  tag,f,t,s,z=rec;y=v(f)-v(t);p=F(m['amps'][k if len(m['knots'])==len(m['targets']) else 0] if j==m['ord'][0] else pa[0])
  if tag in (1,4,5,7):i=F.from_float(x[a]);a+=1
  else:i=y/p if tag==0 else p
  if tag in (1,7):
   want=p if tag==1 else p*(v(s)-v(z))
   assert abs(y-want)<=REL*(abs(y)+abs(want))*(1+F(4,2**52)),(j,y,want)
  if f!=n:kcl[f].append(i)
  if t!=n:kcl[t].append(-i)
 for j,kc in enumerate(kcl):
  assert abs(sum(kc))<=REL*sum(map(abs,kc))*(1+F(4,2**52)),(j,kc)
def score(path,m,refs,status,err,selection='all',scale=False):
 start,count=(0,len(m['guess'])) if selection=='all' else tuple(map(int,selection.split(':')))
 n=m['n'];targets=len(m['targets']);offset=0;k=0;pos=None;active=None;footer=False;vals=[];obs=0
 for line in path.open('rb'):
  o=json.loads(line);assert line.endswith(b'\n') and o['schema']==2 and not footer
  kind=o['kind']
  if kind=='header':
   assert offset==0 and (o['nodes'],o['devices'],o['unknowns'],o['targets'],o['observe_start'],o['observe_count'])==(n,len(m['rec']),len(m['guess']),targets,start,count)
   assert o['policy']['direction_profile']==POLICY
   assert o['policy']['relative_tolerance']==2e-14 and o['policy']['absolute_a']==1e-14 and o['policy']['absolute_v']==1e-14
  elif kind=='state_begin':
   assert active is None and (o['ordinal'],o['lineage'],o['method_tag'],o['predecessor'])==(k,k+1,m['tags'][k],None if not k else k)
   assert bits(o['time'])==o['time_bits']==bits(m['targets'][k])
   assert o['older']==(k-1 if m['tags'][k]==2 else None)
   ph=o['physical'];assert all(0<=ph[q]<=float(REL) for q in ('max_kcl_relative','max_voltage_source_relative','max_storage_relative'))
   if scale:
    ref=dict(source_delivered_w=100000,resistor_absorbed_w=100000,capacitor_absorbed_w=0,inductor_absorbed_w=0,capacitor_stored_j=0,inductor_stored_j=0)
    if k:
     assert ph['energy']['source_work_j']==ph['energy']['resistor_work_j']==100000 and ph['energy']['energy_balance_j']==0
   else:ref=refs[k]['physical']
   for q,w in ref.items():
    if q!='energy':close(ph[q],w)
    elif w is None:assert ph[q] is None
    else:
     for z,v in w.items():
      if z=='kind':assert ph[q][z]==v
      else:close(ph[q][z],v)
     assert abs(ph[q]['energy_balance_j'])<=ph[q]['energy_allowance_j'] and ph[q]['max_storage_energy_defect_j']<=ph[q]['energy_allowance_j']
     if 'max_g_identity_defect_j'in ph[q]:assert ph[q]['max_g_identity_defect_j']<=ph[q]['energy_allowance_j']
   assert abs(ph['power_balance_w'])<=float(REL)*sum(abs(ph[q]) for q in ('source_delivered_w','resistor_absorbed_w','capacitor_absorbed_w','inductor_absorbed_w'))
   active=o;pos=start;vals=[]
  elif kind=='observations':
   assert active is not None and o['ordinal']==k and o['first_index']==pos and o['count']==min(32,start+count-pos)
   for v in o['values']:
    assert v['index']==pos and v['unit']==('V' if pos<n else 'A') and bits(v['value'])==v['bits']
    want=(1 if pos<n else (0 if pos==n else -1)) if scale else refs[k]['x'][pos]
    close(v['value'],want);vals.append(v['value']);pos+=1;obs+=1
  elif kind=='state_end':
   assert active is not None and o['ordinal']==k and pos==start+count and o['observe_count']==count
   if not scale and selection=='all':actual_equations(m,vals,k)
   active=None;k+=1
  elif kind=='end':
   assert active is None and o['accepted_prefix']==o['emitted_prefix']==k==targets and o['response_before_end']==offset and not o['verified_external'] and not o['lte']
   footer=True
  else:raise AssertionError(kind)
  offset+=len(line)
 assert active is None and obs==k*count
 if status==0:assert footer and k==targets and not err
 else:
  assert status==2 and not footer and 0<k<targets
  assert f'accepted_prefix={k} emitted_prefix={k}' in err and f'ordinal={k}' in err and f'target_time_bits={bits(m["targets"][k])}' in err
  assert any('reason='+code+' ' in err for code in ('Defect','StorageLaw','VoltageSourceLaw','OriginalAudit')) and 'cause=Trajectory' in err
 return dict(status=status,accepted=k,observations=obs,complete=footer,stderr=err,sha256=sha(path),bytes=offset)
def run(cli,deck,fmt,output,selection='all',large=False):
 cmd=[str(cli),'native-physics',str(deck),'--format',fmt]+(['--observe-all'] if selection=='all' else ['--observe-range',selection])+(LARGE if large else CAP)
 with output.open('wb') as out,output.with_suffix('.stderr').open('wb') as er:r=subprocess.run(cmd,stdout=out,stderr=er)
 output.with_suffix('.status').write_text(str(r.returncode)+'\n')
 return r.returncode,output.with_suffix('.stderr').read_text()
def prepare(out):
 for name,m in models().items():write_binary(out/(name+'.nvmna'),m);write_text(out/(name+'.txt'),m)
 write_text(out/'invalid_unit.txt',models()['positive'],True)
 (out/'reference.json').write_text(json.dumps(spec(),default=str,indent=2)+'\n')
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path,nargs='?');p.add_argument('--prepare',type=Path);p.add_argument('--logs',type=Path);p.add_argument('--scale',choices=['none','range','all'],default='range');p.add_argument('--bounded-review',action='store_true');a=p.parse_args()
 if a.prepare:a.prepare.mkdir(parents=True,exist_ok=True);prepare(a.prepare);return
 assert a.cli and a.logs;logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=False);cli=a.cli.resolve();summary={};bounded=[]
 assert json.loads((D/'fixtures/reference.json').read_text())==json.loads(json.dumps(spec(),default=str))
 for name,m in models().items():
  scopes=['binary','text']
  for fmt in scopes:
   l=name+'-'+fmt;deck=D/'fixtures'/(name+('.nvmna' if fmt=='binary' else '.txt'));out=logs/(l+'.ndjson');st,err=run(cli,deck,fmt,out)
   if name.startswith('invalid'):
    assert st==2 and not out.stat().st_size and 'accepted_prefix=0 emitted_prefix=0' in err
    if name=='invalid_sense':assert 'reason=Sense' in err,err
    elif name=='invalid_output':assert 'reason=Port' in err,err
    else:
     if fmt=='binary':assert 'cause=Drive' in err and 'reason=UnsupportedDevice' in err,err
     else:assert 'stage=Table cause=TextCount' in err,err
    summary[l]=dict(typed_refusal=err,status=st)
   else:
    s=score(out,m,spec()[name],st,err);summary[l]=s
    if st!=0:
     assert name.startswith('mixed'),(name,err)
     bounded.append(l)
 # Text unit rejection must reach actual parameter role, not treat gain as volts.
 out=logs/'invalid-unit.ndjson';st,err=run(cli,D/'fixtures/invalid_unit.txt','text',out)
 assert st==2 and not out.stat().st_size and 'stage=Parameters cause=TextUnit' in err and 'accepted_prefix=0 emitted_prefix=0' in err,err;summary['invalid-unit']=dict(status=st,typed_refusal=err)
 if a.scale!='none':
  m=scale_model();deck=logs/'wide100k.nvmna';write_binary(deck,m)
  # Actual boundary rail/first VCVS branch plus final VCVS current independently.
  for sel in (['all'] if a.scale=='all' else ['99999:4','200001:1']):
   l='wide-'+sel.replace(':','_');out=logs/(l+'.ndjson');st,err=run(cli,deck,'binary',out,sel,True);assert st==0,err;summary[l]=score(out,m,None,st,err,sel,True)
 (logs/'summary.json').write_text(json.dumps(dict(results=summary,bounded=bounded,full_pass=not bounded),indent=2)+'\n')
 print('VCVS actual scoped results',len(summary),'typed legitimate dynamic refusals',bounded)
 if bounded and not a.bounded_review:raise SystemExit(3)
if __name__=='__main__':main()
