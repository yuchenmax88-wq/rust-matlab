#!/usr/bin/env python3
"""Independent public 01c R1 resource reference; no production imports or V holdouts."""
import math,struct,json,hashlib,sys
from collections import Counter
from pathlib import Path
HARD=(8388608,40000000,16777216);META=8192
GROUPS={'OpenMetadata':1024,'Poll':1,'PhysicalRhsWord':4,'AllocateOutput':64,'NormalizeWord':16,
        'ForwardRowSetup':8,'ForwardTerm':16,'ForwardCell':8,'BackwardRowSetup':8,'BackwardTerm':16,'BackwardCell':8,
        'AdoptMetadata':64,'AdoptWord':2,'AdoptBuild':64,'FinalMetadata':1024}
FMAX=sys.float_info.max;MIN=float.fromhex('0x0.0000000000001p-1022')
def bits(x):return struct.unpack('<Q',struct.pack('<d',x))[0]
def words(x):return [bits(v) for v in x]
def sha_words(x):return hashlib.sha256(b''.join(struct.pack('<d',v)for v in x)).hexdigest()
def diag_factor(diag,order=None):
 n=len(diag);scale=max(diag);provided=order is not None;order=list(range(n))if order is None else list(order)
 return dict(n=n,m=n,F=n,d=0,U=0,scale=scale,order=order,provided=provided,source_diagonal=diag,columns=[[(j,math.sqrt(diag[old]/scale))]for j,old in enumerate(order)])
