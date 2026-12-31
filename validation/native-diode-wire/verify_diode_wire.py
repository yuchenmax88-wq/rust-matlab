"""Independent N2d9 Decimal models, actual full and selected native wire evidence."""
import argparse,json,struct,subprocess,hashlib
from pathlib import Path
from decimal import Decimal as D
from diode_oracle import models as references,shock
HERE=Path(__file__).resolve().parent; NA=2**64-1
CAP=['--resident-bytes','134217728','--work-credits','1000000000','--payload-bytes','33554432','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','65536','--response-bytes','1048576']
LARGE=['--resident-bytes','1073741824','--work-credits','100000000000','--payload-bytes','536870912','--metadata-bytes','1000000','--owner-slots','96','--pin-slots','128','--reservation-slots','48','--input-bytes','67108864','--response-bytes','268435456']
REL=D(64)/D(2)**52
REF=references()
def record(k,a,b):return [k,a,b,NA,NA]
def model(name):
 n=1;rs=[];ps=[]; ts=[0];amps=[]; tags=[0]
 def add(k,a,b,*p):rs.append(record(k,a,b));ps.append(p)
 if name.startswith('mixed'):
  rc='rc_current' in name;unequal='unequal' in name
  ts=[0,1,1.5] if unequal else ([0,1,2] if rc else [0,1,2,3])
  amps=([0,.25,.375] if unequal else [0,.25,-.125]) if rc else ([0,.25,.375] if unequal else [0,.25,.625,.125])
  tags=[0,1]+[2]*(len(ts)-2)
  add(2 if rc else 1,1 if rc else 0,0 if rc else 1,99)
  add(0,0,1,1);add(6,0,1,.0625,1);add(4,0,1,1,0)
  if not rc:add(5,0,1,1,0)
 else:
  v=float(REF[name][0]['x'][0]);amps=[v,v];a,b=(1,0) if name=='reverse_terminal' else (0,1)
  add(1,0,1,99);add(0,0,1,1);add(6,a,b,.0625,1)
  if name=='source_absorbs':add(2,1,0,2)
  if name=='two_diodes':add(6,b,a,.125,2)
 return n,rs,ps,ts,amps,tags,list(map(float,REF[name][0]['x']))
def wide():
 n=100000;rs=[];ps=[]
 for k in range(n):rs.extend([record(1,k,n),record(0,k,n),record(6,k,n)]);ps.extend([(0.25,),(1,),(.0625,1)])
 for k in range(1,n):rs.append(record(0,k-1,k));ps.append((1,))
 return n,rs,ps,[0],[.25,.25],[0],[.25]*n+[float(REF['wide'][0]['x'][1])]*n
def write(p,m,text):
 n,rs,ps,ts,amp,tags,x=m;knots=ts if len(ts)>1 else [0,1]
 head=[n,len(rs),sum(map(len,ps)),1,len(knots),len(ts),len(x)]
 if not text:
  with p.open('wb') as f:
   q=lambda a:f.write(struct.pack('<%dQ'%len(a),*a));v=lambda a:f.write(struct.pack('<%dd'%len(a),*a))
   f.write(b'NVMNA001');q(head)
   for r in rs:q(r)
   for a in ps:v(a)
   q([0]);v(knots);v(amp);v(ts);q(tags);v(x)
 else:
  names={0:'R',1:'V',2:'I',4:'C',5:'L',6:'D'};units={0:['ohm'],1:['V'],2:['A'],4:['F','V'],5:['H','A'],6:['A','V']}
  term=lambda i:'gnd' if i==n else str(i)
  u=lambda v:str(float(v))
  with p.open('w') as f:
   def ln(s):f.write(s+'\n')
   ln('NVMNATEXT1 '+' '.join(map(str,head)));ln('[topology]')
   for r in rs:ln(names[r[0]]+' '+term(r[1])+' '+term(r[2]))
   ln('[parameters]')
   for i,(r,a) in enumerate(zip(rs,ps)):ln(str(i)+' '+' '.join(u(v)+' '+z for v,z in zip(a,units[r[0]])))
   ln('[driven]');ln('0');ln('[knots]')
   for t in knots:ln(u(t)+' s')
   ln('[amplitudes]')
   for a in amp:ln(u(a)+' '+units[rs[0][0]][0])
   ln('[targets]')
   for t in ts:ln(u(t)+' s')
   ln('[methods]');ln(' '.join(['Initial','BE','BDF2'][i] for i in tags));ln('[guess]')
   for i,a in enumerate(x):ln(u(a)+' '+('V' if i<n else 'A'))
   ln('[end]')
