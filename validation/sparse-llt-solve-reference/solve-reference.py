#!/usr/bin/env python3
"""Independent exact RN, graph and original-coordinate reference, 01c R1.
No production output or product implementation consumed. Public synthetic cases.
"""
import pathlib,sys,importlib.util,math,struct,json,hashlib
from fractions import Fraction as Q
HERE=pathlib.Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('v',HERE/'numeric-reference.py');v=importlib.util.module_from_spec(spec);spec.loader.exec_module(v)
g=v.g;MAX=v.MAX;MIN=v.MIN;FQ=Q.from_float
HARD=dict(resident=8388608,work=40000000,payload=16777216)
def words(xs):return [v.word(x) for x in xs]
def rhs(n,columns):
 p=len(columns);assert all(len(c)==n for c in columns)
 return dict(axes=[n,p],parent_axes=[n,p],offset=0,strides=[1,n],owner=words([x for c in columns for x in c]),kind='dense',ingress='canonical')
def repeating(n,p,pattern):
 owner=words([pattern[i%len(pattern)] for i in range(n*p)])
 return dict(axes=[n,p],parent_axes=[n,p],offset=0,strides=[1,n],owner=owner,kind='dense',ingress='canonical',recipe=dict(kind='repeat',pattern=words(pattern)))
def view(parent_axes,axes,offset,strides,xs,ingress='view'):
 assert math.prod(parent_axes)==len(xs)
 return dict(axes=list(axes),parent_axes=list(parent_axes),offset=offset,strides=list(strides),owner=words(xs),kind='view',ingress=ingress)
def factor_ref(A,order=None,recipe=None):
 f=v.ref('factor',A,order=order,recipe=recipe);assert f['expected']['status']=='success'
 n=A['n'];p,q,kind=g.order(n,order);C=g.sym_structure(A)
 L,parent=g.analytic_structure(A,p,q,recipe) if n>64 and recipe else g.explicit_clique(C,p,q)
 lp,lr,ip,pairs=g.materialize(L,parent);assert g.rawsha(lp)==f['plan']['Lptr']['sha256'] and g.rawsha(lr)==f['plan']['Lrow']['sha256']
 scale=v.val(f['scale_bits'])
 if 'words' in f['expected']['factor_words']:packed=[v.val(w) for w in f['expected']['factor_words']['words']]
 elif recipe=='diagonal':
  packed=[v.sqr(v.div(v.val(A['raw'][p[j]]),scale)) for j in range(n)]
 elif recipe=='star':
  # Leaf-first special formula independent of 01b general recurrence.
  assert p[-1]==0
  packed=[];dot=0.
  for j in range(n-1):
   old=p[j];s=A['ptr'][old];assert A['rows'][s]==0 and A['rows'][s+1]==old
   diag=v.sqr(v.div(v.val(A['raw'][s+1]),scale));off=v.div(v.div(v.val(A['raw'][s]),scale),diag)
   packed.extend([diag,off]);dot=v.add(dot,v.mul(off,off))
  packed.append(v.sqr(v.sub(v.div(v.val(A['raw'][0]),scale),dot)))
 else:raise ValueError('unsupported compact factor recipe')
 assert g.rawsha(words(packed),'Q')==f['expected']['factor_words']['sha256']
 return f,p,q,L,lp,lr,ip,pairs,packed
def exact_solve(A,B):
 n=len(A);a=[row[:]+[B[i]] for i,row in enumerate(A)]
 for k in range(n):
  assert a[k][k]
  for i in range(k+1,n):
   w=a[i][k]/a[k][k]
   for j in range(k,n+1):a[i][j]-=w*a[k][j]
 x=[Q(0)]*n
 for i in range(n-1,-1,-1):x[i]=(a[i][n]-sum((a[i][j]*x[j] for j in range(i+1,n)),Q(0)))/a[i][i]
 return x
