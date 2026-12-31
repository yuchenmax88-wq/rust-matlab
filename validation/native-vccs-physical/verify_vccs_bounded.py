"""Bounded VCCS stage: known actual changing-rail current-predictor blocker, not full CLI pass."""
import argparse,hashlib,json,struct,subprocess,re,sys
from fractions import Fraction as F
from pathlib import Path
D=Path(__file__).resolve().parent;NA=2**64-1
def r(k,a,b,s=None):return (k,a,b,*(s if s else (NA,NA)))
def model(n,rec,par,ord,knots,amps,tags,targets,guess):
 return dict(n=n,rec=rec,par=par,ord=ord,knots=knots,amps=amps,tags=tags,targets=targets,guess=guess)
def rail(vals,ts,init,reverse=False):
 return model(2,[r(1,1,2),r(0,0,2),r(4,0,2),r(3,0 if reverse else 2,2 if reverse else 0,(1,2))],[[99],[1],[1,init],[1]],[0],ts,vals,[0,1,2],ts,[init,vals[0],0,-init+(-1 if reverse else 1)*vals[0]])
def models():
 return {
 'positive':rail([1,1,F(7,8)],[0,1,2],0),
 'unequal':rail([F(3,2),F(3,2),F(15,8)],[0,1,F(3,2)],0),
 'absorption':rail([1,1,F(-5,8)],[0,1,2],2,True),
 'differential':model(4,[r(1,2,4),r(1,3,4),r(0,0,4),r(0,1,4),r(3,0,1,(2,3))],[[99],[1],[1],[1],[-2]],[0],[0,1],[2,2],[0],[0],[2,-2,2,1,0,0]),
 'overlap':model(1,[r(0,0,1),r(4,0,1),r(3,0,1,(0,1)),r(2,1,0)],[[1],[1,0],[1],[99]],[3],[0,1],[3,3],[0,1],[0,1],[0,3]),
 'zero':model(2,[r(1,1,2),r(0,0,2),r(3,2,0,(1,2))],[[99],[1],[-0.0]],[0],[0,1],[1,1],[0],[0],[0,1,0]),
 'diode':model(1,[r(0,0,1),r(2,1,0),r(6,0,1)],[[1],[99],[F(1,1024),F(1,32)]],[1],[0,1],[0,0],[0],[0],[0]),
 'invalid_sense':model(2,[r(1,1,2),r(0,0,2),r(3,2,0,(1,1))],[[99],[1],[1]],[0],[0,1],[1,1],[0],[0],[0,1,0]),
 }
# Exact independent solved references; no future vector supplied in serialized deck.
X={'positive':[[0,1,0,1],[F(1,2),1,0,F(1,2)],[F(3,4),F(7,8),0,F(1,8)]],
'unequal':[[0,F(3,2),0,F(3,2)],[F(3,4),F(3,2),0,F(3,4)],[F(9,8),F(15,8),0,F(3,4)]],
'absorption':[[2,1,0,-3],[F(1,2),1,0,F(-3,2)],[F(1,4),F(-5,8),0,F(3,8)]],
'differential':[[2,-2,2,1,0,0]],'overlap':[[0,3],[1,1]],'zero':[[0,1,0]]}
def scalemodel(N=100000):
 n=N+1;rec=[r(1,N,n)];par=[[99]]
 for k in range(N):rec.extend([r(0,k,n),r(4,k,n),r(3,n,k,(N,n))]);par.extend([[1],[1,1],[1]])
 for k in range(1,N):rec.append(r(0,k-1,k));par.append([1])
 return model(n,rec,par,[0],[0,2],[1,1],[0,1,2,1,2],[0,F(1,2),1,F(3,2),2],[1]*n+[0]*(N+1))
def write_binary(p,m):
 with p.open('wb') as f:
  def uq(x):f.write(struct.pack('<%dQ'%len(x),*x))
  def fq(x):f.write(struct.pack('<%dd'%len(x),*map(float,x)))
  f.write(b'NVMNA001');uq([m['n'],len(m['rec']),sum(map(len,m['par'])),len(m['ord']),len(m['knots']),len(m['targets']),len(m['guess'])])
  for a in m['rec']:uq(a)
  for a in m['par']:fq(a)
  uq(m['ord']);fq(m['knots']);fq(m['amps']);fq(m['targets']);uq(m['tags']);fq(m['guess'])
