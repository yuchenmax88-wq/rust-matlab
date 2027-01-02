#!/usr/bin/env python3
"""Source-free bit-exact primary complex CLI reference, frozen before product."""
import hashlib, itertools, json, math, os, pathlib, struct, subprocess, sys, tempfile, time
from dataclasses import dataclass
P=pathlib.Path(__file__).resolve().parent
PZ=0; NZ=1<<63; MS=1; MF=0x7fefffffffffffff

def U(x):return struct.unpack('<Q',struct.pack('<d',float(x)))[0]
def H(w):return f'{w:016x}'
def sha(b):return hashlib.sha256(b).hexdigest()
def words(ws):return b''.join(struct.pack('<Q',w)for w in ws)
@dataclass(frozen=True)
class A:
 shape:tuple
 re:tuple
 im:tuple|None=None
 def __post_init__(self):
  assert math.prod(self.shape)==len(self.re) and (self.im is None or len(self.re)==len(self.im))
 def full(self,fmt):
  if fmt=='nvdense1':assert self.im is None and len(self.shape)==2;head=b'NVDENSE1'+words(self.shape)
  else:
   assert (self.im is not None)==(fmt=='nvcompl1'); head=(b'NVCOMPL1'if self.im is not None else b'NVARRAY1')+bytes([len(self.shape)])+bytes(7)+words(self.shape)
  return head+words(self.re)+(words(self.im)if self.im is not None else b'')
 def inline(self):
  d=dict(kind='dense',dtype='f64'if self.im is None else 'complex128',shape=list(self.shape))
  if self.im is None:d.update(encoding='ieee754-binary64-hex-word',bits=list(map(H,self.re)))
  else:d.update(encoding='ieee754-binary64-hex-planar',real_bits=list(map(H,self.re)),imag_bits=list(map(H,self.im)))
  return d
 def fileref(self,fmt):
  b=self.full(fmt);return dict(kind='dense',dtype='f64'if self.im is None else 'complex128',shape=list(self.shape),encoding=fmt+'-le-'+('f64'if self.im is None else 'complex128-planar'),bytes=len(b),sha256=sha(b))

def arr(s,w):return A(tuple(s),tuple(w))
def pair(a,b):assert a.shape==b.shape;return A(a.shape,a.re,b.re)
def real(a):return A(a.shape,a.re)
def imag(a):return A(a.shape,a.im)
def inp(a,b,same=False,fmt='nvarray1'):return [('A','a',fmt,a),('B','a'if same else 'b',fmt,b)]
def fixture(label,ins,script,env,select,counts,fmt=None,extra_work=0,extra_words=0,extra_alloc=0,more_views=0,more_kernels=0):
 # Explicit reference env, not a source evaluator. Alias/assign has no VM kernel.
 c,r,i=counts;vs=c+r+i+more_views;unique={path:a for _,path,_,a in ins};nin=sum(len(a.re)for a in unique.values());s=8*(nin+extra_words)
 work=3*nin+extra_work;payload=8*nin;disk=0
 selected={select:env[select]}if select is not None else env
 if fmt:
  a=env[select];out=a.full(fmt);disk=len(out);payload+=disk;work+=3*len(a.re)*(2 if a.im is not None else 1)+(disk-8*len(a.re)*(2 if a.im is not None else 1))//8
  response=2176; expected={select:a.fileref(fmt)}
 else:
  out=None;expected={k:a.inline()for k,a in selected.items()};work+=sum(len(a.re)*(2 if a.im is not None else 1)for a in selected.values())
  response=640+sum((384+len(k)+19*len(a.re))if a.im is None else (512+len(k)+38*len(a.re))for k,a in selected.items())
 receipt=dict(complex_calls=c,real_calls=r,imag_calls=i,kernels_started=vs+more_kernels,view_calls=vs,materialize_calls=0,scale_calls=0,gemm_calls=0,input_owners=len(unique),accepted_allocations=len(unique)+extra_alloc,resident_peak_bytes=s,work_spent=work,payload_spent=payload,response_bound_bytes=response,dynamic_index_calls=0,dynamic_selector_reads=0)
 if fmt:receipt.update(output_bytes=disk,disk_reserved_bytes=disk,temporary_cleanup_pending=False)
 return dict(label=label,inputs=ins,source=script,select=select,format=fmt,cap=[s,work,payload,disk],output=out,expected=expected,receipt=receipt)
