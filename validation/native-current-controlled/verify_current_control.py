"""Independent current-controlled source rational circuit fixtures and actual native CLI scorer.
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
def fixed(tag,g,reverse=False):
 # CCCS precedes independently authored meter branch. CCVS itself owns the
 # first branch, so its forward current reference is ordinal 2, not device 2.
 n=3;meter=-2 if reverse else 2
 q=r(tag,n if tag==8 else 0,0 if tag==8 else n,(1 if tag==8 else 2,NA))
 rec=[q,r(0,0,n),r(0,1,2),r(1,1,n),r(1,n if reverse else 2,2 if reverse else n)]
 v=F(g)*meter
 guess=[v,2,0,-2,meter] if tag==8 else [v,2,0,-v,-2,meter]
 return model(n,rec,[[g],[1],[1],[99],[0]],[3],[0,1],[2,2],[0],[0],guess)
def mixed_rc(v,tags,ts):
 n=3;rec=[r(8,n,0,(1,NA)),r(0,0,n),r(0,1,2),r(1,1,n),r(1,2,n),r(4,0,n)]
 return model(n,rec,[[1],[1],[1],[99],[0],[1,0]],[3],ts,v,tags,ts,[0,0,0,0,0,0])
def mixed_rcl(v,tags,ts):
 n=3;rec=[r(1,1,n),r(1,2,n),r(9,0,n,(1,NA)),r(8,n,0,(1,NA)),r(0,1,2),r(0,0,n),r(4,0,n),r(5,0,n)]
 return model(n,rec,[[99],[0],[1],[F(1,2)],[1],[1],[1,0],[1,0]],[0],ts,v,tags,ts,[0,0,0,0,0,0,0,0])
def models():
 p=fixed(8,F(3,2));q=fixed(9,2)
 return {
  'cccs_positive':p,'cccs_negative':fixed(8,-2),'cccs_negative_zero':fixed(8,-0.0),'cccs_reverse':fixed(8,2,True),
  'ccvs_positive':q,'ccvs_negative':fixed(9,F(-3,2)),'ccvs_negative_zero':fixed(9,-0.0),'ccvs_reverse':fixed(9,2,True),
  # Self reference CCVS own current: v=2i, resistor v, current injection=3.
  'ccvs_self':model(1,[r(9,0,1,(0,NA)),r(0,0,1),r(2,1,0)],[[2],[1],[99]],[2],[0,1],[3,3],[0],[0],[2,1]),
  # CCCS senses CCVS own output branch (forward). v=2, imeter=2,
  # CCCS injects 1/2*i_ccvs and i_ccvs=−4. Its absorbed power is 4 W.
  'coupled_mixed':model(3,[r(8,3,0,(0,NA)),r(9,0,3,(2,NA)),r(0,0,3),r(0,1,2),r(1,1,3),r(1,2,3)],[[F(1,2)],[1],[1],[1],[99],[0]],[4],[0,1],[2,2],[0],[0],[2,2,0,-4,-2,2]),
  # Mutual CCVS branch references: v0=i1, v1=i0/2,
  # v0+i0=3, v1+i1=1 -> i0=4, i1=−1, v0=−1, v1=2.
  'coupled_ccvs':model(2,[r(9,0,2,(1,NA)),r(9,1,2,(0,NA)),r(0,0,2),r(0,1,2),r(2,2,0),r(2,2,1)],[[1],[F(1,2)],[1],[1],[99],[1]],[4],[0,1],[3,3],[0],[0],[-1,2,4,-1]),
  'mixed_rc_fixed':mixed_rc([0,2,3],[0,1,2],[0,1,2]),
  'mixed_rc_unequal':mixed_rc([0,2,F(5,2)],[0,1,2],[0,1,F(3,2)]),
  'mixed_rcl_fixed':mixed_rcl([0,2,5,1],[0,1,2,2],[0,1,2,3]),
  'mixed_rcl_unequal':mixed_rcl([0,2,3],[0,1,2],[0,1,F(3,2)]),
  'invalid_cccs_ref':{**p,'rec':[r(8,3,0,(2,NA)),*p['rec'][1:]]},
  'invalid_ccvs_ref':{**q,'rec':[r(9,0,3,(3,NA)),*q['rec'][1:]]},
  'invalid_max_ref':{**p,'rec':[r(8,3,0,(NA,NA)),*p['rec'][1:]]},
  'invalid_sentinel':{**p,'rec':[r(8,3,0,(1,0)),*p['rec'][1:]]},
  'invalid_output':{**q,'rec':[r(9,0,0,(2,NA)),*q['rec'][1:]]},
  'invalid_cccs_drive':{**p,'ord':[0],'amps':[1,1]},
  'invalid_ccvs_drive':{**q,'ord':[0],'amps':[1,1]},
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
  rail=F(amp);prev=out[-1];older=out[-2] if k>1 else None
  h=F(m['targets'][k])-F(m['targets'][k-1])
  if name.startswith('mixed_rc_'):
   # KCL v + C*dv/dt = I_meter. Solve directly for v.
   if m['tags'][k]==1:v=(h*rail+prev[0])/(1+h)
   else:
    hp=F(m['targets'][k-1])-F(m['targets'][k-2]);rho=h/hp
    alpha=(1+2*rho)/(1+rho);beta=rho*rho/(1+rho)
    v=(h*rail + alpha*prev[0]+beta*(prev[0]-older[0]))/(h+alpha)
   c=derivative(v,prev[0],k,m,older[0] if older else None)
   out.append([v,rail,F(0),-rail,rail,c]);continue
  v=rail
  c=derivative(v,prev[0],k,m,older[0] if older else None)
  if m['tags'][k]==1:l=prev[7]+h*v
  else:
   hp=F(m['targets'][k-1])-F(m['targets'][k-2]);ratio=h/hp
   l=prev[7]+(h*v+ratio*ratio/(1+ratio)*(prev[7]-older[7]))/((1+2*ratio)/(1+ratio))
  out.append([v,rail,F(0),-rail,rail,-v/2-c-l,c,l])
 return out
def physical(m,x,k,prev=None,older=None):
 n=m['n'];vol=lambda x,i:F(0) if i==n else F(x[i]);branch=n;kcl=[F(0)]*n
 p={'source_delivered_w':F(0),'resistor_absorbed_w':F(0),'capacitor_absorbed_w':F(0),'inductor_absorbed_w':F(0),'capacitor_stored_j':F(0),'inductor_stored_j':F(0)}
 tag_names={4:'capacitor',5:'inductor'};h=None if not k else F(m['targets'][k])-F(m['targets'][k-1]);fixed=k>1 and h==F(m['targets'][k-1])-F(m['targets'][k-2]);storage={}
 for j,(rec,pa) in enumerate(zip(m['rec'],m['par'])):
  tag,a,b,s,t=rec;v=vol(x,a)-vol(x,b)
  par=F(m['amps'][k if len(m['knots'])==len(m['targets']) else 0] if j==m['ord'][0] else pa[0])
  if tag in (1,4,5,9):i=F(x[branch]);branch+=1
  elif tag==8:i=par*F(x[n+s])
  elif tag==0:i=v/par
  elif tag==2:i=par
  else:raise AssertionError(tag)
  if tag==1:assert v==par
  if tag==9:assert v==par*F(x[n+s])
  if a!=n:kcl[a]+=i
  if b!=n:kcl[b]-=i
  w=v*i
  if tag in (1,2,8,9):p['source_delivered_w']-=w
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
 name={0:'R',1:'V',2:'I',4:'C',5:'L',8:'CCCS',9:'CCVS'};units={0:['ohm'],1:['V'],2:['A'],4:['F','V'],5:['H','A'],8:['1'],9:['ohm']}
 u=lambda v:str(float(v));term=lambda i:'gnd' if i==m['n'] else str(i)
 h=f"NVMNATEXT1 {m['n']} {len(m['rec'])} {sum(map(len,m['par']))} {len(m['ord'])} {len(m['knots'])} {len(m['targets'])} {len(m['guess'])}\n[topology]\n"
 for a in m['rec']:h+=name[a[0]]+' '+' '.join(term(i) for i in a[1:3])+(' b'+str(a[3]) if a[0] in (8,9) else '')+'\n'
 h+='[parameters]\n'
 for i,(a,b) in enumerate(zip(m['rec'],m['par'])):
  uu=['V'] if invalid_unit and a[0] in (8,9) else units[a[0]]
  h+=str(i)+' '+' '.join(u(v)+' '+z for v,z in zip(b,uu))+'\n'
 h+='[driven]\n'+'\n'.join(map(str,m['ord']))+'\n[knots]\n'+'\n'.join(u(v)+' s' for v in m['knots'])+'\n[amplitudes]\n'+'\n'.join(u(v)+' '+units[m['rec'][m['ord'][i%len(m['ord'])]][0]][0] for i,v in enumerate(m['amps']))+'\n[targets]\n'+'\n'.join(u(v)+' s' for v in m['targets'])+'\n[methods]\n'+' '.join(['Initial','BE','BDF2'][i] for i in m['tags'])+'\n[guess]\n'+'\n'.join(u(v)+' '+('V' if i<m['n'] else 'A') for i,v in enumerate(m['guess']))+'\n[end]\n';p.write_text(h)
def scale_model(N=100000):
 n=N+2;rec=[];par=[]
 # All 100k CCVS branches precede both independent voltage sources;
 # every control references the actual last branch ordinal N+1.
 for k in range(N):
  rec.extend([r(9,k,n,(N+1,NA)),r(8,n,k,(N+1,NA)),r(0,k,n)])
  par.extend([[1],[F(1,2)],[1]])
 for k in range(1,N):rec.append(r(0,k-1,k));par.append([1])
 vrec=len(rec);rec.extend([r(1,N,n),r(1,N+1,n),r(0,N,N+1)]);par.extend([[99],[0],[1]])
 return model(n,rec,par,[vrec],[0,2],[1,1],[0,1,2],[0,1,2],[1]*(N+1)+[0]+[-F(1,2)]*N+[-1,1])
def sha(p):
 with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def bits(x):return struct.pack('>d',float(x)).hex()
def close(a,b):
 a=F.from_float(float(a));b=F(b);assert abs(a-b)<=F(256,2**52)*abs(b),(a,b)
def actual_equations(m,x,k):
 n=m['n'];a=n;v=lambda i:F(0) if i==n else F.from_float(x[i]);kcl=[[] for _ in range(n)]
 for j,(rec,pa) in enumerate(zip(m['rec'],m['par'])):
  tag,f,t,s,z=rec;y=v(f)-v(t);p=F(m['amps'][k if len(m['knots'])==len(m['targets']) else 0] if j==m['ord'][0] else pa[0])
  if tag in (1,4,5,9):i=F.from_float(x[a]);a+=1
  elif tag==8:i=p*F.from_float(x[n+s])
  else:i=y/p if tag==0 else p
  if tag in (1,9):
   want=p if tag==1 else p*F.from_float(x[n+s])
   assert abs(y-want)<=REL*(abs(y)+abs(want))*(1+F(4,2**52)),(j,y,want)
  if f!=n:kcl[f].append(i)
  if t!=n:kcl[t].append(-i)
 for j,kc in enumerate(kcl):
  assert abs(sum(kc))<=REL*sum(map(abs,kc))*(1+F(4,2**52)),(j,kc)
def represented_g_dissipation(m,field,k,history,current):
 # Fixed BDF2 G-dissipation is mass*(dn-dp)^2/4. An ideal linear
 # trajectory can have zero second difference while real accepted binary64
 # history has a one-ULP second difference. Reconstruct that specific
 # measured-energy primitive from the three emitted raw states, not from
 # the ideal states or an absolute tolerance. Round each explicit binary64
 # arithmetic primitive independently via exact Fraction arithmetic.
 assert field in ('capacitor_g_dissipation_j','inductor_g_dissipation_j')
 assert k>=2 and m['tags'][k]==2 and len(history)==k
 assert F(m['targets'][k])-F(m['targets'][k-1])==F(m['targets'][k-1])-F(m['targets'][k-2])
 tag_want=4 if field.startswith('capacitor') else 5
 n=m['n'];branch=n;storage=[]
 for rec,pa in zip(m['rec'],m['par']):
  tag,a,b,*_=rec
  if tag==tag_want:storage.append((a,b,branch,F(pa[0])))
  if tag in (1,4,5,9):branch+=1
 # The frozen zero-G case contains exactly one capacitor. Do not
 # reinterpret absent storage as permitted nonzero measured power/energy,
 # or assume a summation rule for unverified multiple-device categories.
 assert len(storage)==1 and branch==len(current)
 a,b,branch,mass=storage[0]
 def rn(x):return F.from_float(float(x))
 def ordinate(x):
  if tag_want==5:return F.from_float(float(x[branch]))
  vp=F(0) if a==n else F.from_float(float(x[a]))
  vq=F(0) if b==n else F.from_float(float(x[b]))
  return rn(vp-vq)
 y,old,older=map(ordinate,(current,history[-1],history[-2]))
 dn,dp=rn(y-old),rn(old-older)
 dd=rn(dn-dp)
 return rn(rn(mass/4)*rn(dd*dd))
def check_represented_g_dissipation(actual,m,field,k,history,current):
 expected=represented_g_dissipation(m,field,k,history,current)
 assert expected>=0 and F.from_float(float(actual))==expected,(field,F.from_float(float(actual)),expected)
def check_zero_g_oracle():
 # Synthetic represented-history diagnostic, not a claimed product output:
 # ideal reference second difference 0, last represented voltage 2-2^-52.
 m=models()['mixed_rc_fixed'];x=[[float(F(v)) for v in q] for q in trajectory(m,'mixed_rc_fixed')]
 field='capacitor_g_dissipation_j';current=x[2].copy();current[0]=float.fromhex('0x1.fffffffffffffp+0')
 expected=F(1,2**106)
 assert represented_g_dissipation(m,field,2,x[:2],current)==expected
 check_represented_g_dissipation(float(expected),m,field,2,x[:2],current)
 check_represented_g_dissipation(0.,m,field,2,x[:2],x[2])
 for wrong,vals in ((0.,current),(float(2*expected),current),(float(expected),x[2])):
  try:check_represented_g_dissipation(wrong,m,field,2,x[:2],vals)
  except AssertionError:pass
  else:raise AssertionError('wrong independently reconstructed G dissipation accepted')
def score(path,m,refs,status,err,selection='all',scale=False):
 start,count=(0,len(m['guess'])) if selection=='all' else tuple(map(int,selection.split(':')))
 n=m['n'];targets=len(m['targets']);offset=0;k=0;pos=None;active=None;footer=False;vals=[];obs=0;history=[];g_checks=[]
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
    ref=dict(source_delivered_w=100001,resistor_absorbed_w=100001,capacitor_absorbed_w=0,inductor_absorbed_w=0,capacitor_stored_j=0,inductor_stored_j=0)
    if k:
     assert ph['energy']['source_work_j']==ph['energy']['resistor_work_j']==100001 and ph['energy']['energy_balance_j']==0
   else:ref=refs[k]['physical']
   for q,w in ref.items():
    if q!='energy':close(ph[q],w)
    elif w is None:assert ph[q] is None
    else:
     for z,v in w.items():
      if z=='kind':assert ph[q][z]==v
      elif not scale and selection=='all' and F(v)==0 and z in ('capacitor_g_dissipation_j','inductor_g_dissipation_j') and any(rec[0]==(4 if z.startswith('capacitor') else 5) for rec in m['rec']):
       # Check the genuine represented-history law at state_end, after
       # this state's raw observations pass their original ideal target.
       g_checks.append((z,ph[q][z]))
      else:close(ph[q][z],v)
     assert abs(ph[q]['energy_balance_j'])<=ph[q]['energy_allowance_j'] and ph[q]['max_storage_energy_defect_j']<=ph[q]['energy_allowance_j']
     if 'max_g_identity_defect_j'in ph[q]:assert ph[q]['max_g_identity_defect_j']<=ph[q]['energy_allowance_j']
   assert abs(ph['power_balance_w'])<=float(REL)*sum(abs(ph[q]) for q in ('source_delivered_w','resistor_absorbed_w','capacitor_absorbed_w','inductor_absorbed_w'))
   active=o;pos=start;vals=[]
  elif kind=='observations':
   assert active is not None and o['ordinal']==k and o['first_index']==pos and o['count']==min(32,start+count-pos)
   for v in o['values']:
    assert v['index']==pos and v['unit']==('V' if pos<n else 'A') and bits(v['value'])==v['bits']
    want=((1 if pos<n-1 else 0) if pos<n else (-F(1,2) if pos<len(m['guess'])-2 else (-1 if pos==len(m['guess'])-2 else 1))) if scale else refs[k]['x'][pos]
    close(v['value'],want);vals.append(v['value']);pos+=1;obs+=1
  elif kind=='state_end':
   assert active is not None and o['ordinal']==k and pos==start+count and o['observe_count']==count
   if not scale and selection=='all':
    actual_equations(m,vals,k)
    for field,value in g_checks:check_represented_g_dissipation(value,m,field,k,history,vals)
    history.append(vals.copy())
   else:assert not g_checks
   g_checks=[]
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
 for name,m in models().items():
  write_binary(out/(name+'.nvmna'),m)
  if name!='invalid_sentinel':write_text(out/(name+'.txt'),m)
 write_text(out/'invalid_unit_cccs.txt',models()['cccs_positive'],True)
 write_text(out/'invalid_unit_ccvs.txt',models()['ccvs_positive'],True)
 for word,suffix in [('1','missing_b'),('b01','leading_zero'),('B1','uppercase'),('b18446744073709551616','overflow')]:
  (out/('invalid_branch_token_'+suffix+'.txt')).write_text((out/'cccs_positive.txt').read_text().replace('CCCS gnd 0 b1','CCCS gnd 0 '+word))
 (out/'reference.json').write_text(json.dumps(spec(),default=str,indent=2)+'\n')
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path,nargs='?');p.add_argument('--prepare',type=Path);p.add_argument('--logs',type=Path);p.add_argument('--scale',choices=['none','range','all'],default='range');p.add_argument('--bounded-review',action='store_true');a=p.parse_args()
 check_zero_g_oracle()
 if a.prepare:a.prepare.mkdir(parents=True,exist_ok=True);prepare(a.prepare);return
 assert a.cli and a.logs;logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=False);cli=a.cli.resolve();summary={};bounded=[]
 assert json.loads((D/'fixtures/reference.json').read_text())==json.loads(json.dumps(spec(),default=str))
 for name,m in models().items():
  scopes=['binary'] if name=='invalid_sentinel' else ['binary','text']
  for fmt in scopes:
   l=name+'-'+fmt;deck=D/'fixtures'/(name+('.nvmna' if fmt=='binary' else '.txt'));out=logs/(l+'.ndjson');st,err=run(cli,deck,fmt,out)
   if name.startswith('invalid'):
    assert st==2 and not out.stat().st_size and 'accepted_prefix=0 emitted_prefix=0' in err
    if name in ('invalid_cccs_ref','invalid_ccvs_ref','invalid_max_ref','invalid_sentinel'):assert 'reason=Sense' in err,err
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
 # Actual dimensional gain rejection and canonical branch token check.
 for kind in ('cccs','ccvs'):
  out=logs/('invalid-unit-'+kind+'.ndjson');st,err=run(cli,D/'fixtures'/('invalid_unit_'+kind+'.txt'),'text',out)
  assert st==2 and not out.stat().st_size and 'stage=Parameters cause=TextUnit' in err and 'accepted_prefix=0 emitted_prefix=0' in err,err;summary['invalid-unit-'+kind]=dict(status=st,typed_refusal=err)
 for suffix in ('missing_b','leading_zero','uppercase','overflow'):
  out=logs/('invalid-branch-token-'+suffix+'.ndjson');st,err=run(cli,D/'fixtures'/('invalid_branch_token_'+suffix+'.txt'),'text',out)
  assert st==2 and not out.stat().st_size and 'stage=Topology cause=TextNumber' in err and 'accepted_prefix=0 emitted_prefix=0' in err,err;summary['invalid-branch-token-'+suffix]=dict(status=st,typed_refusal=err)
 if a.scale!='none':
  m=scale_model();deck=logs/'wide100k.nvmna';write_binary(deck,m)
  # Actual output-rail-meter boundary plus first and last authored controlled-source branch references.
  for sel in (['all'] if a.scale=='all' else ['99999:5','200002:2']):
   l='wide-'+sel.replace(':','_');out=logs/(l+'.ndjson');st,err=run(cli,deck,'binary',out,sel,True);assert st==0,err;summary[l]=score(out,m,None,st,err,sel,True)
 (logs/'summary.json').write_text(json.dumps(dict(results=summary,bounded=bounded,full_pass=not bounded),indent=2)+'\n')
 print('Current-controlled source actual scoped results',len(summary),'typed legitimate dynamic refusals',bounded)
 if bounded and not a.bounded_review:raise SystemExit(3)
if __name__=='__main__':main()