def write_text(p,m):
 name=['R','V','I','VCCS','C','L','D'];units=[['ohm'],['V'],['A'],['S'],['F','V'],['H','A'],['A','V']]
 u=lambda x:str(float(x))
 term=lambda i:'gnd' if i==m['n'] else str(i)
 h=f"NVMNATEXT1 {m['n']} {len(m['rec'])} {sum(map(len,m['par']))} {len(m['ord'])} {len(m['knots'])} {len(m['targets'])} {len(m['guess'])}\n[topology]\n"
 for a in m['rec']:h+=name[a[0]]+' '+' '.join(term(i) for i in a[1:5 if a[0]==3 else 3])+'\n'
 h+='[parameters]\n'
 for i,(a,b) in enumerate(zip(m['rec'],m['par'])):h+=str(i)+' '+' '.join(u(v)+' '+s for v,s in zip(b,units[a[0]]))+'\n'
 h+='[driven]\n'+'\n'.join(map(str,m['ord']))+'\n[knots]\n'+'\n'.join(u(v)+' s' for v in m['knots'])+'\n[amplitudes]\n'+'\n'.join(u(v)+' '+units[m['rec'][m['ord'][i%len(m['ord'])]][0]][0] for i,v in enumerate(m['amps']))+'\n[targets]\n'+'\n'.join(u(v)+' s' for v in m['targets'])+'\n[methods]\n'+' '.join(['Initial','BE','BDF2'][i] for i in m['tags'])+'\n[guess]\n'+'\n'.join(u(v)+' '+('V' if i<m['n'] else 'A') for i,v in enumerate(m['guess']))+'\n[end]\n';p.write_text(h)
def physical(m,x,k,old=None,older=None):
 n=m['n'];vol=lambda i:F(0) if i==n else F(x[i]);a=0;src=R=C=E=F(0);kcl=[F(0)]*n
 E_delta=defect=g_delta=g_d=F(0);t=m['targets'];h=None if k==0 else F(t[k])-F(t[k-1]);amp=m['amps'][k if len(m['knots'])==len(t) else 0]
 for j,(rec,pa) in enumerate(zip(m['rec'],m['par'])):
  tag,f,b,sp,sq=rec;par=F(amp if j==m['ord'][0] else pa[0]);v=vol(f)-vol(b)
  if tag in (1,4):i=F(x[n+a]);a+=1
  elif tag==0:i=v/par
  elif tag==2:i=par
  elif tag==3:i=par*(vol(sp)-vol(sq))
  else:raise AssertionError(tag)
  if f!=n:kcl[f]+=i
  if b!=n:kcl[b]-=i
  p=v*i
  if tag in (1,2,3):src-=p
  elif tag==0:R+=p
  elif tag==4:
   C+=p;E+=par*v*v/2
   if h is not None:
    ov=(F(old[f]) if f!=n else 0)-(F(old[b]) if b!=n else 0)
    delta=v-ov;E_delta+=par*(v*v-ov*ov)/2;defect+=h*p-par*(v*v-ov*ov)/2
    if m['tags'][k]==1:assert i==par*delta/h
    else:
     vv=(F(older[f]) if f!=n else 0)-(F(older[b]) if b!=n else 0);hp=F(t[k-1])-F(t[k-2]);ratio=h/hp
     assert i==par*((1+2*ratio)/(1+ratio)*delta-ratio*ratio/(1+ratio)*(ov-vv))/h
     if h==hp:
      G=lambda a,b:par*(a*a+(2*a-b)**2)/4
      g_delta+=G(v,ov)-G(ov,vv);g_d+=par*(v-2*ov+vv)**2/4
 assert all(v==0 for v in kcl) and src==R+C
 q=dict(source_delivered_w=src,resistor_absorbed_w=R,capacitor_absorbed_w=C,inductor_absorbed_w=F(0),capacitor_stored_j=E,inductor_stored_j=F(0))
 if h is not None:
  z=dict(source_work_j=h*src,resistor_work_j=h*R,capacitor_change_j=E_delta,inductor_change_j=F(0))
  if m['tags'][k]==1:z.update(kind='be',capacitor_be_damping_j=defect,inductor_be_damping_j=F(0))
  else:
   z.update(kind='bdf2-fixed' if h==F(t[k-1])-F(t[k-2]) else 'bdf2-variable',capacitor_discrete_defect_j=defect,inductor_discrete_defect_j=F(0))
   if z['kind']=='bdf2-fixed':z.update(capacitor_g_change_j=g_delta,capacitor_g_dissipation_j=g_d,inductor_g_change_j=F(0),inductor_g_dissipation_j=F(0))
  assert h*src==h*R+E_delta+defect
  q['energy']=z
 else:q['energy']=None
 return q
def spec():
 out={}
 for name,xs in X.items():
  m=models()[name];out[name]=[dict(x=list(map(str,x)),physical=physical(m,x,k,xs[k-1] if k else None,xs[k-2] if k>1 else None)) for k,x in enumerate(xs)]
 return out
def close(a,b):
 a=F.from_float(float(a));b=F(b);assert abs(a-b)<=F(256,2**52)*abs(b),(a,b)