def quote(n,p,F,H,BF):
 Qn=n*p;d=F-n;B=BF+8*H+8*Qn;X=2240+4*H+50*Qn+32*d*p;explicit=8+3*p
 return dict(n=n,p=p,F=F,d=d,Q=Qn,H=H,BF=BF,rhs_owner=8*H,output=8*Qn,B=B,payload=B+8192,metadata=8192,fixed_nonpoll=X,explicit=explicit,floor=X+explicit,upper=X+explicit+(X-2048)//129)
def ref(label,A,b,order=None,recipe=None,limits=None,group=None):
 f,pmap,qmap,L,lp,lr,ip,pairs,packed=factor_ref(A,order,recipe)
 n=A['n'];F=len(lr);scale=v.val(f['scale_bits']);D={(i,j):packed[s] for j,col in enumerate(L) for s,i in enumerate(col,lp[j])}
 cap=dict(HARD,**(limits or {}));axes=b['axes'];H=len(b['owner']);p=axes[1] if len(axes)==2 else 0
 qr=quote(n,p,F,H,f['quote_arithmetic']['retained'])
 out=dict(label=label,reuse_group=group or label,factor_source=f['plan_source'],provided=f['provided'],factor=dict(n=n,M=f['plan']['M'],F=F,U=f['plan']['U'],order=f['order'],pattern_digest=f['plan']['pattern_digest'],plan_digest=f['plan']['plan_digest'],source_digest=f['source_digest'],factor_digest=f['expected']['factor_digest'],scale_bits=f['scale_bits'],threshold_bits=f['threshold_bits'],retained=f['quote_arithmetic']['retained'],packed=f['expected']['factor_words'],Lptr=f['plan']['Lptr'],Lrow=f['plan']['Lrow']),rhs={k:y for k,y in b.items() if k!='owner'},limits=cap,quote_arithmetic=qr)
 out['rhs']['owner']=g.array_fact(b['owner'],len(b['owner'])>256,'Q')
 prog={k:0 for k in ('physical_checked','normalize_attempts','normalized','initialized','forward_setups','forward_product_attempts','forward_products','forward_add_attempts','forward_adds','forward_terms','forward_subtract_attempts','forward_subtracts','forward_divide_attempts','forward_divides','forward_stores','forward_rows','backward_setups','backward_product_attempts','backward_products','backward_add_attempts','backward_adds','backward_terms','backward_subtract_attempts','backward_subtracts','backward_divide_attempts','backward_divides','backward_stores','backward_rows','columns','adoption_attempts','adopted')}
 def reject(code,phase,**fields):
  out['expected']=dict(status='refused',code='R_A04_SPLLTS_'+code,phase=phase,progress=dict(prog),**fields);return out
 def md(stage,lim):
  if stage=='solve':
   for k in HARD:
    if lim[k]>HARD[k]:return 'CAPABILITY',dict(resource=k,need=lim[k],cap=HARD[k])
  if b.get('kind') not in ('dense','view'):return 'TYPE',{}
  if len(axes)!=2 or any(x<=0 or x>100000 for x in axes) or axes[0]!=n or n*p>100000:return 'SHAPE',{}
  if b.get('wrong_type'):return 'TYPE',{}
  if b.get('bad_layout'):return 'LAYOUT',{}
  assert math.prod(b['parent_axes'])==H and H<=100000
  for k,w in (('resident',qr['B']),('payload',qr['payload']),('work',qr['floor'])):
   if w>lim[k]:return k.upper()+'_LIMIT',dict(resource=k,need=w,cap=lim[k])
  return None
 qerr=md('quote',HARD)
 out['quote_expected']=dict(status='valid') if qerr is None else dict(status='refused',code='R_A04_SPLLTS_'+qerr[0],**qerr[1])
 merr=md('solve',cap)
 if merr:return reject(merr[0],'Admission',**merr[1])
 vals=[v.val(w) for w in b['owner']]
 for i,x in enumerate(vals):
  if not math.isfinite(x):return reject('B_NONFINITE','RhsPhysicalScan',physical_word=i,operation='rhs_nonfinite',raw=v.word(x))
  prog['physical_checked']+=1
 # independent logical x′ array gathered once per RHS, then inverse scatter
 # to original coordinates (not E's direct original indexed lane storage).
 # Logical term support from independently computed graph, row incidence list
 # assembled as column lists of previous k with structural L[i,k] present.
 previous=[[] for _ in range(n)]
 for j,col in enumerate(L):
  for i in col[1:]:previous[i].append(j)
 result=[];original_rhs=[]
 for r in range(p):
  a=[];orig=[]
  for i in range(n):
   physical=b['offset']+i*b['strides'][0]+r*b['strides'][1]
   assert 0<=physical<H
   x=vals[physical];orig.append(x);prog['normalize_attempts']+=1;z=v.div(x,scale)
   if not math.isfinite(z):return reject('B_NORMALIZATION_NONFINITE','NormalizeColumn',rhs=r,original_row=i,physical_word=physical,operation='rhs_normalization_nonfinite',raw=v.word(z),original_raw=v.word(x))
   if x and not z:return reject('B_NORMALIZATION_ERASURE','NormalizeColumn',rhs=r,original_row=i,physical_word=physical,operation='rhs_normalization_erasure',raw=v.word(z),original_raw=v.word(x))
   a.append(z);prog['normalized']+=1;prog['initialized']+=1
  z=[a[i] for i in pmap]
  original_rhs.append(orig)
  for mode in ('forward','backward'):
   phase=mode.capitalize()
   for j in range(n) if mode=='forward' else range(n-1,-1,-1):
    coord=dict(rhs=r,permuted_row=j,original_row=pmap[j]);prog[mode+'_setups']+=1;dot=-0.
    for k in previous[j] if mode=='forward' else L[j][1:]:
     if mode=='forward':
      l=D[j,k];slot=lp[k]+L[k].index(j);term=ip[j]+previous[j].index(k)
     else:
      l=D[k,j];slot=lp[j]+L[j].index(k);term=slot
     tc=dict(coord,prior_row=k,term_slot=term,csc_slot=slot)
     prog[mode+'_product_attempts']+=1;t=v.mul(l,z[k]);assert math.isfinite(t),'valid factor product overflow contradiction'
     prog[mode+'_products']+=1;prog[mode+'_add_attempts']+=1;x=v.add(dot,t)
     if not math.isfinite(x):return reject('ARITHMETIC_NONFINITE',phase,operation=mode+'_add',raw=v.word(x),**tc)
     dot=x;prog[mode+'_adds']+=1;prog[mode+'_terms']+=1
    sc=dict(coord,csc_slot=lp[j]);prog[mode+'_subtract_attempts']+=1;num=v.sub(z[j],dot)
    if not math.isfinite(num):return reject('ARITHMETIC_NONFINITE',phase,operation=mode+'_subtract',raw=v.word(num),**sc)
    prog[mode+'_subtracts']+=1;prog[mode+'_divide_attempts']+=1;x=v.div(num,D[j,j])
    if not math.isfinite(x):return reject('ARITHMETIC_NONFINITE',phase,operation=mode+'_divide',raw=v.word(x),**sc)
    prog[mode+'_divides']+=1;z[j]=x;prog[mode+'_stores']+=1;prog[mode+'_rows']+=1
  # scatter independent reference only; result physical original column-major
  x=[0.]*n
  for j,value in enumerate(z):x[pmap[j]]=value
  result.extend(x);prog['columns']+=1
 prog['adoption_attempts']=prog['adopted']=len(result)
 assert len(result)==n*p and prog['forward_terms']==prog['backward_terms']==p*(F-n)
 # Exact original-coordinate rational residual/energy and exact linear solve
 # for small fixtures only; large diagonal identity has direct O(n*p) proof.
 if n<=12 and p<=8:
  mat=[[Q(0)]*n for _ in range(n)];norm=[[Q(0)]*n for _ in range(n)]
  for j in range(n):
   for s in range(A['ptr'][j],A['ptr'][j+1]):
    i=A['rows'][s];u=v.val(A['raw'][s]);mat[i][j]=FQ(u);norm[i][j]=FQ(v.div(u,scale))
  metrics=[]
  for r in range(p):
   bb=[FQ(x) for x in original_rhs[r]];xx=[FQ(x) for x in result[r*n:(r+1)*n]]
   original=exact_solve(mat,bb);normalized=exact_solve(norm,[FQ(v.div(x,scale)) for x in original_rhs[r]])
   Ax=[sum((mat[i][j]*xx[j] for j in range(n)),Q(0)) for i in range(n)]
   res=[abs(Ax[i]-bb[i]) for i in range(n)]
   denom=[abs(bb[i])+sum((abs(mat[i][j]*xx[j]) for j in range(n)),Q(0)) for i in range(n)]
   metrics.append(dict(original_truth=[str(x) for x in original],rounded_normalized_truth=[str(x) for x in normalized],max_abs=str(max(res)),max_componentwise_scaled=str(max((e/d if d else Q(0) for e,d in zip(res,denom)),default=Q(0))),energy_A=str(sum((x*y for x,y in zip(xx,Ax)),Q(0))),energy_B=str(sum((x*y for x,y in zip(xx,bb)),Q(0)))))
  out['metrics']=metrics
 if recipe=='star' and n>64 and p<=4:
  # Independent sparse exact reconstruction, O(M*p), no dense n*n.
  metrics=[]
  for r in range(p):
   xx=[FQ(x) for x in result[n*r:n*(r+1)]];bb=[FQ(x) for x in original_rhs[r]]
   Ax=[Q(0)]*n;bound=[abs(x) for x in bb]
   for j in range(n):
    for s in range(A['ptr'][j],A['ptr'][j+1]):
     i=A['rows'][s];t=FQ(v.val(A['raw'][s]))*xx[j];Ax[i]+=t;bound[i]+=abs(t)
   rr=[abs(x-y) for x,y in zip(Ax,bb)]
   metrics.append(dict(max_abs=str(max(rr)),max_componentwise_scaled=str(max((x/y if y else Q(0) for x,y in zip(rr,bound)),default=Q(0))),energy_A=str(sum((x*y for x,y in zip(xx,Ax)),Q(0))),energy_B=str(sum((x*y for x,y in zip(xx,bb)),Q(0)))))
  out['sparse_metrics']=metrics
 if recipe=='diagonal' and all(w==v.word(1.) for w in A['raw']):
  assert all(x==y for x,y in zip(result,(z for b in original_rhs for z in b)))
  energy=sum((FQ(x)**2 for x in result),Q(0))
  out['identity_exact']=dict(residual='0',energy_A=str(energy),energy_B=str(energy))
 out['expected']=dict(status='success',output=g.array_fact(words(result),len(result)>256,'Q'),progress=prog)
 return out
def cases():
 out=[]
 def T(label,A,B,**kw):
  a=v.mat(A);out.append(ref(label,a,rhs(len(A),B),**kw))
 T('single-one',[[1.]],[[1.]])
 T('single-signed-zeros',[[1.]],[[0.],[-0.]])
 T('b-normalization-overflow',[[MIN]],[[1.]])
 T('b-normalization-erasure',[[MAX]],[[MIN]])
 T('negative-b-normalization-erasure',[[MAX]],[[-MIN]])
 T('forward-divide-overflow',[[1.,0.],[0.,MIN]],[[0.,MAX]])
 T('backward-divide-overflow',[[1.,0.],[0.,MIN]],[[0.,1.]])
 T('forward-subtract-overflow',[[1.,-.5],[-.5,1.]],[[MAX,MAX]])
 T('backward-subtract-overflow',[[1.,-.5],[-.5,1.]],[[.75*MAX,.3*MAX]])
 T('forward-add-overflow',[[1.,0.,.625],[0.,1.,.625],[.625,.625,1.]],[[MAX,MAX,0.]])
 T('backward-add-overflow',[[1.,.625,.625],[.625,1.,.390625],[.625,.390625,1.]],[[0.,.5*MAX,.5*MAX]])
 T('ordinary-product-underflow',[[1.,MIN],[MIN,1.]],[[.5,0.],[-.5,-0.]])
 T('signed-zero-natural',[[1.,.25,0.],[.25,1.,.25],[0.,.25,1.]],[[0.,-0.,0.]])
 T('signed-zero-rotate',[[1.,.25,0.],[.25,1.,.25],[0.,.25,1.]],[[0.,-0.,0.]],order=[1,2,0])
 T('first-column-arithmetic-before-later-erase',[[2.,0.],[0.,2*MIN]],[[0.,MAX],[MIN,0.]])
 T('second-column-erase-after-first-complete',[[2.,0.],[0.,1.]],[[2.,1.],[MIN,0.]])
 T('same-column-erase-before-triangular',[[2*MIN,0.],[0.,2.]],[[MAX,MIN]])
 T('first-rhs-success-second-backward-overflow',[[1.,0.],[0.,MIN]],[[1.,MIN],[0.,1.]])
 T('stored-structural-zero-terms',[[4.,2.,2.],[2.,4.,1.],[2.,1.,4.]],[[1.,-2.,3.],[0.,-0.,1.]])
 # noninvolutory order, same immutable factor across successive calls.
 a=v.dd(6,[(0,2),(0,4),(1,2),(1,3),(2,5),(3,4),(4,5)])
 p=[2,4,1,5,0,3]
 B=[[1.,2.,3.,4.,5.,6.],[-1.,2.,-3.,4.,-5.,6.],[0.,-0.,1.5,-2.5,MIN,0.]]
 # scale >1, minsub normalization deliberately erases; ordinary success fixture below has no minsub
 B[2][4]=2**-500
 out.append(ref('noninvolution-natural',a,rhs(6,B)))
 out.append(ref('noninvolution-provided-multirhs',a,rhs(6,B),order=p,group='reuse-grid6'))
 out.append(ref('same-factor-repeated-load',a,rhs(6,[[6.,-5.,4.,-3.,2.,-1.]]),order=p,group='reuse-grid6'))
 # reversed rows and columns, with full hidden finite owner. Shape [6,2] logical, parent [8,4].
 owner=[float(i-16)/8 for i in range(32)]
 b=view([8,4],[6,2],5+8*2,[-1,-8],owner)
 out.append(ref('same-factor-reversed-affine-load',a,b,order=p,group='reuse-grid6'))
 # Hidden nonfinite before any normalization/arithmetic (private forged only).
 t=v.mat([[2.,0.],[0.,2*MIN]])
 b=view([3,3],[2,2],0,[1,3],[0.,MAX,math.nan,MIN,0.,1.,2.,3.,4.],ingress='forged-hidden-nonfinite')
 out.append(ref('hidden-nonfinite-before-arithmetic',t,b))
 b=view([3,3],[2,2],0,[1,3],[0.,MAX,9.,MIN,0.,1.,2.,3.,4.])
 out.append(ref('finite-hidden-owner-visible-first-overflow',t,b))
 b=view([3,3],[2,2],1,[1,3],[1.,2.,3.,4.,5.,6.,7.,8.,9.]);out.append(ref('finite-padded-affine',v.mat([[2.,.5],[.5,1.]]),b,order=[1,0]))
 # coefficient revisions with same structure and same RHS, separate immutable factors.
 anew=v.dd(6,[(0,2),(0,4),(1,2),(1,3),(2,5),(3,4),(4,5)],[.125,.25,.375,.5,-.625,.75,-.875])
 out.append(ref('same-pattern-new-revision',anew,rhs(6,B),order=p,group='new-grid6-revision'))
 out.append(ref('original-factor-after-new-revision',a,rhs(6,B),order=p,group='reuse-grid6'))
 # genuine metadata wrong rows/rank/type; forged over-carrier-cap intentionally not public admission.
 a2=v.mat([[1.,0.],[0.,1.]])
 out.append(ref('wrong-rhs-rows',a2,rhs(1,[[1.]])))
 b=rhs(2,[[1.,2.]]);b['axes']=[2];b['parent_axes']=[2];b['strides']=[1];b['ingress']='rank1'
 out.append(ref('rhs-rank1',a2,b))
 b=rhs(2,[[1.,2.]]);b['kind']='sparse';b['ingress']='sparse'
 out.append(ref('rhs-sparse-type',a2,b))
 b=rhs(1,[[1.]]);b['axes']=[2,50001];b['ingress']='forged-shape-overcap'
 out.append(ref('rhs-logical-over-dense-cap',a2,b))
 b=rhs(2,[[1.,2.]]);b['wrong_type']=True;b['ingress']='forged-nonnative-type'
 out.append(ref('rhs-dense-wrong-type',a2,b))
 b=rhs(1,[[1.]]);b['wrong_type']=True;b['ingress']='forged-nonnative-type'
 out.append(ref('rhs-shape-before-dense-type',a2,b))
 b=rhs(2,[[1.,2.]]);b['axes']=[2,0];b['ingress']='forged-zero-shape'
 out.append(ref('rhs-zero-axis',a2,b))
 b=rhs(2,[[1.,2.]]);b['bad_layout']=True;b['ingress']='forged-layout'
 out.append(ref('rhs-dense-layout',a2,b))
 b=rhs(2,[[1.,2.]]);b['kind']='sparse';b['ingress']='sparse'
 out.append(ref('hard-work-before-type',a2,b,limits={'work':40000001}))
 # exact static admission control scalar.
 a1=v.diag(1);b=rhs(1,[[1.]])
 for tag,lim in [('resident',{'resident':95}),('payload',{'payload':8287}),('work',{'work':2304}),('hard-resident',{'resident':8388609})]:
  out.append(ref('single-cap-'+tag,a1,b,limits=lim))
 # true dense capacity and original-coordinate indexing.
 pat=[1.,-2.,0.,-0.,2**-20,-2**20,1.5]
 out.append(ref('n100k-natural',v.diag(100000),repeating(100000,1,pat),recipe='diagonal'))
 out.append(ref('n100k-rotate',v.diag(100000),repeating(100000,1,pat),recipe='diagonal',order=list(range(1,100000))+[0]))
 out.append(ref('n1-p100k',v.diag(1),repeating(1,100000,pat),recipe='diagonal'))
 out.append(ref('n100-p1000',v.diag(100),repeating(100,1000,[1.,-2.,3.,0.,-0.]),recipe='diagonal',order=list(range(1,100))+[0]))
 out.append(ref('leaf-first-SPD-star512',v.star(512),repeating(512,1,[1.,-2.,3.,.25]),recipe='star',order=list(range(1,512))+[0]))
 return out
if __name__=='__main__':
 print(json.dumps(dict(schema='20261228-sparse-llt-solve-independent-R1',cases=cases()),sort_keys=True,separators=(',',':')))
