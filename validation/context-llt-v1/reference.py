#!/usr/bin/env python3
"""Context sparse LLT synthetic reference, fresh independent Fraction/RNE replay.
Source seeds are earlier public synthetic matrices, not engine outputs.
New versioned hash preimages constructed independently. No old resource cap or
old binary compatibility expectation included.
"""
from pathlib import Path
import importlib.util,json,sys,hashlib,struct,math
from fractions import Fraction
HERE=Path(__file__).parent
def load(p,n):
 s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
old=load(HERE/'public/numeric-reference.py','prior_independent')
g=load(HERE/'context-symbolic-reference.py','context_graph')
def src(s):
 return dict(n=s['n'],m=s['m'],ptr=s['ptr']['words'],rows=s['row']['words'],raw=s['raw']['words'])
def words(x,w=8):
 return struct.pack('<'+str(len(x))+('I'if w==4 else'Q'),*x)
def pattern(n,m,p,r):
 return hashlib.sha256(b'nv-context-sparse-pattern-v1\0'+struct.pack('<QQ',n,m)+words(p)+words(r)).digest()
def make(c):
 base=src(c['plan_source']);a=src(c['source']);order=None if c['provided']is None else c['provided']['words']
 # Fresh evaluation of the independent rational oracle (not candidate code).
 r=old.ref(c['label'],base,a,order)
 plan=r['plan'];n,m,f,u=(plan[k]for k in ('n','M','F','U'))
 # Separately recompute graph closure using distinct pure graph implementation.
 cols,err=g.semantic_structure(n,base['ptr'],base['rows']);assert err is None
 p,q,err=g.permutation(n,order);assert err is None
 L=g.eliminate(cols,p,q);gf,gu,a4=g.arrays(L,p,q,4);assert (gf,gu)==(f,u)
 # use independently recomputed raw graph arrays; compare previous algorithm
 # semantics without consuming product results.
 assert a4['Lptr']==plan['Lptr']['words'] and a4['Lrows']==plan['Lrow']['words'],(c['label'],a4.keys())
 expected=r['expected'];out=dict(label=c['label'],base=base,source=a,provided=order,n=n,m=m,f=f,u=u,p=p,q=q,lp=plan['Lptr']['words'],lr=plan['Lrow']['words'],ip=plan['incptr']['words'],pairs=plan['incpairs']['words'],pattern_digest=pattern(n,m,base['ptr'],base['rows']).hex(),status=expected['status'])
 if expected['status']=='success':
  out['factor_words']=expected['factor_words']['words'];out['scale_bits']=r['scale_bits'];out['threshold_bits']=r['threshold_bits'];out['residual']=r.get('residual');out['truth']=r.get('truth')
 else:
  out['error']={k:v for k,v in expected.items()if k not in ('status','progress')}
  if 'scale_bits'in r:out['scale_bits']=r['scale_bits'];out['threshold_bits']=r['threshold_bits']
 # Only new independent context digest schema.
 widths={}
 for w in (4,8):
  pd=bytes.fromhex(out['pattern_digest'])
  h=hashlib.sha256(b'nv-context-sparse-llt-plan-v1\0'+bytes([w,int(order is not None)])+struct.pack('<QQQ',n,m,f)+u.to_bytes(16,'little')+pd)
  for x in [out['p'],out['q'],out['lp'],out['lr'],out['ip'],out['pairs']]:h.update(words(x,w))
  plan_hash=h.digest();z=dict(plan_digest=plan_hash.hex())
  if expected['status']=='success':
   sd=hashlib.sha256(b'nv-context-sparse-llt-source-v1\0'+plan_hash+struct.pack('<QQ',n,m)+words(a['raw'])).digest()
   h=hashlib.sha256(b'nv-context-sparse-llt-factor-v1\0'+plan_hash+sd+struct.pack('<QQQ',n,m,f)+u.to_bytes(16,'little')+struct.pack('<QQ',out['scale_bits'],out['threshold_bits']))
   h.update(words(out['factor_words']))
   z.update(source_digest=sd.hex(),factor_digest=h.hexdigest())
  widths[str(w)]=z
 out['widths']=widths
 return out
def main():
 x=json.load(open(HERE/'public/numeric-reference.json'))['cases']
 exclude={'legacy-raw-zero-pos','legacy-raw-zero-neg','forged-raw-nan','pointer-interior-rebind-before-raw','row-rebind-before-later-raw','pointer-endpoint-mismatch','hard-cap-before-source-type','source-type-dense','diagonal-100k-natural','diagonal-100k-rotated','star-512-center-early-work','star-512-leaf-first-SPD','star-774-center-early-work','single-cap-resident','single-cap-payload','single-cap-work','single-cap-hard'}
 cases=[make(c)for c in x if c['label']not in exclude]
 sys.stdout.buffer.write((json.dumps(dict(scope='new context LLT synthetic exact independent numerical oracle, no old resource/binary expected',cases=cases),sort_keys=True,separators=(',',':'))+'\n').encode())
if __name__=='__main__':main()