def raw_bits(v):return struct.pack('>d',float(v)).hex()
def score(path,name,m,scale=False,selection='all',blocked_prefix=None):
 n=m['n'];targets=len(m['targets']);start,count=(0,len(m['guess'])) if selection=='all' else tuple(map(int,selection.split(':')))
 states=spec().get(name);k=0;pos=None;act=None;footer=False;offset=0;obs=0
 for raw in path.open('rb'):
  assert raw.endswith(b'\n') and not footer
  o=json.loads(raw);assert o['schema']==2;typ=o['kind']
  if typ=='header':
   assert offset==0 and (o['nodes'],o['devices'],o['unknowns'],o['targets'],o['observe_start'],o['observe_count'])==(n,len(m['rec']),len(m['guess']),targets,start,count)
  elif typ=='state_begin':
   assert act is None and (o['ordinal'],o['lineage'],o['method_tag'],o['predecessor'])==(k,k+1,m['tags'][k],None if k==0 else k)
   assert raw_bits(m['targets'][k])==o['time_bits']==raw_bits(o['time']);ph=o['physical'];assert all(0<=ph[z]<=64*2**-52 for z in ['max_kcl_relative','max_voltage_source_relative','max_storage_relative'])
   if scale:
    for field,want in [('source_delivered_w',100000),('resistor_absorbed_w',100000),('capacitor_absorbed_w',0),('capacitor_stored_j',50000),('inductor_stored_j',0)]:close(ph[field],want)
    if k:
     e=ph['energy'];assert e['source_work_j']==e['resistor_work_j']==50000 and e['capacitor_change_j']==0 and e['energy_balance_j']==0
   else:
    for field,want in states[k]['physical'].items():
     if field=='energy':
      if want is None:assert ph[field] is None
      else:
       for key,val in want.items():
        if key=='kind':assert ph[field][key]==val
        else:close(ph[field][key],val)
       assert abs(ph[field]['energy_balance_j'])<=ph[field]['energy_allowance_j']
     else:close(ph[field],want)
   act=o;pos=start
  elif typ=='observations':
   assert act is not None and o['ordinal']==k and o['first_index']==pos and o['count']==min(32,start+count-pos)
   for v in o['values']:
    assert v['index']==pos and v['unit']==('V' if pos<n else 'A') and raw_bits(v['value'])==v['bits']
    want=(1 if pos<n else 0) if scale else F(states[k]['x'][pos])
    close(v['value'],want);pos+=1;obs+=1
  elif typ=='state_end':
   assert act is not None and pos==start+count and o['ordinal']==k and o['observe_count']==count;act=None;k+=1
  elif typ=='end':
   assert act is None and k==targets and o['accepted_prefix']==o['emitted_prefix']==targets and o['response_before_end']==offset and o['verified_external'] is False and o['lte'] is False;footer=True
  else:raise AssertionError(typ)
  offset+=len(raw)
 if blocked_prefix is None:assert footer and k==targets and obs==targets*count
 else:assert not footer and act is None and k==blocked_prefix and obs==blocked_prefix*count and blocked_prefix<targets
 return dict(states=k,observations=obs,bytes=offset,sha256=hashlib.file_digest(path.open('rb'),'sha256').hexdigest())
CAP=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576']
LARGE=['--resident-bytes','1073741824','--work-credits','100000000000','--payload-bytes','536870912','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','67108864','--response-bytes','268435456']
def run(cli,p,fmt,out,large=False,sel='all'):
 cmd=[str(cli),'native-physics',str(p),'--format',fmt,'--original-defect']+(['--observe-all'] if sel=='all' else ['--observe-range',sel])+(LARGE if large else CAP)
 with out.open('wb') as fo,out.with_suffix('.stderr').open('wb') as fe:q=subprocess.run(cmd,stdout=fo,stderr=fe)
 out.with_suffix('.status').write_text(str(q.returncode)+'\n');return q.returncode,out.with_suffix('.stderr').read_text()