def make_factor(a,order=None):
 n=len(a);provided=order is not None;order=list(range(n))if order is None else list(order);scale=max(abs(v)for row in a for v in row);m=sum(v!=0 for row in a for v in row)
 graph=[{i for i in range(n)if i!=j and a[order[i]][order[j]]!=0}for j in range(n)]
 supp=[]
 for j in range(n):
  rem=sorted(i for i in graph[j]if i>j);supp.append([j,*rem])
  for ii,i in enumerate(rem):
   graph[i].update(rem[:ii]);graph[i].update(rem[ii+1:])
 L={}
 for j,rows in enumerate(supp):
  for i in rows:
   dot=-0.0
   for k in range(j):
    if (i,k)in L and(j,k)in L:dot=dot+L[i,k]*L[j,k]
   x=a[order[i]][order[j]]/scale-dot
   if i==j:
    assert x>0,(a,order,j,x);L[i,j]=math.sqrt(x)
   else:L[i,j]=x/L[j,j]
 cols=[[(i,L[i,j])for i in rows]for j,rows in enumerate(supp)]
 F=sum(map(len,cols));U=sum((len(col)-1)*len(col)//2 for col in cols)
 return dict(n=n,m=m,F=F,d=F-n,U=U,scale=scale,order=order,provided=provided,source_matrix=a,columns=cols)
def quote(f,H,p):
 n,m,F,d=(f[k]for k in ('n','m','F','d'));Q=n*p
 S=8*(n+1)+16*m;Pplan=12*(n+1)+4*m+8*n+4*F+8*d
 BF=S+Pplan+8*F;B=BF+8*H+8*Q;P=B+META
 counts={'OpenMetadata':1,'PhysicalRhsWord':H,'AllocateOutput':1,'NormalizeWord':Q,'ForwardRowSetup':Q,'ForwardTerm':d*p,'ForwardCell':Q,'BackwardRowSetup':Q,'BackwardTerm':d*p,'BackwardCell':Q,'AdoptMetadata':1,'AdoptWord':Q,'AdoptBuild':1,'FinalMetadata':1}
 X=sum(GROUPS[g]*v for g,v in counts.items());assert X==2240+4*H+50*Q+32*d*p
 explic=8+3*p;floor=X+explic;up=floor+(X-2048)//129
 return dict(n=n,p=p,m=m,F=F,d=d,U=f['U'],Q=Q,H=H,source_owner=S,plan_owner=Pplan,packed_factor=8*F,factor_owner=BF,rhs_owner=8*H,output_bytes=8*Q,retained_output=8*Q,resident=B,payload=P,metadata=META,response_bytes=0,nonpoll=X,explicit_polls=explic,meter_upper=(X-2048)//129,work_floor=floor,work_upper=up,group_counts=counts,group_work={g:GROUPS[g]*v for g,v in counts.items()})
class Stop(Exception):pass
def run(f,owner,p,offset=0,strides=None,caps=HARD,cut=None,sample=False,stage='Solve'):
 n=f['n'];strides=(1,n)if strides is None else strides;q=quote(f,len(owner),p)
 work=0;polls=0;since=0;cur=0;peak=0;group=Counter();cnt=Counter();phase='Entry'if stage=='Solve'else'Admission';coords={};current_group=None
 pending=False;reserved=False;requested=None;actual=None;installed=False;cuts=[];events=Counter();first_meter=set();output=[];failure=None
 def snap():
  return dict(work=work,polls=polls,current_resident=cur,peak_resident=peak,groups=dict(group),counts=dict(cnt),pending=pending,
    reserve_requests=cnt['reserve_requests'],successful_reserves=cnt['successful_reserves'],requested_capacity=requested,actual_capacity=actual,
    factor_owner=q['factor_owner']if installed else 0,rhs_owner=q['rhs_owner']if installed else 0,output_capacity=q['output_bytes']if reserved else 0,
    scale_bits=bits(f['scale'])if installed else None)
 def fail(reason,**kw):
  nonlocal failure
  failure=dict(reason=reason,stage=stage,phase=phase,coords=coords.copy(),group=current_group,**kw);raise Stop
 def debit(delta,g):
  nonlocal work,since,current_group
  current_group=g
  if work+delta>caps[1]:fail('WORK_LIMIT',resource='Work',need=work+delta,cap=caps[1],requested_delta=delta)
  work+=delta;group[g]+=1;since+=delta
 def callback(kind,co=None,meter=None):
  nonlocal polls,since,coords,current_group
  coords={}if co is None else co.copy();old=current_group
  if kind=='Entry':polls=1
  else:debit(1,'Poll');polls+=1;since=0;current_group=old
  e=dict(phase=phase,kind=kind,coords=coords.copy(),meter=meter)
  events[kind+(':'+meter if meter else ':'+phase if kind=='Begin'else '')]+=1
  # Exact prefix for all small; large select boundary and first/last/mid RHS phase,
  # first meter in each phase/group and near end known coordinate.
  take=not sample or kind in ('Entry','Admitted','BeforeAlloc','BeforeAdopt','AfterAdopt','BeforePublish','Commit')
  if sample:
   rhs=coords.get('rhs')
   take|=kind=='Begin'and(rhs is None or rhs in (0,p//2,p-1))
   key=(phase,meter)
   if kind=='Meter':
    if key not in first_meter:take=True;first_meter.add(key)
    take|=rhs in (p//2,p-1)and coords.get('permuted_row')in(0,n-1)
    take|=coords.get('physical_word')in(len(owner)//2,len(owner)-1)or coords.get('output_word')in(n*p//2,n*p-1)
  if take:cuts.append(dict(event=e,state=snap()))
  if cut==polls-1:fail('CANCELLED',event=e)
 def phase_begin(ph,kind='Begin',co=None):
  nonlocal phase,current_group
  phase=ph;current_group=None;callback(kind,co)
 def charge(g,co=None):
  nonlocal coords,current_group
  coords={}if co is None else co.copy();current_group=g;d=GROUPS[g]
  if d<=128 and since+d>256:callback('Meter',coords,meter=g)
  debit(d,g)
 def arithmetic(op,x,co):
  nonlocal coords
  coords=co.copy();name=op.replace('forward_','f_').replace('backward_','b_')
  cnt[name+'_attempts']+=1
  if not math.isfinite(x):fail('ARITHMETIC_NONFINITE',operation=op,raw_word=bits(x))
  cnt[name+'_completed']+=1
  return x
 def term(direction,coeff,value,acc,co):
  z=arithmetic(direction+'_product',coeff*value,co)
  acc=arithmetic(direction+'_add',acc+z,co);cnt[direction[0]+'_terms_completed']+=1
  return acc
 try:
  if stage=='Solve':callback('Entry')
  phase='Admission'
  for i,resource in enumerate(('Resident','Work','Payload')):
   if caps[i]>HARD[i]:fail('CAPABILITY',resource=resource,need=caps[i],cap=HARD[i],requested_delta=None)
  installed=True;cur=peak=q['factor_owner']+q['rhs_owner']
  for resource,key,i in [('Resident','resident',0),('Payload','payload',2),('Work','work_floor',1)]:
   if q[key]>caps[i]:fail(resource.upper()+'_LIMIT',resource=resource,need=q[key],cap=caps[i],requested_delta=q[key]if i==1 else None)
  if stage=='Quote':return dict(quote=q,outcome='SUCCESS',final=snap())
  debit(1024,'OpenMetadata');debit(1,'Poll');since=0
  phase_begin('Admission','Admitted')
  phase_begin('RhsPhysicalScan')
  for i in range(len(owner)):
   co={'physical_word':i};charge('PhysicalRhsWord',co);cnt['physical_attempts']+=1
   x=owner[i]
   if not math.isfinite(x):fail('B_NONFINITE',operation='rhs_nonfinite',raw_word=bits(x))
   cnt['physical_completed']+=1
  phase_begin('Allocate','BeforeAlloc');charge('AllocateOutput');cnt['reserve_requests']+=1;requested=q['output_bytes'];actual=requested;cnt['successful_reserves']+=1;reserved=True;cur=peak=q['resident']
  cols=f['columns'];inc=[[]for _ in range(n)];ptr=[0]
  for j,col in enumerate(cols):
   for t,(i,l)in enumerate(col[1:],1):inc[i].append((j,ptr[-1]+t,l))
   ptr.append(ptr[-1]+len(col))
  iptr=[0]
  for row in inc:iptr.append(iptr[-1]+len(row))
  for r in range(p):
   phase_begin('NormalizeColumn',co={'rhs':r});bnew=[]
   for i in range(n):
    co={'rhs':r,'original_row':i};charge('NormalizeWord',co);cnt['normalization_attempts']+=1
    a=owner[offset+i*strides[0]+r*strides[1]];z=a/f['scale']
    if not math.isfinite(z):fail('B_NORMALIZATION_NONFINITE',operation='rhs_normalization_nonfinite',raw_word=bits(z),original_raw_word=bits(a))
    if a!=0 and z==0:fail('B_NORMALIZATION_ERASURE',operation='rhs_normalization_erasure',raw_word=bits(z),original_raw_word=bits(a))
    bnew.append(z);cnt['normalization_completed']+=1;cnt['output_initialized']+=1
   # Independent logical new-coordinate reference, unpermute only when completed.
   x=[bnew[i]for i in f['order']]
   phase_begin('Forward',co={'rhs':r})
   for j in range(n):
    co={'rhs':r,'permuted_row':j};charge('ForwardRowSetup',co);cnt['f_row_setup_completed']+=1
    base=dict(co,original_row=f['order'][j]);acc=-0.0
    for t,(k,s,l)in enumerate(inc[j]):
     c=dict(base,term_slot=iptr[j]+t);charge('ForwardTerm',c)
     c=dict(c,prior_row=k,csc_slot=s);acc=term('forward',l,x[k],acc,c)
    c=dict(base,csc_slot=ptr[j]);charge('ForwardCell',c)
    z=arithmetic('forward_subtract',x[j]-acc,c);x[j]=arithmetic('forward_divide',z/cols[j][0][1],c)
    cnt['f_stores']+=1;cnt['f_rows_completed']+=1
   phase_begin('Backward',co={'rhs':r})
   for j in range(n-1,-1,-1):
    co={'rhs':r,'permuted_row':j};charge('BackwardRowSetup',co);cnt['b_row_setup_completed']+=1
    base=dict(co,original_row=f['order'][j]);acc=-0.0
    for t,(i,l)in enumerate(cols[j][1:],1):
     c=dict(base,term_slot=ptr[j]+t);charge('BackwardTerm',c)
     c=dict(c,prior_row=i,csc_slot=ptr[j]+t);acc=term('backward',l,x[i],acc,c)
    c=dict(base,csc_slot=ptr[j]);charge('BackwardCell',c)
    z=arithmetic('backward_subtract',x[j]-acc,c);x[j]=arithmetic('backward_divide',z/cols[j][0][1],c)
    cnt['b_stores']+=1;cnt['b_rows_completed']+=1
   cnt['columns_completed']+=1
   for j,i in enumerate(f['order']):bnew[i]=x[j]
   output.extend(bnew)
  phase_begin('Adopt','BeforeAdopt');charge('AdoptMetadata');cnt['adopt_metadata_completed']+=1
  for i in range(n*p):
   co={'output_word':i};charge('AdoptWord',co);cnt['adoption_attempts']+=1
   assert math.isfinite(output[i]);cnt['adoption_completed']+=1
  charge('AdoptBuild');cnt['adopt_build_completed']+=1;pending=True
  phase_begin('Adopt','AfterAdopt');phase_begin('Publish','BeforePublish');charge('FinalMetadata');phase_begin('Publish','Commit')
 except Stop:
  return dict(quote=q,outcome=failure,final=snap(),cuts=cuts,events=dict(events),pending_reclaimed=pending)
 assert q['nonpoll']+polls==work and q['work_floor']<=work<=q['work_upper']
 return dict(quote=q,outcome='SUCCESS',final=snap(),cuts=cuts,events=dict(events),output_digest=sha_words(output),output_words=words(output)if n*p<=32 else None,pending_reclaimed=False)
def make_cases():
 cases={}
 def add(name,f,b,p=1,offset=0,strides=None,**kw):cases[name]=(f,b,p,offset,strides,kw)
 add('scalar1',diag_factor([1]),[1.5])
 add('scalar-multi',diag_factor([2]),[2.,-0.,-4.],3)
 add('scalar-norm-inf',diag_factor([MIN]),[1.])
 add('scalar-norm-erasure',diag_factor([FMAX]),[MIN])
 add('forward-div-overflow',diag_factor([1,MIN]),[0.,FMAX])
 add('backward-div-overflow',diag_factor([1,MIN]),[0.,1.])
 a=[[1.,-.5],[-.5,1.]]
 add('forward-sub-overflow',make_factor(a),[FMAX,FMAX])
 add('backward-sub-overflow',make_factor(a),[.75*FMAX,.3*FMAX])
 add('forward-add-overflow',make_factor([[1.,0.,.625],[0.,1.,.625],[.625,.625,1.]]),[FMAX,FMAX,0.])
 add('backward-add-overflow',make_factor([[1.,.625,.625],[.625,1.,.390625],[.625,.390625,1.]]),[0.,.5*FMAX,.5*FMAX])
 add('product-underflow',make_factor([[1.,MIN],[MIN,1.]]),[.5,-0.])
 a=[[1.,.25,0.],[.25,1.,.25],[0.,.25,1.]]
 add('chain-natural-zero',make_factor(a),[0.,-0.,0.])
 add('chain-rotate-zero',make_factor(a,[1,2,0]),[0.,-0.,0.])
 add('chain-noninvol-multi',make_factor(a,[2,0,1]),[1.,-2.,3.,4.,-1.,7.],2)
 add('chain-affine-hidden',make_factor(a,[2,0,1]),[float(i-12)for i in range(24)],2,offset=20,strides=(-2,-8))
 add('earlier-arith-before-late-erasure',diag_factor([2,2*MIN]),[0.,FMAX,MIN,0.],2)
 add('late-erasure-after-completed',diag_factor([2,1]),[2.,1.,MIN,0.],2)
 add('same-column-erasure-before-arith',diag_factor([2*MIN,2]),[FMAX,MIN]) # second normalize erases before first row would overflow.
 add('diag129-meter',diag_factor([1.]*129),[float(i%5-2)for i in range(129)])
 owner=[float(i-12)for i in range(24)];owner[1]=float('inf');add('affine-hidden-nonfinite-guard',make_factor(a,[2,0,1]),owner,2,offset=20,strides=(-2,-8))
 return cases
def serial_case(name,f,b,p,offset,strides,opts):
 r=run(f,b,p,offset,strides,**opts)
 r['input']=dict(test_only_malformed_rhs=name.startswith('affine-hidden-nonfinite'),n=f['n'],order=f['order']if f['n']<=512 else ('natural'if f['order'][:3]==[0,1,2]else'rotate'),order_kind='Provided'if f['provided']else'Natural',source_matrix_words=[words(row)for row in f['source_matrix']]if 'source_matrix'in f else None,source_diagonal_words=words(f['source_diagonal'])if 'source_diagonal'in f and f['n']<=512 else None,source_diagonal_uniform=bits(f['source_diagonal'][0])if 'source_diagonal'in f and f['n']>512 else None,factor_scale_bits=bits(f['scale']),rhs_words=words(b)if len(b)<=512 else None,rhs_digest=sha_words(b),offset=offset,strides=strides or(1,f['n']),p=p,columns=[[(i,bits(v))for i,v in c]for c in f['columns']]if f['n']<=512 else None)
 return r
def main(out):
 small={};large={};cases=make_cases()
 for name,(f,b,p,offset,strides,opts)in cases.items():
  small[name]=serial_case(name,f,b,p,offset,strides,opts)
 # source matrix identity and scale documented externally; resource factors derived independently.
 for name in ('scalar1','chain-noninvol-multi','chain-affine-hidden'):
  f,b,p,offset,strides,opts=cases[name];q=small[name]['quote'];W=small[name]['final']['work']
  for suffix,caps in [('exact',(q['resident'],W,q['payload'])),('resident-1',(q['resident']-1,W,q['payload'])),('payload-1',(q['resident'],W,q['payload']-1)),('work-1',(q['resident'],W-1,q['payload'])),('floor-1',(q['resident'],q['work_floor']-1,q['payload'])),('hard-all',tuple(v+1 for v in HARD)),('hard-work',(HARD[0],HARD[1]+1,HARD[2])),('hard-payload',(HARD[0],HARD[1],HARD[2]+1)),('all-zero',(0,0,0))]:
   r=serial_case(name,f,b,p,offset,strides,dict(caps=caps));r['caps']=caps;small[name+'-'+suffix]=r
 # genuine large cases, sparse diagonal only. No dense n².
 pattern=[1.,-2.,0.,-0.,2**-20,-2**20,1.5]
 def rhs(k):return [pattern[i%len(pattern)]for i in range(k)]
 for name,f,b,p in [('diag100k-natural',diag_factor([1.]*100000),rhs(100000),1),('diag100k-rotate',diag_factor([1.]*100000,list(range(1,100000))+[0]),rhs(100000),1),('scalar100k-rhs',diag_factor([1.]),rhs(100000),100000),('diag100-p1000',diag_factor([1.]*100),rhs(100000),1000)]:
  large[name]=serial_case(name,f,b,p,0,None,dict(sample=True));q=large[name]['quote'];W=large[name]['final']['work']
  for suffix,caps in [('exact',(q['resident'],W,q['payload'])),('resident-1',(q['resident']-1,W,q['payload'])),('payload-1',(q['resident'],W,q['payload']-1)),('work-1',(q['resident'],W-1,q['payload'])),('floor-1',(q['resident'],q['work_floor']-1,q['payload']))]:
   r=serial_case(name,f,b,p,0,None,dict(sample=True,caps=caps));r['caps']=caps;large[name+'-'+suffix]=r
 for title,data in [('small',small),('large',large)]:
  path=Path(out)/('nv-sparse-01c-public-resource-'+title+'.json');path.write_text(json.dumps(data,sort_keys=True,separators=(',',':'))+'\n')
  print(title,len(data),hashlib.sha256(path.read_bytes()).hexdigest(),path.stat().st_size)
  for name,r in data.items():
   q=r['quote'];o=r['outcome'];st=r['final'];print(name,'W',st['work'],'polls',st['polls'],'B',q['resident'],'P',q['payload'],'cuts',len(r['cuts']), 'status',o if isinstance(o,str)else(o['reason'],o['phase'],o.get('operation')))
if __name__=='__main__':main(sys.argv[1])
