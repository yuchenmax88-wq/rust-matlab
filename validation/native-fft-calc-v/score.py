#!/usr/bin/env python3
"""N7e2 source-free independent ordinary FFT numerical and wire scoring."""
import argparse,itertools,json,math,pathlib,struct,subprocess,sys,time
from carriers import A,arr,pair,U,H,sha,words,PZ,NZ,MS,MF,obj
from mpref import direct,analytic_input,analytic_spectrum,compare

def fromword(w):return struct.unpack('<d',struct.pack('<Q',w))[0]
def vals(a):return [complex(fromword(x),fromword(y))for x,y in zip(a.re,a.im if a.im is not None else itertools.repeat(PZ,len(a.re)))]
def make(shape,xs,real=False):
 xs=list(xs);a=arr(shape,(U(x.real)for x in xs));return a if real else pair(a,arr(shape,(U(x.imag)for x in xs)))
def inp(a,name='A',path='a'):return (name,path,'nvarray1'if a.im is None else'nvcompl1',a)
def work(n,c,inv):
 L=n.bit_length()-1 if n else 0;B=n*L//2;T=max(n-1,0);Q=n if inv and n>1 else 0
 return ((5 if c else 4)*n+4*T+22*B+8*Q+2*n,dict(copied_pairs=n,twiddles=T,butterflies=B,normalized_pairs=Q,adoption_words=2*n))
