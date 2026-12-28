#!/usr/bin/env python3
"""Independent exact Fraction/RN and graph reference for approved 01b R2 (metadata-only amendment).
All source data synthetic. No production code, numerical outputs or tests consumed.
"""
import sys, pathlib, importlib.util, math, struct, json, random, hashlib
from fractions import Fraction as Q
FQ=Q.from_float
def load(path,name):
 s=importlib.util.spec_from_file_location(name,path); m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
HERE=pathlib.Path(__file__).resolve().parent
g=load(HERE/'graph-reference.py','g')
r=load(HERE/'resource-quote.py','r')
MIN=float.fromhex('0x0.0000000000001p-1022')
MAX=float.fromhex('0x1.fffffffffffffp+1023')
HARD=dict(resident=8388608,work=40000000,payload=16777216)
def word(x):return struct.unpack('<Q',struct.pack('<d',x))[0]
def val(w):return struct.unpack('<d',struct.pack('<Q',w))[0]
def rn(q,sign=1):
 try:x=float(q)
 except OverflowError:x=math.copysign(math.inf,sign if q==0 else 1 if q>0 else -1)
 if not x and sign<0:x=-0.0
 return x
def mul(a,b):return rn(FQ(a)*FQ(b),-1 if math.copysign(1,a)!=math.copysign(1,b) else 1)
def add(a,b):return rn(FQ(a)+FQ(b),-1 if a==b==0 and math.copysign(1,a)<0 and math.copysign(1,b)<0 else 1)
def sub(a,b):return add(a,-b)
def div(a,b):return rn(FQ(a)/FQ(b),-1 if math.copysign(1,a)!=math.copysign(1,b) else 1)
def sqr(a):
 x=math.sqrt(a); lo=math.nextafter(x,-math.inf);hi=math.nextafter(x,math.inf)
 lower=((FQ(lo)+FQ(x))/2)**2;upper=((FQ(x)+FQ(hi))/2)**2
 assert lower<FQ(a)<upper or word(x)%2==0 and lower<=FQ(a)<=upper
 return x
def mat(A):
 n=len(A);p=[0];rows=[];raw=[]
 for j in range(n):
  for i in range(n):
   if A[i][j]!=0:rows.append(i);raw.append(word(float(A[i][j])))
  p.append(len(rows))
 return dict(n=n,m=n,ptr=p,rows=rows,raw=raw)
def copy(x):return {k:v[:] if isinstance(v,list) else v for k,v in x.items()}
def diag(n,x=1.):
 return dict(n=n,m=n,ptr=list(range(n+1)),rows=list(range(n)),raw=[word(x)]*n)
def star(n,center=None,leaf=2.,spoke=1.):
 x=g.star(n)
 x['raw']=[word(float((n if center is None else center) if i==j==0 else leaf if i==j else spoke)) for j in range(n) for i in x['rows'][x['ptr'][j]:x['ptr'][j+1]]]
 return x
def dd(n,edges,weights=None):
 A=[[0.]*n for _ in range(n)]
 for k,(i,j) in enumerate(edges):
  w=float(weights[k] if weights is not None else (k%5-2 or 1)/8)
  A[i][j]=A[j][i]=w
 for i in range(n):A[i][i]=1+sum(abs(w) for w in A[i])
 return mat(A)
def setval(x,i,j,w):
 x['raw'][x['ptr'][j]+x['rows'][x['ptr'][j]:x['ptr'][j+1]].index(i)]=w
def frac_ldl(A):
 n=len(A);L=[[Q(i==j) for j in range(n)] for i in range(n)];D=[]
 for j in range(n):
  d=A[j][j]-sum((L[j][k]**2*D[k] for k in range(j)),Q(0));D.append(d)
  if not d:break
  for i in range(j+1,n):L[i][j]=(A[i][j]-sum((L[i][k]*L[j][k]*D[k] for k in range(j)),Q(0)))/d
 return dict(spd=len(D)==n and all(d>0 for d in D),pivots=[str(d) for d in D])