def clone(c,label,**kw):return dict(c,label=label,**kw)
def bad(c,label,code,stage='compile',**fields):return clone(c,label,error=dict(code=code,stage=stage,kernels_started=0,**fields))
def simple(label,a,b,select='C',fmt=None,same=False,carrier='nvarray1'):
 z=pair(a,b);return fixture(label,inp(a,b,same,carrier),'C=complex(A,B);D=C;X=real(D);Y=imag(C);',dict(A=a,B=b,C=z,D=z,X=a,Y=b),select,(1,1,1),fmt)
def cases(scale=True):
 a=arr((2,3),(U(1),NZ,MS,MF,MS|NZ,MF|NZ));b=arr((2,3),(PZ,U(7),MF|NZ,MS,MF,MS|NZ));base=simple('asym_inline',a,b);yield base
 for sel in ('X','Y','D',None):yield simple('asym_'+str(sel),a,b,sel)
 for sel,fmt in [('C','nvcompl1'),('X','nvdense1')]:yield simple('old_dense_input_'+sel,a,b,sel,fmt,carrier='nvdense1')
 for sel,fmt in [('C','nvcompl1'),('D','nvcompl1'),('X','nvdense1'),('Y','nvarray1')]:yield simple('asym_file_'+sel,a,b,sel,fmt)
 for same in (False,True):
  for sel,fmt in [('C',None),('C','nvcompl1'),(None,None)]:yield simple(f'equal_bytes_{same}_{sel}_{fmt}',a,a,sel,fmt,same)
 z=pair(a,a);yield fixture('same_operand',inp(a,a,True)[:1],'C=complex(A,A);X=real(C);Y=imag(C);',dict(A=a,C=z,X=a,Y=a),None,(1,1,1))
 z=pair(a,b);w=pair(b,a)
 for sel in ('K','X','Y',None):yield fixture('recompose_'+str(sel),inp(a,b),'C=complex(A,B);R=real(C);I=imag(C);K=complex(I,R);X=real(K);Y=imag(K);',dict(A=a,B=b,C=z,R=a,I=b,K=w,X=b,Y=a),sel,(2,2,2))
 for shape,aa,bb in [((),(NZ,),(MS,)),((0,3,2),(),()),((1,2,1,1,1,1,1,1),(MS,MF),(NZ,PZ)),((2,0),(),()),((3,),(NZ,MS,MF),(PZ,MF|NZ,MS|NZ)),((2,3,1),(U(1),U(4),U(2),U(5),U(3),U(6)),(U(7),U(10),U(8),U(11),U(9),U(12)))]:
  e,f=arr(shape,aa),arr(shape,bb)
  for sel,fmt in [('C',None),('C','nvcompl1'),('X','nvarray1'),('Y','nvarray1')]:yield simple('shape'+str(shape)+'_'+sel+'_'+str(fmt),e,f,sel,fmt)
 ar=arr((3,2),a.re);br=arr((3,2),b.re);z=pair(ar,br)
 for sel,fmt in [('C',None),('C','nvcompl1'),('X','nvarray1'),('Y',None)]:yield fixture('full_reshape_'+sel+'_'+str(fmt),inp(a,b),'P=nd_reshape(A,3,2);Q=nd_reshape(B,3,2);C=complex(P,Q);X=real(C);Y=imag(C);',dict(A=a,B=b,P=ar,Q=br,C=z,X=ar,Y=br),sel,(1,1,1),fmt,more_views=2)
 # After projection, ordinary real view and numerical kernel use existing native path.
 e=arr((2,3),tuple(U(x)for x in (1,-2,3,4,5,6)));f=arr((2,3),tuple(U(x)for x in (-1,2,-3,-4,-5,-6)));g=arr((2,3),(PZ,)*6)
 yield fixture('ordinary_after_projection',inp(e,f),'C=complex(A,B);X=real(C);Y=imag(C);Z=X+Y;',dict(Z=g),'Z',(1,1,1),extra_work=54,extra_words=6,extra_alloc=1,more_kernels=1)
 # Equal number of components is NOT equal shape; a poison input proves pre-ingress refusal.
 poison=arr(a.shape,(*a.re[:-1],0x7ff8000000000042));mismatch=arr((3,2),b.re)
 yield bad(clone(base,'shape_preflight',inputs=inp(poison,mismatch)),'shape_preflight','R_NATIVE_COMPLEX_SHAPE')
 for label,src in [('partial','P=nd_slice(A,2,1,2,1);Q=nd_slice(B,2,1,2,1);C=complex(P,Q);'),('reverse','P=nd_slice(A,2,3,3,-1);C=complex(P,B);'),('broadcast','P=nd_broadcast(A,2,3,2);Q=nd_broadcast(B,2,3,2);C=complex(P,Q);'),('permute','P=nd_permute(A,2,1);Q=nd_permute(B,2,1);C=complex(P,Q);'),('real_real','C=complex(A,B);X=real(A);'),('imag_real','C=complex(A,B);X=imag(B);'),('complex_argument','C=complex(A,B);X=complex(C,A);'),('arith','C=complex(A,B);X=C+C;'),('mixed_arith','C=complex(A,B);X=C+A;'),('multiply','C=complex(A,B);X=C*C;'),('index','C=complex(A,B);X=C(1);'),('slice','C=complex(A,B);X=nd_slice(C,2,1,1,1);'),('reshape','C=complex(A,B);X=nd_reshape(C,6);'),('conj','C=complex(A,B);X=conj(C);'),('fft','C=complex(A,B);X=fft(C);'),('dense_lu','C=complex(A,B);F=dense_lu(A);X=real(C);'),('dense_qr','C=complex(A,B);F=dense_qr(A);X=real(C);'),('dense_chol','C=complex(A,B);F=dense_chol(A);X=real(C);'),('structured','if lt(0,1);C=complex(A,B);X=real(C);else;X=A;end')]:
  yield bad(clone(base,label,source=src,select='C'if label in ('partial','reverse','broadcast','permute')else 'X'),label,'R_NATIVE_FFT_SHAPE' if label=='fft' else 'R_NATIVE_COMPLEX_SCOPE')
 yield bad(clone(base,'fast',flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma']),'fast_scope','R_NATIVE_COMPLEX_SCOPE')
 csc=b'NVCSC001'+words((2,3,2,0,1,2,2,0,1,U(2),U(3)))
 yield bad(clone(base,'csc',inputs=inp(a,b)+[('S','s','nvarray1',a)],input_override={'s':csc},source='C=complex(A,B);X=real(C);Z=spmv(S,[1;2;3]);'),'mixed_csc','R_NATIVE_COMPLEX_SCOPE')
 for sel,fmt in [('C','nvdense1'),('C','nvarray1'),('X','nvcompl1')]:yield bad(clone(base,'format',select=sel,format=fmt),'wrong_format_'+sel+'_'+fmt,'R_NATIVE_OUTPUT_FORMAT','admission')
 for n,word in enumerate([0x7ff8000000000042,0xfff0000000000000]):
  p=arr(b.shape,(*b.re[:-1],word));yield bad(clone(base,'nonfinite',inputs=inp(a,p)),'late_nonfinite'+str(n),'R_NATIVE_NONFINITE','input',element_index=5,raw_bits=H(word),input_offset=72)
 fbase=simple('file_base',a,b,'C','nvcompl1')
 for j,k in enumerate(('RESIDENT','WORK','PAYLOAD','DISK')):
  caps=fbase['cap'][:];caps[j]-=1;yield bad(clone(fbase,'one_short',cap=caps),'one_short_'+k.lower(),'R_NATIVE_'+k+'_LIMIT','admission')
 yield bad(clone(fbase,'exists',preexisting=b'keep unchanged'),'existing_output','R_NATIVE_OUTPUT_EXISTS','output')
 yield bad(clone(base,'unknown',input_override={'b':pair(a,b).full('nvcompl1')}),'unknown_complex_input','R_NATIVE_COMPLEX_SCOPE','compile')
 for label,raw,offset in [('truncated',b.full('nvarray1')[:-1],79),('reserved',b'NVARRAY1'+bytes([2,1])+bytes(6)+words(b.shape)+words(b.re),9),('rank9',b'NVARRAY1'+bytes([9])+bytes(7),8)]:
  kw={}if offset is None else dict(input_offset=offset);yield bad(clone(base,label,input_override={'b':raw}),label,'R_NATIVE_FILE_FORMAT','input',**kw)
 if scale:
  for shape in [(100003,1),(2,3,17001)]:
   n=math.prod(shape);ap=(PZ,NZ,MS,MS|NZ,MF,MF|NZ,U(1.25),U(-2.5));bp=(MF,U(2.5),NZ,MS|NZ,PZ,U(-0.125),MS,MF|NZ,U(0.5));e=arr(shape,itertools.islice(itertools.cycle(ap),n));f=arr(shape,itertools.islice(itertools.cycle(bp),n))
   for sel,fmt in [('C','nvcompl1'),('X','nvarray1'),('Y','nvarray1')]:yield simple(f'large_{shape}_{sel}',e,f,sel,fmt)
  n=(2097152-1153)//38
  for nn in (n,n+1):
   e=arr((nn,1),itertools.repeat(MS,nn));f=arr((nn,1),itertools.repeat(NZ,nn));b=simple('inline_limit_'+str(nn),e,f)
   yield b if nn==n else bad(b,'inline_limit_one_more','R5_RESPONSE_RESOURCE')

def obj(xs):
 d={}
 for k,v in xs:assert k not in d,('duplicate key',k);d[k]=v
 return d

def main():
 import argparse
 p=argparse.ArgumentParser();p.add_argument('exe',type=pathlib.Path);p.add_argument('actual',type=pathlib.Path);p.add_argument('--small',action='store_true');a=p.parse_args();exe=a.exe.resolve();root=a.actual.resolve();root.mkdir(parents=True,exist_ok=True);results=[]
 for c in cases(not a.small):
  d=root/c['label'];d.mkdir(exist_ok=False);src=d/'source.rscript';src.write_text(c['source']);out=d/'output.nv';cmd=[str(exe),'calc',str(src)]; immutable={src:sha(src.read_bytes())}
  for name,path,fmt,x in c['inputs']:
   file=d/(path+'.nv');raw=c.get('input_override',{}).get(path,x.full(fmt));digest=sha(raw)
   if file in immutable:assert immutable[file]==digest
   else:file.write_bytes(raw);immutable[file]=digest
   cmd+=['--native-input',name+'='+str(file)]
  if c['select']is not None:cmd+=['--result',c['select']]
  if c['format']:
   cmd+=['--output',str(out),'--native-output-format',c['format'],'--disk-bytes',str(c['cap'][3])]
  if 'preexisting'in c:out.write_bytes(c['preexisting']);immutable[out]=sha(out.read_bytes())
  for k,v in zip(('resident-bytes','work-credits','payload-bytes'),c['cap']):cmd+=['--'+k,str(v)]
  cmd+=c.get('flags',[]);before=set(d.iterdir());t=time.monotonic();r=subprocess.run(cmd,capture_output=True,timeout=120);elapsed=time.monotonic()-t;got=None;err=None
  try:
   good='error'not in c;assert r.returncode==(0 if good else 2),(r.returncode,r.stdout[:1000]);assert not r.stderr,r.stderr[:1000];assert r.stdout.endswith(b'\n')and len(r.stdout.splitlines())==1
   got=json.loads(r.stdout,object_pairs_hook=obj);assert all(sha(f.read_bytes())==h for f,h in immutable.items()),'immutable input'
   assert got['schema']==3 and got['scope']=='typed-calc-v1',got
   if good:
    for k,v in dict(status='computed',profile='ordinary-f64-v1',plan='native-complex-f64-v1',layout='column-major',source_sha256=sha(src.read_bytes())).items():assert got[k]==v,(k,got[k],v)
    assert got['variables']==c['expected'],'actual variable exact raw mismatch';rec=got['receipt']
    for k,v in c['receipt'].items():assert rec[k]==v and type(rec[k])is type(v),(k,rec[k],v)
    assert rec['program_metadata_bytes']>0 and rec['metadata_bytes']>0 and rec['effective_metadata_bytes']==rec['program_metadata_bytes']+rec['metadata_bytes'];assert len(r.stdout)<=rec['response_bound_bytes']+1
    assert not any(k.startswith(('qr_','lu_','chol_','csc_','spmv_'))for k in rec),'mixed receipt'
    if c['format']:assert out.read_bytes()==c['output'],'exact file bytes';assert set(d.iterdir())==before|{out},'temporary file residue'
    else:assert set(d.iterdir())==before,'unexpected file'
   else:
    assert got['status']=='error'and 'variables'not in got and 'receipt'not in got,got
    for k,v in c['error'].items():assert got[k]==v,(k,got[k],v,got)
    assert set(d.iterdir())==before,'partial or temporary file'
  except Exception as e:err=repr(e)
  (d/'stdout.json').write_bytes(r.stdout);(d/'stderr.txt').write_bytes(r.stderr)
  row=dict(label=c['label'],pass_=err is None,error=err,exit=r.returncode,elapsed_seconds=elapsed,response_sha256=sha(r.stdout),receipt=(got or {}).get('receipt'),diagnostic=None if err is None and 'error'not in c else got if got and 'variables'not in got else None,output_sha256=sha(out.read_bytes())if out.exists()else None)
  results.append(row);print(json.dumps(row,sort_keys=True),flush=True)
 report=dict(total=len(results),passed=sum(x['pass_']for x in results),failed=sum(not x['pass_']for x in results),rows=results);(root/'actual-score.json').write_text(json.dumps(report,indent=2));return bool(report['failed'])
if __name__=='__main__':sys.exit(main())
