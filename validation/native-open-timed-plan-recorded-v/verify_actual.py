#!/usr/bin/env python3
"""Independent pre-code schema7 proof accounting/owner oracle; no Rust import.
Consumes only actual previously scored F2 output. Writes a hash manifest/summary."""
from pathlib import Path
import argparse,json,hashlib
def pairs(xs):
 d={}
 for k,v in xs:
  assert k not in d
  d[k]=v
 return d
def owner(x):
 assert len(x)==2 and 0<=x[0]<2**32 and 0<x[1]<2**64
 return tuple(x)
def slot(x):return x[0]
def gauge_ceil(n,k):
 m=n+1;h=1+(m.bit_length()-1)
 return 64+2*m+24*k+2*k*(2*h+1)+m*h+n
def rank_bounds(u,z):return 64+16*u+4*z,64+50*u+24*z
def canonical(q,u,lo=0):
 z=q['csc_nnz'] if 'csc_nnz'in q else q['nnz'];p=q['canonical_prepaid']if 'canonical_prepaid'in q else q['prepaid']
 assert lo<=z<=u*u and p==2*(u+1)+u+4*z
 return z,p
def own_proof(q,st,h,live,prev_proof):
 if 'csc_ptr_owner'in q:coords=tuple(owner(q[k]) for k in ['csc_ptr_owner','csc_row_owner']);v=owner(q['csc_value_owner'])
 else:coords=tuple(owner(q[k]) for k in ['ptr_owner','row_owner']);v=owner(q['value_owner'])
 struct=tuple(map(owner,h['structure_owner_ids']))
 static=[*map(owner,h['source_owner_ids']),*struct,*map(owner,h['schedule_owner_ids']),*map(owner,h['initial_drive_owner_ids'])]
 if h['branch_kind_owner_id'] is not None:static.append(owner(h['branch_kind_owner_id']))
 reserved={slot(x) for x in static+live}
 if st:reserved|={slot(owner(st['x_owner_id'])),*(slot(owner(x)) for x in st['drive_owner_ids'])}
 assert slot(coords[0])!=slot(coords[1])
 borrowed=coords==struct
 if not borrowed:assert all(slot(x)not in reserved for x in coords)
 assert slot(v)not in reserved and slot(v)not in set(map(slot,coords))
 now=[*coords,v]
 for x in now:
  if x in struct and borrowed:continue
  for prior in prev_proof:
   if slot(x)==slot(prior):assert x[1]>prior[1],(x,prior)
 return now,borrowed
def score(p):
 hsh=hashlib.sha256();frames=0;points=0;last=None;older=None;active=None;prev_proof=[];last_proof=None;work=0;borrowed=compact=0;prefix=0;bytes_seen=0
 with p.open('rb')as f:
  for b in f:
   assert b.endswith(b'\n');hsh.update(b);q=json.loads(b,object_pairs_hook=pairs);frames+=1
   assert q['schema']==7
   kind=q['kind']
   if kind=='header':
    h=q;n=h['nodes'];u=h['unknowns'];k=h['devices'];work+=256
   elif kind=='state_begin':
    assert active is None;active=q;pr=q['open_proof'];assert pr['gauge']=='referenced'
    assert pr['ground_root']<=n and pr['open_devices']<=k
    gw=pr['gauge_authorized'];assert 64+2*(n+1)+24*k+n<=gw<=gauge_ceil(n,k)
    z,cw=canonical(pr,u,u);lo,hi=rank_bounds(u,z);rw=pr['rank_authorized'];assert lo<=rw<=hi
    live=[]
    for s in [last,older]:
     if s is not None:live.extend([owner(s['x_owner_id']),*map(owner,s['drive_owner_ids'])])
    current_proof,is_borrowed=own_proof(pr,q,h,live,prev_proof)
    borrowed+=is_borrowed;compact+=not is_borrowed
    work+=384+64*(q['method']=='event')+64*(h['diode_devices']!=0)+gw+cw+rw
   elif kind=='observations':
    assert active is not None and q['ordinal']==active['ordinal'];work+=128+8*q['count'];points+=q['count']
   elif kind=='state_end':
    assert active is not None
    last,older=active,None if active['method']=='event' else last
    last_proof=active['open_proof'];prev_proof=current_proof;active=None;prefix+=1;work+=128
   elif kind=='failure':
    assert active is None;work+=384;pfx=q['open_diagnostic']
    if pfx is not None:
     g,c,r,a=(pfx[x] for x in ['gauge','canonical','rank','active'])
     if g is not None:
      assert g['open_devices']<=k;gw=g['authorized'];assert gw<=gauge_ceil(n,k)
      if g['outcome']=='floating':
       assert g['node']<n and g['component_root']!=g['ground_root'] and c is None and r is None
       assert gw>=64+2*(n+1)+24*k+g['node']+1
      else:assert gw>=64+2*(n+1)+24*k+n
      work+=gw
     if c is not None:
      assert g and g['outcome']=='referenced';z,cw=canonical(c,u);work+=cw
      live=[]
      for s in [last,older]:
       if s is not None:live.extend([owner(s['x_owner_id']),*map(owner,s['drive_owner_ids'])])
      if q['roster_selection']:live.extend(map(owner,q['roster_selection']['right_drive_owner_ids']))
      own_proof(c,None,h,live,prev_proof)
     if r is not None:
      assert c is not None;lo,hi=rank_bounds(u,z);rw=r['authorized'];assert (64+8*u if r['outcome']=='singular_witness' else lo)<=rw<=hi
      work+=rw
     if a is not None:
      label=pfx['cause'];assert label in ('gauge_error','canonical_error','rank_error')
      work+=a['prepaid']if label=='canonical_error'else a['authorized']
   elif kind=='end':
    assert q['accepted_prefix']==q['emitted_prefix']==prefix
    # Footer itself not yet paid in recorded snapshot.
    assert q['work_spent']>=work and q['response_before_end']==bytes_seen
   else:raise AssertionError(kind)
   bytes_seen+=len(b)
 return {'file':p.name,'sha256':hsh.hexdigest(),'frames':frames,'observations':points,'accepted':prefix,'proof_work_and_output_visible_floor':work,'borrowed':borrowed,'compact':compact}
if __name__=='__main__':
 ap=argparse.ArgumentParser();ap.add_argument('corpus',type=Path);a=ap.parse_args()
 files=['fixed_two_v-0-2.ndjson','pure_g-0-1.ndjson','positive_text5-0-1.ndjson','floating-0-1.ndjson','singular-0-1.ndjson','unproven-0-2.ndjson','scale_100k-31-65.ndjson','scale_100k-99999-1.ndjson','scale_100k-0-100000.ndjson']
 for name in files: print(json.dumps(score(a.corpus/name)))