def bits(a):return struct.pack('>d',float(a)).hex()
def close(a,b):
 a=D(float(a));b=D(b);assert a.is_finite() and abs(a-b)<=4*REL*abs(b),(a,b)
def physical(ph,r,count,mult=1):
 d=ph['diode'];assert list(d)==['device_count','absorbed_w','interval_work_j'] and d['device_count']==count
 vals=[ph['source_delivered_w'],ph['resistor_absorbed_w'],d['absorbed_w'],ph['capacitor_absorbed_w'],ph['inductor_absorbed_w'],ph['capacitor_stored_j'],ph['inductor_stored_j']]
 for a,b in zip(vals,r['p']):close(a,b*mult)
 assert d['absorbed_w']>=0 and abs(D(ph['power_balance_w']))<=REL*sum(abs(D(x)) for x in vals[:5])
 assert all(0<=D(ph[k])<=REL for k in ['max_kcl_relative','max_voltage_source_relative','max_storage_relative'])
 e=ph['energy']
 if r['kind']==0:assert e is None and d['interval_work_j'] is None;return
 assert e['kind']==['initial','be','bdf2-fixed','bdf2-variable'][r['kind']]
 assert d['interval_work_j']>=0
 suffix='be_damping_j' if r['kind']==1 else 'discrete_defect_j'
 es=[e['source_work_j'],e['resistor_work_j'],d['interval_work_j'],e['capacitor_change_j'],e['inductor_change_j'],e['capacitor_'+suffix],e['inductor_'+suffix]]
 if r['kind']==2:es.extend([e['capacitor_g_change_j'],e['inductor_g_change_j'],e['capacitor_g_dissipation_j'],e['inductor_g_dissipation_j']])
 for a,b in zip(es,r['e']):close(a,b*mult)
 assert abs(e['energy_balance_j'])<=e['energy_allowance_j'] and e['max_storage_energy_defect_j']<=e['energy_allowance_j']
 if r['kind']==2:assert e['max_g_identity_defect_j']<=e['energy_allowance_j']
def run(cli,args,path):
 with path.open('wb') as f,path.with_suffix('.stderr').open('wb') as g:r=subprocess.run([str(cli),*args],stdout=f,stderr=g)
 path.with_suffix('.status').write_text(str(r.returncode)+'\n')
 return r.returncode,path.with_suffix('.stderr').read_text(),path.read_bytes()