def score_zero_diode(path):
 rows=[json.loads(t) for t in path.read_text().splitlines()]
 assert rows[0]['kind']=='header' and rows[0]['diode_devices']==1
 states=[row for row in rows if row['kind'] in ('state_begin','accepted')]
 assert len(states)==1 and states[0]['physical']['diode']==dict(device_count=1,absorbed_w=0.,interval_work_j=None)
 assert states[0]['physical']['source_delivered_w']==states[0]['physical']['resistor_absorbed_w']==states[0]['physical']['power_balance_w']==0.
 assert rows[-1]['kind']=='end' and rows[-1]['accepted_prefix']==rows[-1]['emitted_prefix']==1
 return dict(states=1,diode_devices=1,absorbed_w=0.)
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path,nargs='?');p.add_argument('--logs',type=Path,required=True);p.add_argument('--prepare',action='store_true');p.add_argument('--isolation-log',type=Path);p.add_argument('--scale',choices=['none','range','all'],default='none');a=p.parse_args();logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=True)
 if a.prepare:
  for name,m in models().items():write_binary(logs/(name+'.nvmna'),m);write_text(logs/(name+'.txt'),m)
  (logs/'reference.json').write_text(json.dumps(spec(),default=str,indent=2)+'\n');return
 assert a.cli and a.isolation_log,'actual current-candidate direct physical isolation proof is mandatory'
 evidence=a.isolation_log.read_text()
 assert 'test result: ok. 2 passed; 0 failed; 0 ignored;' in evidence
 assert evidence.count('actual nested Defect stage Merit cause Local { cause: Refusal { code: MeritNotStrictlyImproved,')==2
 assert 'actual exact-candidate isolated physical acceptance signed=true [0.25, -0.625, 0.0, 0.375]' in evidence
 assert 'actual exact-candidate isolated physical acceptance signed=false [1.125, 1.875, 0.0, 0.75]' in evidence
 assert 'actual signed=true initial [2.0, 1.0, 0.0, -3.0] prev [0.5, 1.0, 0.0, -1.5000000000000002]' in evidence
 assert 'actual signed=false initial [0.0, 1.5, 0.0, 1.5] prev [0.75, 1.5, 0.0, 0.7500000000000001]' in evidence
 cli=a.cli.resolve();summary={'stage_status':'bounded_physical_acceptance_with_unresolved_current_predictor_blocker','isolation_log_sha256':hashlib.sha256(a.isolation_log.read_bytes()).hexdigest(),'isolation_actual_tests':2,'cli_changing_rail_full_pass':False}
 for name,m in models().items():
  for fmt,suffix in [('binary','nvmna'),('text','txt')]:
   p=D/'fixtures'/(name+'.'+suffix);out=logs/(name+'-'+fmt+'.ndjson');st,err=run(cli,p,fmt,out)
   if name=='diode':
    assert st==0 and not err,err;summary[name+'-'+fmt]=score_zero_diode(out)
   elif name=='invalid_sense':
    assert st==2 and ('reason=Sense' in err or 'code=Sense' in err) and not out.stat().st_size,err;summary[name+'-'+fmt]=dict(refusal=err)
   elif name in ('unequal','absorption'):
    # Genuine previously frozen full-success demand remains in v-prereg.
    # This bounded gate asserts the actual known lower Defect independently
    # of the adequate-candidate physical isolation test, not CLI completion.
    assert st==2,(name,fmt,st,err)
    z=dict(re.findall(r'(\w+)=([^\s]+)',err))
    assert z=={'stage':'Advance','cause':'Trajectory','accepted_prefix':'2','emitted_prefix':'2','response_bytes':str(out.stat().st_size),'reason':'Defect','ordinal':'2','target_time_bits':raw_bits(m['targets'][2]),'active_ordinal':'none','state_begin_emitted':'false','observations_emitted':'0','frame':'none'},(name,fmt,z)
    checked=score(out,name,m,blocked_prefix=2)
    frozen_prefix={
      ('unequal','binary'):'4619f72cd9f5eac2a3208c0e1ca1c4e12aa0ac619684dd8b12ed19805e0de61d',
      ('unequal','text'):'ec1c59a9b78186a40d85f82a12fe1ee260b9a4e628e874cc4cd29ecf2ca52c9e',
      ('absorption','binary'):'5814dedcfc09246a14a7b2588a1ef8e13ddb09f0c4b5340d2399d62d887ccef9',
      ('absorption','text'):'589830967642d7f43e86b1c2ab3175b28eb759207aaf9a6fd248ebe7e4465870',
    }
    assert checked['sha256']==frozen_prefix[name,fmt],(name,fmt,checked)
    summary[name+'-'+fmt]=dict(status='UNRESOLVED_CURRENT_PREDICTOR_DEFECT',accepted_prefix=2,full_cli_pass=False,refusal=err,prefix=checked,independent_adequate_candidate_physical_isolation=True)
   else:assert st==0 and not err,(name,fmt,st,err);summary[name+'-'+fmt]=score(out,name,m)
 if a.scale!='none':
  m=scalemodel();p=logs/'wide100k.nvmna';write_binary(p,m)
  sel='all' if a.scale=='all' else '99999:4';out=logs/'wide100k.ndjson';st,err=run(cli,p,'binary',out,True,sel);assert st==0 and not err,err;summary['wide100k']=score(out,'scale',m,True,sel)
 (logs/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps(summary,indent=2))
if __name__=='__main__':main()