def ref(label, base, a=None, order=None,recipe=None, a_recipe=None,limits=None,ingress='canonical'):
 a=base if a is None else a
 n=base['n'];M=len(base['rows']);caps=dict(HARD,**(limits or {}));compact=n>64
 p,q,kind=g.order(n,order); cols=g.sym_structure(base)
 L,parent=g.analytic_structure(base,p,q,recipe) if compact and recipe else g.explicit_clique(cols,p,q)
 lp,lr,ip,pairs=g.materialize(L,parent);F=len(lr);U=sum((len(c)-1)*len(c)//2 for c in L)
 assert F<=300000
 pat=g.digest_pattern(n,M,base['ptr'],base['rows']);plan=g.digest_plan(n,M,F,U,kind,pat,p,q,lp,lr,ip,pairs)
 qr=r.quote(n,M,F,U,S=a.get('source_capacity',8*(len(a['ptr'])+len(a['rows'])+len(a['raw']))))
 out=dict(label=label,plan_source=g.source_fact(base,compact,recipe),source=g.source_fact(a,compact,a_recipe or recipe),ingress=ingress,order=kind,provided=None if order is None else g.array_fact(order,compact),plan=dict(n=n,M=M,F=F,U=U,pattern_digest=pat.hex(),plan_digest=plan,p=g.array_fact(p,compact),q=g.array_fact(q,compact),Lptr=g.array_fact(lp,compact),Lrow=g.array_fact(lr,compact),incptr=g.array_fact(ip,compact),incpairs=g.array_fact(g.flatten(pairs),compact)),limits=caps,quote_arithmetic=qr)
 progress={k:0 for k in ('ptr','rows','raw','original_entries','mirror_steps','mirrors','positive_diags','source_maps','normalize_attempts','normalized','prepared','incidents','product_attempts','products','add_attempts','adds','subtract_attempts','subtracts','diag_attempts','ratio_attempts','ratios','sqrt_attempts','diags','divide_attempts','divides','writes','cols')}
 def reject(code,phase,**fields):
  out['expected']=dict(status='refused',code='R_A04_SPLLT_'+code,phase=phase,progress=dict(progress),**fields);return out
 def metadata(stage,cl):
  if stage=='factor':
   for k in HARD:
    if cl[k]>HARD[k]:return ('CAPABILITY',dict(resource=k,need=cl[k],cap=HARD[k]))
  if a.get('kind','csc')!='csc':return ('TYPE',{})
  if not 0<a['n']<=100000 or a['n']!=a['m']:return ('SHAPE',{})
  if a.get('layout_bad') or len(a['ptr'])!=a['n']+1 or len(a['raw'])!=len(a['rows']):return ('LAYOUT',{})
  if a['n']!=n:return ('SHAPE',{})
  if len(a['rows'])!=M:return ('PATTERN_MISMATCH',dict(expected=M,actual=len(a['rows'])))
  for i,v in ((0,0),(n,M)):
   if a['ptr'][i]!=v:return ('PATTERN_MISMATCH',dict(index=i,expected=v,actual=a['ptr'][i]))
  for k,need in (('resident',qr['B']),('payload',qr['payload']),('work',qr['floor'])):
   if need>cl[k]:return (k.upper()+'_LIMIT',dict(resource=k,need=need,cap=cl[k]))
  return None
 qerr=metadata('quote',HARD)
 out['quote_expected']=dict(status='valid') if qerr is None else dict(status='refused',code='R_A04_SPLLT_'+qerr[0],**qerr[1])
 err=metadata('factor',caps)
 if err:return reject(err[0],'Admission',**err[1])
 for i,(x,y) in enumerate(zip(base['ptr'],a['ptr'])):
  if x!=y:return reject('PATTERN_MISMATCH','RebindPointers',index=i,expected=x,actual=y)
  progress['ptr']+=1
 for i,(x,y) in enumerate(zip(base['rows'],a['rows'])):
  if x!=y:return reject('PATTERN_MISMATCH','RebindRows',index=i,expected=x,actual=y)
  progress['rows']+=1
 for s,w in enumerate(a['raw']):
  if not math.isfinite(val(w)):return reject('NONFINITE','Raw',original_slot=s,raw=w)
  if val(w)==0:return reject('EXPLICIT_ZERO','Raw',original_slot=s,raw=w)
  progress['raw']+=1
 vals=[val(w) for w in a['raw']];scale=0.
 for j in range(n):
  for s in range(a['ptr'][j],a['ptr'][j+1]):
   i=a['rows'][s];v=vals[s]
   if i==j:
    if v<=0:return reject('DIAGONAL_NONPOSITIVE','OriginalSymmetry',original_col=j,original_row=i,original_slot=s,raw=a['raw'][s])
    progress['positive_diags']+=1
   if i>j:
    lo=a['ptr'][i];hi=a['ptr'][i+1]
    while lo<hi:
     mid=lo+(hi-lo)//2;progress['mirror_steps']+=1;w=a['rows'][mid]
     if w==j:break
     if w<j:lo=mid+1
     else:hi=mid
    assert a['rows'][mid]==j
    if vals[mid]!=v:return reject('NOT_SYMMETRIC','OriginalSymmetry',original_col=j,original_row=i,original_slot=s,mirror_slot=mid,raw=a['raw'][s],mirror_raw=a['raw'][mid])
    progress['mirrors']+=1
   scale=max(scale,abs(v));progress['original_entries']+=1
 eps=(32.*2**-52)*n
 sh=hashlib.sha256(b'nv-sparse-llt-source-f64-v1\0'+struct.pack('<QQ',n,M)+pat);g.addwords(sh,a['raw'],'Q');sd=sh.digest()
 out['scale_bits']=word(scale);out['threshold_bits']=word(eps);out['source_digest']=sd.hex()
 # Independent exact LDL truth separately in permuted order, original and rounded normalized.
 if n<=20:
  original=[[Q(0) for _ in range(n)] for _ in range(n)];normalized=[[Q(0) for _ in range(n)] for _ in range(n)]
  for j in range(n):
   for s in range(a['ptr'][p[j]],a['ptr'][p[j]+1]):
    i=q[a['rows'][s]];v=vals[s];original[i][j]=FQ(v);normalized[i][j]=FQ(div(v,scale))
  out['truth']=dict(original=frac_ldl(original),rounded_normalized=frac_ldl(normalized))
 # Numeric success bit oracle via prior-k intersection of each cell,
 # first-failure prefix schedule by sorted (k,i) events across that col.
 packed=[0.]*F;done={}
 for j,col in enumerate(L):
  originals={i:0. for i in col};progress['prepared']+=len(col)
  for s in range(a['ptr'][p[j]],a['ptr'][p[j]+1]):
   i=q[a['rows'][s]];progress['source_maps']+=1
   if i<j:continue
   progress['normalize_attempts']+=1;z=div(vals[s],scale)
   if z==0:return reject('NORMALIZATION_ERASURE','Numeric',col=j,row=i,original_col=p[j],original_row=a['rows'][s],original_slot=s,target_slot=lp[j]+col.index(i),operation='normalize_divide',raw=word(z),source_raw=a['raw'][s])
   originals[i]=z;progress['normalized']+=1
  sums={i:0. for i in col}
  # derive k order independently from graph support, with source slot mapping
  for k in [k for k in range(j) if j in L[k]] if n<=64 else [k for k,_ in pairs[ip[j]:ip[j+1]]]:
   progress['incidents']+=1
   for i in col:
    if (i,k) not in done:continue
    progress['product_attempts']+=1;z=mul(done[i,k],done[j,k])
    coord=dict(col=j,row=i,prior_col=k,prior_slot=lp[k]+L[k].index(i),target_slot=lp[j]+col.index(i))
    if not math.isfinite(z):return reject('ARITHMETIC_NONFINITE','Numeric',operation='dot_product',raw=word(z),**coord)
    progress['products']+=1;progress['add_attempts']+=1;z=add(sums[i],z)
    if not math.isfinite(z):return reject('ARITHMETIC_NONFINITE','Numeric',operation='dot_add',raw=word(z),**coord)
    sums[i]=z;progress['adds']+=1
  # independent alternative per-cell dense ordered term check for small
  if n<=64:
   for i in col:
    t=0.
    for k in range(j):
     if (j,k) in done and (i,k) in done:t=add(t,mul(done[i,k],done[j,k]))
    assert word(t)==word(sums[i])
  for s,i in enumerate(col,lp[j]):
   coord=dict(col=j,row=i,target_slot=s);progress['subtract_attempts']+=1;d=sub(originals[i],sums[i])
   if not math.isfinite(d):return reject('ARITHMETIC_NONFINITE','Numeric',operation='cell_subtract',raw=word(d),**coord)
   progress['subtracts']+=1
   if i==j:
    progress['diag_attempts']+=1
    if d<=0:return reject('NOT_SPD','Numeric',operation='schur_diag_nonpositive',raw=word(d),**coord)
    progress['ratio_attempts']+=1;ratio=div(d,max(abs(originals[i]),sums[i]));progress['ratios']+=1
    if ratio<=eps:return reject('NEAR_PIVOT','Numeric',operation='diag_ratio_le_threshold',raw=word(ratio),**coord)
    progress['sqrt_attempts']+=1;z=sqr(d);progress['diags']+=1
   else:
    progress['divide_attempts']+=1;z=div(d,done[j,j])
    if not math.isfinite(z):return reject('ARITHMETIC_NONFINITE','Numeric',operation='offdiag_divide',raw=word(z),**coord)
    progress['divides']+=1
   done[i,j]=packed[s]=z;progress['writes']+=1
  progress['cols']+=1
 assert progress['adds']==progress['products']==U and progress['incidents']==F-n and progress['writes']==F
 words=[word(v) for v in packed];assert all(v!=0x8000000000000000 for v in words)
 # exact rational relative componentwise residual on small matrices
 if n<=20:
  worst=Q(0); worstabs=Q(0)
  for i in range(n):
   for j in range(n):
    terms=[FQ(done.get((i,k),0.))*FQ(done.get((j,k),0.)) for k in range(min(i,j)+1)]
    e=abs(normalized[i][j]-sum(terms,Q(0)));bound=abs(normalized[i][j])+sum(map(abs,terms),Q(0))
    worstabs=max(worstabs,e)
    if bound:worst=max(worst,e/bound)
  out['residual']=dict(max_abs=str(worstabs),max_componentwise_scaled=str(worst))
 fh=hashlib.sha256(b'nv-sparse-llt-factor-ord-v1\0'+struct.pack('<QQQQ',n,M,F,U)+bytes.fromhex(plan)+sd+struct.pack('<QQ',word(scale),word(eps)));g.addwords(fh,words,'Q')
 out['expected']=dict(status='success',factor_words=g.array_fact(words,compact,'Q'),factor_digest=fh.hexdigest(),progress=progress,structural_zero_count=words.count(0))
 return out
def cases():
 a=1-2**-47
 tests=[]
 def T(label,A,**kw):tests.append(ref(label,mat(A),**kw))
 T('single-one',[[1.]])
 T('single-minsub',[[MIN]])
 T('single-maxfinite',[[MAX]])
 T('diagonal-scaled',[[4.,0.],[0.,1.]])
 for tag,x in [('above',math.nextafter(a,0)),('equal',a),('below',math.nextafter(a,1))]:T('threshold-'+tag,[[1.,x],[x,1.]])
 T('exact-structural-positive-zero',[[4.,2.,2.],[2.,4.,1.],[2.,1.,4.]])
 T('product-underflow-pos',[[1.,MIN],[MIN,1.]])
 T('product-underflow-neg',[[1.,-MIN],[-MIN,1.]])
 T('signed-product-underflow-fill',[[1.,MIN,-MIN],[MIN,1.,0.],[-MIN,0.,1.]])
 T('product-overflow',[[MIN,1.],[1.,1.]])
 d=math.nextafter(2**-1023,0)
 T('add-overflow',[[d,0.,1.],[0.,d,1.],[1.,1.,1.]])
 T('normalization-erasure',[[1.,MIN],[MIN,2.]])
 T('earlier-pivot-before-later-erasure',[[2.,2.,0.],[2.,2.,0.],[0.,0.,MIN]])
 T('same-column-erasure-before-pivot',[[2.,2.,0.],[2.,2.,MIN],[0.,MIN,2.]])
 T('indefinite-positive-original-diag',[[1.,2.],[2.,1.]])
 T('singular-positive-original-diag',[[1.,1.],[1.,1.]])
 T('negative-original-diagonal',[[-1.,1.],[1.,4.]])
 # Rebind asymmetry with original full symmetric pattern.
 b=mat([[3.,1.],[1.,3.]])
 x=copy(b); v=float.fromhex('0x1.eb851eb851eb8p-7');w=math.nextafter(v,math.inf)
 setval(x,1,0,word(v));setval(x,0,1,word(w));assert div(v,3.)==div(w,3.)
 tests.append(ref('original-asym-collapse',b,x))
 # Original diagonal/symmetry precedence in canonical scan order.
 x=copy(b);setval(x,1,1,word(-3.));setval(x,1,0,word(2.));tests.append(ref('asym-before-later-negative-diag',b,x))
 x=copy(b);setval(x,0,0,word(-3.));setval(x,1,0,word(2.));tests.append(ref('negative-diag-before-local-asym',b,x))
 # Legacy wire actual can carry ±0, strict canonical cannot. Later raw zero precedes earlier asymmetry.
 for sign in [0,0x8000000000000000]:
  x=copy(b);setval(x,1,1,sign);setval(x,1,0,word(2.));tests.append(ref('legacy-raw-zero-'+('neg' if sign else 'pos'),b,x,ingress='legacy-wire'))
 x=copy(b);setval(x,1,1,0x7ff8000000000042);tests.append(ref('forged-raw-nan',b,x,ingress='forged-only'))
 # Different pattern same n/M/F (filled star pattern); genuine source.
 base=dd(5,[(0,i) for i in range(1,5)]+[(1,2)])
 other=dd(5,[(0,i) for i in range(1,5)]+[(2,3)])
 tests.append(ref('same-nnz-different-pattern',base,other))
 x=copy(base);x['ptr'][1]-=1;tests.append(ref('pointer-interior-rebind-before-raw',base,x,ingress='forged-only'))
 cycle=dd(5,[(0,1),(1,2),(2,3),(3,4),(0,4)])
 cycle2=dd(5,[(0,2),(1,2),(1,3),(3,4),(0,4)])
 assert cycle['ptr']==cycle2['ptr'] and cycle['rows']!=cycle2['rows']
 tests.append(ref('same-pointers-different-rows',cycle,cycle2))
 x=copy(cycle2);x['raw'][-1]=0x7ff8000000000042;tests.append(ref('row-rebind-before-later-raw',cycle,x,ingress='forged-only'))
 tests.append(ref('nnz-mismatch',base,dd(5,[(0,i) for i in range(1,5)])))
 tests.append(ref('axes-mismatch',base,diag(4)))
 x=copy(b);x['ptr'][0]=1;tests.append(ref('pointer-endpoint-mismatch',b,x,ingress='forged-only'))
 x=copy(b);x['kind']='dense';tests.append(ref('hard-cap-before-source-type',b,x,limits={'work':40000001},ingress='dense'))
 tests.append(ref('source-type-dense',b,x,ingress='dense'))
 # Same pattern coefficient revision and non-involution; scale invariance dyadic.
 base=dd(6,[(0,2),(0,4),(1,2),(1,3),(2,5),(3,4),(4,5)])
 order=[2,4,1,5,0,3]
 tests.append(ref('noninvolution-natural',base))
 tests.append(ref('noninvolution-provided',base,order=order))
 x=copy(base);x['raw']=[word(math.ldexp(val(w),500)) for w in x['raw']];tests.append(ref('dyadic-scale-plus500',base,x,order=order))
 x=copy(base);x['raw']=[word(math.ldexp(val(w),-500)) for w in x['raw']];tests.append(ref('dyadic-scale-minus500',base,x,order=order))
 x=dd(6,[(0,2),(0,4),(1,2),(1,3),(2,5),(3,4),(4,5)],[.125,.25,.375,.5,-.625,.75,-.875])
 tests.append(ref('same-pattern-coefficient-revision',base,x,order=order))
 T('grounded-tridiagonal',[[3.,-1.,0.,0.],[-1.,3.,-1.,0.],[0.,-1.,3.,-1.],[0.,0.,-1.,2.]])
 tests.append(ref('disconnected-natural',dd(8,[(0,2),(1,4),(2,3),(4,5),(6,7)])))
 # 100k true diagonal, exact work/cap boundary separately resource.
 for order,label in [(None,'diagonal-100k-natural'),(list(range(1,100000))+[0],'diagonal-100k-rotated')]:
  tests.append(ref(label,diag(100000),order=order,recipe='diagonal'))
 tests.append(ref('star-32-natural',star(32),recipe='star'))
 sx=star(512)
 tests.append(ref('star-512-center-early-work',sx,recipe='star'))
 tests.append(ref('star-512-leaf-first-SPD',sx,order=list(range(1,512))+[0],recipe='star'))
 tests.append(ref('star-774-center-early-work',star(774),recipe='star'))
 # distinct caller capability/resource precedence, same valid tiny source.
 for tag,lim in [('resident',{'resident':91}),('payload',{'payload':8283}),('work',{'work':3234}),('hard',{'resident':8388609})]:
  tests.append(ref('single-cap-'+tag,diag(1),limits=lim))
 return tests
if __name__=='__main__':
 out=dict(schema='20261228-sparse-llt-independent-R2',cases=cases())
 print(json.dumps(out,sort_keys=True,separators=(',',':')))