def score(name,m,schema,sel,result):
 st,err,raw=result;n,rs,ps,ts,amp,tags,x=m;count=sum(r[0]==6 for r in rs);N=len(x);wide=name=='wide'
 start,size=(int(sel),1) if schema==1 else ((0,N) if sel=='all' else tuple(map(int,sel.split(':'))))
 rows=[];footer=False;active=None;vv=[];repair=None;off=0
 for line in raw.splitlines(keepends=True):
  o=json.loads(line);assert line.endswith(b'\n') and o['schema']==schema and not footer
  k=len(rows);kind=o['kind']
  if kind=='header':
   assert off==0 and (o['nodes'],o['devices'],o['unknowns'],o['targets'],o['diode_devices'])==(n,len(rs),N,len(ts),count)
   assert o['policy']['direction_profile']=='exact-original-projected-defect-refinement'
   if schema==1:assert (o['observe'],o['unit'])==(start,'V' if start<n else 'A')
   else:assert (o['observe_start'],o['observe_count'])==(start,size)
  elif kind in ('accepted','state_begin'):
   assert active is None;active=o;vv=[];repair=None
  elif kind=='physical_refinement':
   assert schema==3 and active is not None and repair is None;repair=o
  elif kind=='observations':
   assert active is not None and o['ordinal']==k and o['first_index']==start+len(vv) and o['count']==len(o['values'])==min(32,size-len(vv));vv+=o['values']
  elif kind=='end':
   assert active is None and o['accepted_prefix']==o['emitted_prefix']==k==len(ts) and o['response_before_end']==off and not o['lte'] and not o['verified_external'];footer=True
  elif kind!='state_end':raise AssertionError(kind)
  if kind in ('accepted','state_end'):
   assert active is not None and active['ordinal']==k and active['lineage']==k+1 and active['method_tag']==tags[k] and active['predecessor']==(None if not k else k)
   assert active['time_bits']==bits(active['time'])==bits(ts[k])
   if schema==1:vv=[dict(index=start,unit='V' if start<n else 'A',bits=active['value_bits'],value=active['value'])]
   else:assert o['ordinal']==k and o['observe_count']==size
   if schema==3:assert active['repair_expected']==(repair is not None)
   ref=REF[name][k];physical(active['physical'],ref,count,n if wide else 1)
   assert len(vv)==size
   for i,v in enumerate(vv,start):
    assert (v['index'],v['unit'],v['bits'])==(i,'V' if i<n else 'A',bits(v['value']))
    close(v['value'],ref['x'][int(i>=n)] if wide else ref['x'][i])
   rows.append((active,vv,repair));active=None
  off+=len(line)
 assert active is None
 if st==0:assert footer and len(rows)==len(ts) and not err
 else:
  k=len(rows);assert name.startswith('mixed') and st==2 and not footer and 0<k<len(ts) and f'accepted_prefix={k} emitted_prefix={k}' in err and f'ordinal={k}' in err and 'cause=Trajectory' in err and any('reason='+c+' ' in err for c in ('Defect','StorageLaw','OriginalAudit','Power','Energy','DiodeLaw','VoltageSourceLaw'))
 return rows,dict(status=st,prefix=len(rows),bytes=off,sha256=hashlib.sha256(raw).hexdigest(),stderr=err)
def cmd(deck,fmt,schema,sel,live=None,large=False):
 mode='native-physics' if live is None else ('native-physics-refined-series' if schema==3 else 'native-physics-series')
 args=([] if live is None else ['workbench'])+[mode,str(deck),'--format',fmt]
 args+=(['--observe',sel] if schema==1 else (['--observe-all'] if sel=='all' else ['--observe-range',sel]))
 if schema==3 and live is None:args+=['--physical-refinement']
 if live is not None:args+=['--series-index',str(live),'--series-input-bytes','1048576','--series-output-bytes','1048576']
 return args+(LARGE if large else CAP)
def project_check(actual,rawr,rows,index,schema):
 st,err,raw=actual;rs,re,rr=rawr
 assert st==rs
 h=json.loads(rr.splitlines()[0]);lines=raw.splitlines(keepends=True);p=json.loads(lines[0])
 assert p['kind']=='series_header' and p['diode_devices']==h['diode_devices'] and p['physical_scope']=='selected-va-only'
 assert list(p)[-3:]==['observe_count','diode_devices','physical_scope']
 assert p['index']==index and p['unit']==('V' if index<h['nodes'] else 'A')
 assert (p['targets'],p['observe_start'],p['observe_count'])==(h['targets'],h['observe_start'],h['observe_count'])
 points=[json.loads(line) for line in lines[1:] if json.loads(line)['kind']=='point']
 assert len(points)==len(rows)
 for i,(pt,(s,vs,r)) in enumerate(zip(points,rows)):
  v=next(v for v in vs if v['index']==index)
  assert (pt['ordinal'],pt['time_bits'],pt['index'],pt['unit'],pt['value_bits'],bits(pt['value']))==(i,s['time_bits'],index,v['unit'],v['bits'],v['bits'])
  if schema==3:
   assert (pt['physical_refinement'] is None)==(r is None)
   if r is not None:
    exp=dict(r['witness']);exp.update(first_x_owner=r['first_x_owner'],final_x_owner=r['final_x_owner'],eligibility_authorized=r['eligibility_work']['authorized']);assert pt['physical_refinement']==exp
 if not st:
  assert not err;end=json.loads(lines[-1]);assert end['kind']=='series_end' and end['complete_prefix']==end['accepted_prefix']==end['producer_emitted_prefix']==len(rows)
  assert end['producer_response_bytes']==end['consumer_received_bytes']==end['consumer_committed_bytes']==len(rr)
  assert end['projected_before_end']==sum(map(len,lines[:-1]))
  if schema==3:assert end['completed_repairs']==sum(r is not None for _,_,r in rows)
 else:assert err and json.loads(lines[-1])['kind']=='point'
 return dict(status=st,prefix=len(points),sha256=hashlib.sha256(raw).hexdigest(),stderr=err)