def plan(label,a,direction='forward',fmt=None,mode='direct',select='Z',same=False,override=None):
 n=len(a.re);c=a.im is not None;op='ifft'if direction=='inverse'else'fft';source='Z='+op+'(A);';ins=[inp(a)];counts=(0,0,0);input_components=n*(2 if c else 1);owners=2 if c else 1
 expected=override;original=vals(a);rmode=mode=='roundtrip';inverse=direction=='inverse';scale_case=mode.startswith('analytic')
 if mode=='same_owner':
  assert not c;source='C=complex(A,A);Z='+op+'(C);';counts=(1,0,0);original=[complex(x.real,x.real)for x in original];c=True
 if mode=='alias_input':source='B=A;Z='+op+'(B);'
 if mode=='two_names':ins.append(inp(a,'B','a'));source='Z='+op+'(B);'
 ops=[dict(direction=direction,input_dtype='complex128'if c else'f64',n=n,shared=same or mode=='same_owner',work=work(n,c,inverse)[0],counts=work(n,c,inverse)[1])]
 if mode=='roundtrip':
  assert direction=='forward';source='F=fft(A);Z=ifft(F);';ops.append(dict(direction='inverse',input_dtype='complex128',n=n,shared=False,work=work(n,True,True)[0],counts=work(n,True,True)[1]));expected=original
 if expected is None:expected=direct(original,inverse)
 if select!='Z':
  assert select in ('X','Y');source+='X=real(Z);Y=imag(Z);';counts=(counts[0],1,1)
 nv=len(ops);newowners=2*nv;output_components=n*(2 if select=='Z'else 1);h=16+8*len(a.shape)if fmt!='nvdense1'else 24;disk=h+8*output_components if fmt else 0
 total=3*input_components+sum(x['work']for x in ops)+(3*output_components+h//8 if fmt else output_components)
 receipt=dict(kernels_started=nv+sum(counts),scale_calls=0,gemm_calls=0,view_calls=sum(counts),materialize_calls=0,input_owners=owners,accepted_allocations=owners+newowners,resident_peak_bytes=8*(input_components+2*n*nv),work_spent=total,payload_spent=8*input_components+disk,dynamic_index_calls=0,dynamic_selector_reads=0,complex_calls=counts[0],real_calls=counts[1],imag_calls=counts[2],fft_calls=sum(x['direction']=='forward'for x in ops),ifft_calls=sum(x['direction']=='inverse'for x in ops))
 if fmt:receipt.update(output_bytes=disk,disk_reserved_bytes=disk,temporary_cleanup_pending=False)
 # exact identity only; N>=2 floating transcendental signs are ordinary, not byte contract.
 raw_exact=None
 if n<=1:
  realbits=a.re;imagbits=a.im if a.im is not None else (PZ,)*n
  if mode=='same_owner':imagbits=realbits
  raw_exact=(realbits,imagbits)
 return dict(label=label,inputs=ins,source=source,select=select,format=fmt,cap=[receipt['resident_peak_bytes'],total,receipt['payload_spent'],disk],shape=a.shape,expected=expected,original=original,raw_exact=raw_exact,ops=ops,receipt=receipt,inv=inverse,scale_case=scale_case,roundtrip=rmode)
def bad(base,label,code,stage='compile',**kw):return dict(base,label=label,error=dict(code=code,stage=stage,**kw))
def mutate(base,**kw):return dict(base,**kw)
def cases(do_scale=True):
 # N0/N1 directly bit-exact including negative zero, smallest subnormal, extremal finite.
 for shape in ((0,),(1,0),(0,1)):
  for c in (False,True):
   a=make(shape,[],real=not c)
   for dir in ('forward','inverse'):
    for fmt in (None,'nvcompl1'):yield plan(f'empty_{shape}_{c}_{dir}_{fmt}',a,dir,fmt)
 for shape in ((1,),(1,1)):
  for i,bits in enumerate((PZ,NZ,MS,MS|NZ,MF,MF|NZ)):
   for c in (False,True):
    a=arr(shape,(bits,));a=pair(a,arr(shape,((bits^NZ),))) if c else a
    for dir in ('forward','inverse'):
     y=plan(f'single_{shape}_{i}_{c}_{dir}',a,dir,'nvcompl1'if c else None);yield y
 # Independent direct DFT small, exact cardinal/calibration; asymmetric multi-complex and real.
 for n in (2,4,8,16,32,64):
  x=[complex(((j*11+3)%17-8)/4,((j*j+7*j+1)%19-9)/8)for j in range(n)]
  for c in (False,True):
   a=make((n,)if n%3 else(1,n),x,real=not c)
   for dir in ('forward','inverse'):yield plan(f'small_{n}_{c}_{dir}',a,dir)
 for n in (2,4,8,16):
  shape=(1,n)if n in (2,8)else(n,1)
  tests={'dc':[complex(1.25,-.5)]*n,'impulse':[complex(1.5,-.25)if j==0 else 0j for j in range(n)],'shifted':[complex(.75,-.375)if j==n-1 else 0j for j in range(n)],'alternating':[complex((-1)**j*.5,(-1)**j*1.25)for j in range(n)]}
  if n>=4:tests['quadrature']=[(1j)**(j%4)*complex(.75,.25)for j in range(n)]
  for kind,xs in tests.items():
   a=make(shape,xs)
   for dir in ('forward','inverse'):yield plan(f'{kind}_{n}_{dir}',a,dir)
 # Historical retired source-only valid literal FFT now intentionally admitted: exact same script and selected Y.
 h=make((1,2),[1+0j,2+0j],real=True);base=plan('retired_legacy_fft_now_supported',h);rc=dict(base['receipt'],input_owners=0,kernels_started=2,payload_spent=0);cap=base['cap'][:];cap[2]=0
 yield mutate(base,source='A=[1 2];Y=fft(A);\n',inputs=[],select='Y',output_complex=True,receipt=rc,cap=cap,exact_cardinal=True)
 # Genuine real row, complex column; same-owner pair alias and real projection output.
 a=make((1,8),[complex(j-3,0)for j in range(8)],real=True);b=make((8,1),[complex(j-2,(-1)**j/4)for j in range(8)])
 for sel,fmt in [('Z','nvcompl1'),('X','nvarray1'),('Y','nvdense1')]:
  for q,mode in [(a,'same_owner'),(b,'alias_input'),(b,'two_names')]:yield plan('selection_'+mode+'_'+sel,q,fmt=fmt,mode=mode,select=sel)
 for q in (a,b):yield plan('roundtrip_small_'+str(q.im is not None),q,fmt='nvcompl1',mode='roundtrip')
 # Correct output shape/length before poisoned payload. Must be genuine typed compile refusal.
 good=plan('base',b,fmt='nvcompl1');raw=b.full('nvcompl1');poison=raw[:-8]+words((0x7ff8000000000042,))
 for shape in ((),(2,2),(2,3),(2,0),(1,1,4),(0,0)):
  n=math.prod(shape);q=make(shape,[complex(j+1,0)for j in range(n)]);base=mutate(good,inputs=[inp(q)],input_override={'a':q.full('nvcompl1') if n==0 else q.full('nvcompl1')[:-8]+words((0x7ff8000000000042,))});yield bad(base,'bad_shape_'+str(shape),'R_NATIVE_FFT_SHAPE',kernels_started=0)
 for shape in ((3,),(1,6),(12,1)):
  q=make(shape,[complex(j+1,0)for j in range(math.prod(shape))],real=True);base=mutate(good,inputs=[inp(q)],input_override={'a':q.full('nvarray1')[:-8]+words((0x7ff8000000000042,))});yield bad(base,'bad_length_'+str(shape),'R_NATIVE_FFT_LENGTH',kernels_started=0)
 # Noncanonical real view, incompatible output and mixed scope; poison proves no source work.
 r=make((8,1),[complex(j+1,0)for j in range(8)],real=True)
 yield bad(mutate(good,inputs=[inp(r)],source='P=nd_slice(A,1,8,8,-1);Z=fft(P);',input_override={'a':r.full('nvarray1')[:-8]+words((0x7ff8000000000042,))}),'noncanonical','R_NATIVE_COMPLEX_SCOPE',kernels_started=0)
 for label,src in [('mixed_factor','X=real(A);F=dense_qr(X);Z=fft(A);'),('structured','if lt(0,1);Z=fft(A);else;Z=A;end'),('unsupported_complex_arithmetic','F=fft(A);Z=F+F;')]:yield bad(mutate(good,source=src,input_override={'a':poison}),label,'R_NATIVE_COMPLEX_SCOPE',kernels_started=0)
 yield bad(mutate(good,input_override={'a':poison},flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma']),'fast_scope','R_NATIVE_COMPLEX_SCOPE',kernels_started=0)
 yield bad(mutate(good,format='nvarray1',input_override={'a':poison}),'wrong_format','R_NATIVE_OUTPUT_FORMAT','admission',kernels_started=0)
 yield bad(mutate(good,input_override={'a':poison}),'nonfinite_ingress','R_NATIVE_NONFINITE','input',kernels_started=0,element_index=15,input_offset=152,raw_bits='7ff8000000000042')
 for j,k in enumerate(('RESIDENT','WORK','PAYLOAD','DISK')):
  cap=good['cap'][:];cap[j]-=1;yield bad(mutate(good,cap=cap),'one_short_'+k.lower(),'R_NATIVE_'+k+'_LIMIT','admission',kernels_started=0)
 for inv in (False,True):
  for c in (False,True):
   a=arr((2,1),(MF,MF));a=pair(a,arr((2,1),(PZ,PZ)))if c else a
   base=plan('overflow',a,'inverse'if inv else 'forward','nvcompl1',override=[0j,0j]);yield bad(base,f'overflow_{inv}_{c}','R_NATIVE_FFT_NONFINITE','execute',fft_overflow=True)
 if do_scale:
  for n in (32768,65536):
   xs=analytic_input(n);a=make((n,1),xs);bd=plan('inline_'+str(n),a,mode='analytic',override=analytic_spectrum(n));yield bd if n==32768 else bad(bd,'inline_over_response','R5_RESPONSE_RESOURCE',kernels_started=0)
  for n in (65536,131072):
   xs=analytic_input(n);a=make((n,1)if n==65536 else(1,n),xs);spec=analytic_spectrum(n);rev=analytic_spectrum(n,True)
   for direction,expected in [('forward',spec),('inverse',rev)]:yield plan(f'large_{n}_{direction}',a,direction,'nvcompl1',mode='analytic',override=expected)
   yield plan(f'large_{n}_roundtrip',a,fmt='nvcompl1',mode='roundtrip',override=xs)
   for sel in ('X','Y'):yield plan(f'large_{n}_{sel}',a,fmt='nvarray1',mode='analytic',select=sel,override=spec)

def oid(o):
 assert type(o)is dict and set(o)=={'slot','generation'} and type(o['slot'])is int and 0<=o['slot']<2**32 and type(o['generation'])is int and 0<=o['generation']<2**64,o
 return(o['slot'],o['generation'])
def check_ops(rec,c):
 actual=rec['fft_operations'];assert len(actual)==len(c['ops']);allout=set();last=None
 for row,e in zip(actual,c['ops']):
  k={'direction','input_dtype','n','source_owner_ids','source_capacity_bytes','output_owner_ids','output_capacity_bytes','reserved_work','paid_work','counts'};assert set(row)==k,row
  for key in ('direction','input_dtype','n','counts'):assert row[key]==e[key],(key,row[key],e[key]);assert row['reserved_work']==row['paid_work']==e['work'],row
  n=e['n'];sids=row['source_owner_ids'];assert type(sids)is list and len(sids)==2;s0=oid(sids[0]);s1=oid(sids[1])if sids[1]is not None else None
  sc=row['source_capacity_bytes'];assert sc==[8*n,8*n if e['input_dtype']=='complex128'else None],row
  assert (s1 is None)==(e['input_dtype']=='f64'),row
  if s1 is not None:assert (s1==s0)==e['shared'],row
  if last is not None:assert [s0,s1]==last,row
  ids=list(map(oid,row['output_owner_ids']));assert len(ids)==2 and ids[0]!=ids[1]and not set(ids)&({s0,s1}|allout),row
  assert row['output_capacity_bytes']==[8*n,8*n],row;allout.update(ids);last=ids

def projection_metric(got,c,sel):
 from mpref import EPS
 x=[z.real if sel=='X'else z.imag for z in c['expected']];n=len(x);assert len(got)==n
 if n==0:return dict(max_error=0.,relative_l2=0.,parseval=None)
 L=max(1,math.log2(n));original=c['original'];err=[abs(a-b)for a,b in zip(got,x)]
 if c['scale_case']:
  f=128*EPS*L*math.sqrt(n)*max(map(abs,original))/(n if c['inv']else 1)
  for j,(a,b)in enumerate(zip(err,x)):assert a<=128*EPS*L*max(1.,abs(b))+f,('projection',j,a,b)
 else:assert max(err)<=128*EPS*L*max(1,math.fsum(map(abs,original)))/(n if c['inv']else 1)
 rel=math.sqrt(math.fsum(z*z for z in err))/max(1.,math.sqrt(math.fsum(z*z for z in x)));assert rel<=128*EPS*L,rel
 return dict(max_error=max(err),relative_l2=rel,parseval=None)

def decode_output(g,c,d):
 sel=c['select'];assert set(g['variables'])=={sel};v=g['variables'][sel];shape=c['shape'];n=math.prod(shape);complex_out=c.get('output_complex',sel=='Z');assert v['kind']=='dense' and v['dtype']==('complex128'if complex_out else'f64')and v['shape']==list(shape),v
 if c['format']:
  fmt=c['format'];b=(d/'output.nv').read_bytes();assert v['bytes']==len(b)and v['sha256']==sha(b),v
  expected_header=b'NVDENSE1'+words(shape)if fmt=='nvdense1'else (b'NVCOMPL1'if complex_out else b'NVARRAY1')+bytes([len(shape)])+bytes(7)+words(shape)
  assert b.startswith(expected_header)and len(b)==len(expected_header)+8*n*(2 if complex_out else 1)
  assert v['encoding']==fmt+'-le-'+('complex128-planar'if complex_out else'f64');assert set(v)=={'kind','dtype','shape','encoding','bytes','sha256'}
  ww=struct.unpack('<'+'Q'*((len(b)-len(expected_header))//8),b[len(expected_header):]);x=ww[:n];y=ww[n:]if complex_out else None
 else:
  assert v['encoding']==('ieee754-binary64-hex-planar'if complex_out else 'ieee754-binary64-hex-word');assert set(v)==({'kind','dtype','shape','encoding','real_bits','imag_bits'}if complex_out else {'kind','dtype','shape','encoding','bits'})
  def raw(hs):
   assert len(hs)==n and all(isinstance(s,str)and len(s)==16 and s==H(int(s,16))for s in hs);return tuple(map(lambda s:int(s,16),hs))
  x=raw(v['real_bits']if complex_out else v['bits']);y=raw(v['imag_bits'])if complex_out else None
 if c['raw_exact']is not None:
  rx,ry=c['raw_exact'];assert (x,y)==(rx,ry)if complex_out else x==(rx if sel=='X'else ry),(x,y,c['raw_exact'])
  return dict(max_error=0.,relative_l2=0.,parseval=0.)
 if complex_out:
  got=[complex(fromword(a),fromword(b))for a,b in zip(x,y)]
  if c.get('exact_cardinal'):assert got==c['expected'],got
  return compare(got,c['expected'],c['original'],inv=c['inv'],scale_case=c['scale_case'],roundtrip=c['roundtrip'])
 return projection_metric(list(map(fromword,x)),c,sel)

def check(g,c,d,before,r):
 assert g['schema']==3 and g['scope']=='typed-calc-v1';good='error'not in c
 if good:
  for k,v in dict(status='computed',profile='ordinary-f64-v1',plan='native-complex-fft-radix2-v1',layout='column-major',source_sha256=sha((d/'source.rscript').read_bytes())).items():assert g[k]==v,(k,g[k],v)
  rc=g['receipt'];n=math.prod(c['shape']);sel=c['select'];extra=256+1536*len(c['ops']);bound=2048+extra if c['format']else 512+extra+((512+len(sel)+38*n)if c.get('output_complex',sel=='Z')else(384+len(sel)+19*n));assert rc['response_bound_bytes']==bound,rc
  assert len(r.stdout)<=bound+1
  for k,v in c['receipt'].items():assert rc[k]==v and type(rc[k])is type(v),(k,rc[k],v)
  assert rc['program_metadata_bytes']>0 and rc['metadata_bytes']>0 and rc['effective_metadata_bytes']==rc['program_metadata_bytes']+rc['metadata_bytes'];assert not any(k.startswith(('qr_','lu_','chol_','csc_','spmv_'))for k in rc)
  check_ops(rc,c);assert set(d.iterdir())==before|({d/'output.nv'}if c['format']else set()),'unexpected residue'
  return decode_output(g,c,d)
 assert g['status']=='error'and 'variables'not in g and 'receipt'not in g,g;e=c['error'];assert set(d.iterdir())==before,'partial output or temporary residue'
 for k,v in e.items():
  if k!='fft_overflow':assert g[k]==v,(k,g[k],v,g)
 if e.get('fft_overflow'):
  x=g['fft_detail'];f=c['ops'][0];assert x['direction']==f['direction']and x['input_dtype']==f['input_dtype']and x['n']==2 and x['phase']=='butterfly'and x['cause']=='nonfinite'and x['raw_bits']=='7ff0000000000000'and x['ledger']is None,x
  assert x['site']==dict(stage_length=2,j=0,block=0,offset=0,plane=0),x
  assert x['counts']==dict(copied_pairs=2,twiddles=1,butterflies=0,normalized_pairs=0,adoption_words=0)and x['paid_work']==(36 if f['input_dtype']=='complex128'else 34),x
  assert g['kernels_started']==1,g
 else:assert 'fft_detail'not in g,g
 return None

def main():
 ap=argparse.ArgumentParser();ap.add_argument('exe',type=pathlib.Path);ap.add_argument('actual',type=pathlib.Path);ap.add_argument('--small',action='store_true');a=ap.parse_args();exe=a.exe.resolve();root=a.actual.resolve();root.mkdir(parents=True,exist_ok=True);rows=[]
 for c in cases(not a.small):
  d=root/c['label'];d.mkdir();src=d/'source.rscript';src.write_text(c['source']);cmd=[str(exe),'calc',str(src)];imm={src:sha(src.read_bytes())};out=d/'output.nv'
  for name,path,fmt,x in c['inputs']:
   f=d/(path+'.nv');b=c.get('input_override',{}).get(path,x.full(fmt));h=sha(b)
   if f in imm:assert imm[f]==h
   else:f.write_bytes(b);imm[f]=h
   cmd+=['--native-input',name+'='+str(f)]
  cmd+=['--result',c['select']]
  if c['format']:cmd+=['--output',str(out),'--native-output-format',c['format'],'--disk-bytes',str(c['cap'][3])]
  for k,v in zip(('resident-bytes','work-credits','payload-bytes'),c['cap']):cmd+=['--'+k,str(v)]
  cmd+=c.get('flags',[]);before=set(d.iterdir());t=time.monotonic();r=subprocess.run(cmd,capture_output=True,timeout=180);elapsed=time.monotonic()-t;got=None;err=None;metric=None
  try:
   assert r.returncode==(2 if 'error'in c else 0),(r.returncode,r.stdout[:1000]);assert not r.stderr,r.stderr[:1000];assert r.stdout.endswith(b'\n')and len(r.stdout.splitlines())==1
   got=json.loads(r.stdout,object_pairs_hook=obj);assert all(sha(f.read_bytes())==h for f,h in imm.items()),'immutable input';metric=check(got,c,d,before,r)
  except Exception as e:err=repr(e)
  (d/'stdout.json').write_bytes(r.stdout);(d/'stderr.txt').write_bytes(r.stderr)
  row=dict(label=c['label'],pass_=err is None,error=err,exit=r.returncode,elapsed_seconds=elapsed,response_sha256=sha(r.stdout),receipt=(got or {}).get('receipt'),diagnostic=got if got and 'variables'not in got else None,output_sha256=sha(out.read_bytes())if out.exists()else None,metric=metric);rows.append(row);print(json.dumps(row,sort_keys=True),flush=True)
 report=dict(total=len(rows),passed=sum(x['pass_']for x in rows),failed=sum(not x['pass_']for x in rows),rows=rows);(root/'actual-score.json').write_text(json.dumps(report,indent=2));return bool(report['failed'])
if __name__=='__main__':sys.exit(main())