def check_canonical(raw):
 for line in raw.splitlines():
  o=json.loads(line)
  if o['kind']=='header':
   keys=list(o);assert keys.index('diode_devices')+1==keys.index('source_owner_ids')
  if o['kind'] in ('accepted','state_begin'):assert list(o['physical'])[-2:]==['energy','diode']
def main():
 p=argparse.ArgumentParser();p.add_argument('cli',type=Path,nargs='?');p.add_argument('--prepare',action='store_true');p.add_argument('--logs',type=Path);p.add_argument('--scale',action='store_true');p.add_argument('--bounded-review',action='store_true');a=p.parse_args()
 assert json.loads((HERE/'fixtures/reference.json').read_text())==json.loads(json.dumps(REF,default=str))
 if a.prepare:
  for name in REF:
   if name=='wide':continue
   for fmt in ('binary','text'):write(HERE/'fixtures'/(name+('.txt' if fmt=='text' else '.nvmna')),model(name),fmt=='text')
  return
 logs=a.logs.resolve();logs.mkdir(parents=True,exist_ok=False);cli=a.cli.resolve();summ={};bounded=[]
 for name in REF:
  if name=='wide':continue
  m=model(name);N=len(m[-1])
  for fmt in ('binary','text'):
   deck=HERE/'fixtures'/(name+('.txt' if fmt=='text' else '.nvmna'));base={}
   for schema in (2,3,1):
    for sel in (['0',str(N-1)] if schema==1 else ['all',f'1:{N-1}']):
     l=f'{name}-{fmt}-v{schema}-{sel.replace(":","_")}';r=run(cli,cmd(deck,fmt,schema,sel),logs/(l+'.ndjson'));rows,s=score(name,m,schema,sel,r);check_canonical(r[2]);summ[l]=s
     if r[0]:bounded.append(l)
     if schema==2 and sel=='all':base[2]=rows
     elif schema==3 and sel=='all':base[3]=rows
     else:
      src=base[2 if schema==1 else schema]
      assert len(src)==len(rows)
      for (s,vs,_),(t,allv,_) in zip(rows,src):assert s['physical']==t['physical'] and all(v==allv[v['index']] for v in vs)
     if schema!=1:
      idx=N-1;z=l+'-live';lr=run(cli,cmd(deck,fmt,schema,sel,idx),logs/(z+'.ndjson'));summ[z]=project_check(lr,r,rows,idx,schema)
 if a.scale:
  m=wide()
  for fmt in ('binary','text'):
   deck=logs/('wide.'+('txt' if fmt=='text' else 'nvmna'));write(deck,m,fmt=='text')
   for schema in (2,3):
    sel='99999:2';l=f'wide-{fmt}-v{schema}';r=run(cli,cmd(deck,fmt,schema,sel,large=True),logs/(l+'.ndjson'));rows,s=score('wide',m,schema,sel,r);assert r[0]==0;check_canonical(r[2]);summ[l]=s
    z=l+'-live';lr=run(cli,cmd(deck,fmt,schema,sel,100000,True),logs/(z+'.ndjson'));summ[z]=project_check(lr,r,rows,100000,schema)
 (logs/'summary.json').write_text(json.dumps(dict(results=summ,bounded=bounded),indent=2)+'\n')
 print('diode raw/live scopes',len(summ),'bounded',bounded)
 if bounded and not a.bounded_review:raise SystemExit(3)
if __name__=='__main__':main()
