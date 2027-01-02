#!/usr/bin/env python3
"""Source-free N7e1 native C64 ingress, exact raw words and independent accounting."""
from n7e0_reference import A,arr,pair,real,imag,U,H,sha,words,PZ,NZ,MS,MF,clone,bad,obj
import itertools,json,math,pathlib,subprocess,sys,time,struct
def fixture(label,ins,script,env,select,counts,fmt=None,extra_work=0,extra_words=0,extra_alloc=0,more_views=0,more_kernels=0):
 # Explicit reference env, not a source evaluator. Alias/assign has no VM kernel.
 c,r,i=counts;vs=c+r+i+more_views;unique={path:a for _,path,_,a in ins};nin=sum(len(a.re)*(1 if a.im is None else 2)for a in unique.values());owners=sum(1 if a.im is None else 2 for a in unique.values());s=8*(nin+extra_words)
 work=3*nin+extra_work;payload=8*nin;disk=0
 selected={select:env[select]}if select is not None else env
 if fmt:
  a=env[select];out=a.full(fmt);disk=len(out);payload+=disk;work+=3*len(a.re)*(2 if a.im is not None else 1)+(disk-8*len(a.re)*(2 if a.im is not None else 1))//8
  response=2176; expected={select:a.fileref(fmt)}
 else:
  out=None;expected={k:a.inline()for k,a in selected.items()};work+=sum(len(a.re)*(2 if a.im is not None else 1)for a in selected.values())
  response=640+sum((384+len(k)+19*len(a.re))if a.im is None else (512+len(k)+38*len(a.re))for k,a in selected.items())
 receipt=dict(complex_calls=c,real_calls=r,imag_calls=i,kernels_started=vs+more_kernels,view_calls=vs,materialize_calls=0,scale_calls=0,gemm_calls=0,input_owners=owners,accepted_allocations=owners+extra_alloc,resident_peak_bytes=s,work_spent=work,payload_spent=payload,response_bound_bytes=response,dynamic_index_calls=0,dynamic_selector_reads=0)
 if fmt:receipt.update(output_bytes=disk,disk_reserved_bytes=disk,temporary_cleanup_pending=False)
 return dict(label=label,inputs=ins,source=script,select=select,format=fmt,cap=[s,work,payload,disk],output=out,expected=expected,receipt=receipt)
def src(z,name='C',path='c'):return (name,path,'nvcompl1',z)
def simple(label,z,sel='Z',fmt=None,mode='alias'):
 if mode=='alias':return fixture(label,[src(z)],'Z=C;',dict(C=z,Z=z),sel,(0,0,0),fmt)
 if mode=='projects':return fixture(label,[src(z)],'Z=C;X=real(Z);Y=imag(C);',dict(C=z,Z=z,X=real(z),Y=imag(z)),sel,(0,1,1),fmt)
 assert mode=='swap';w=pair(imag(z),real(z));return fixture(label,[src(z)],'X=real(C);Y=imag(C);Z=complex(Y,X);U=real(Z);V=imag(Z);',dict(C=z,X=real(z),Y=imag(z),Z=w,U=imag(z),V=real(z)),sel,(1,2,2),fmt)

def cases(scale=True):
 a=arr((2,3),(U(1),NZ,MS,MF,MS|NZ,MF|NZ));b=arr((2,3),(PZ,U(7),MF|NZ,MS,MF,MS|NZ));z=pair(a,b);base=simple('alias_inline',z);yield base
 for sel,fmt in [('C',None),(None,None),('Z','nvcompl1'),('C','nvcompl1')]:yield simple('alias_'+str(sel)+'_'+str(fmt),z,sel,fmt)
 for sel,fmt in [('X',None),('Y',None),(None,None),('Z','nvcompl1'),('X','nvdense1'),('Y','nvarray1')]:yield simple('projection_'+str(sel)+'_'+str(fmt),z,sel,fmt,'projects')
 for sel,fmt in [('Z',None),('Z','nvcompl1'),('U','nvdense1'),('V','nvarray1'),(None,None)]:yield simple('swap_'+str(sel)+'_'+str(fmt),z,sel,fmt,'swap')
 for same in (False,True):
  ins=[src(z),src(z,'D','c'if same else 'd')]
  env=dict(C=z,D=z,Z=z,W=z,X=a,Y=b,K=pair(b,a))
  for sel,fmt in [('Z','nvcompl1'),('X','nvarray1'),('Y','nvarray1'),(None,None)]:yield fixture(f'equal_path_{same}_{sel}',ins,'Z=C;W=D;X=real(W);Y=imag(Z);K=complex(Y,X);',env,sel,(1,1,1),fmt)
  yield fixture(f'alias_only_two_{same}',ins,'Z=C;W=D;',dict(C=z,D=z,Z=z,W=z),'Z',(0,0,0),'nvcompl1')
 # Same original plane can be used twice without manufacturing new owner; independent C input still has two true physical owners.
 yield fixture('repeat_same_plane',[src(z)],'X=real(C);Z=complex(X,X);Y=imag(Z);',dict(C=z,X=a,Z=pair(a,a),Y=a),None,(1,1,1))
 # Unused genuine C64 input establishes the exclusive lane, pays physical ingress, and doesn't create fake kernel.
 yield fixture('unused_complex',[src(z),('A','a','nvarray1',a)],'Z=A;',dict(A=a,C=z,Z=a),'Z',(0,0,0),'nvarray1')
 # A real projection can be reshaped/viewed normally; recomposition uses actual logical shape, same underlying plane owners.
 ar=arr((3,2),a.re);br=arr((3,2),b.re)
 for sel,fmt in [('Z','nvcompl1'),('P','nvarray1'),('Q','nvarray1')]:yield fixture('reshape_'+sel,[src(z)],'X=real(C);Y=imag(C);P=nd_reshape(X,3,2);Q=nd_reshape(Y,3,2);Z=complex(P,Q);',dict(C=z,X=a,Y=b,P=ar,Q=br,Z=pair(ar,br)),sel,(1,1,1),fmt,more_views=2)
 # Original exact mathematical arithmetic, no complex arithmetic claim.
 e=arr((2,3),tuple(U(x)for x in (1,-2,3,4,5,6)));f=arr((2,3),tuple(U(x)for x in (-1,2,-3,-4,-5,-6)));g=arr((2,3),(PZ,)*6)
 yield fixture('ordinary_after_projection',[src(pair(e,f))],'X=real(C);Y=imag(C);Z=X+Y;',dict(Z=g),'Z',(0,1,1),extra_work=54,extra_words=6,extra_alloc=1,more_kernels=1)
 # Equal bytes in two planes still distinct owners: a canonical file is physical pair, not pair dedup by bytes.
 q=pair(a,a);yield simple('equal_plane_file',q,'Z','nvcompl1')
 for shape,aa,bb in [((),(NZ,),(MS,)),((0,3,2),(),()),((1,2,1,1,1,1,1,1),(MS,MF),(NZ,PZ)),((2,0),(),()),((3,),(NZ,MS,MF),(PZ,MF|NZ,MS|NZ)),((2,3,1),(U(1),U(4),U(2),U(5),U(3),U(6)),(U(7),U(10),U(8),U(11),U(9),U(12)))]:
  q=pair(arr(shape,aa),arr(shape,bb));tag='shape'+str(shape)
  for sel,fmt,mode in [('Z',None,'alias'),('Z','nvcompl1','alias'),('X','nvarray1','projects'),('Y','nvarray1','projects')]:yield simple(tag+'_'+sel+'_'+str(fmt),q,sel,fmt,mode)
 # Header-only malformed/size and payload nonfinite exact global component offset.
 raw=z.full('nvcompl1');h=32;n=6
 for label,raw2,off in [('rank9',b'NVCOMPL1'+bytes([9])+bytes(7),8),('reserved',raw[:10]+b'\x08'+raw[11:],10),('short_magic',raw[:6],6),('short_header',raw[:27],27),('short_real',raw[:h+8*n-1],h+8*n-1),('short_imag',raw[:-1],len(raw)-1),('trailing',raw+b'\x00',len(raw)),('overflow_words',b'NVCOMPL1'+bytes([2])+bytes(7)+words(((1<<64)-1,2)),16),('overflow_bytes',b'NVCOMPL1'+bytes([1])+bytes(7)+words((1<<60,)),16)]:yield bad(clone(base,label,input_override={'c':raw2}),label,'R_NATIVE_FILE_FORMAT','input',input_offset=off,case=0)
 for i,word in [(0,0x7ff8000000000042),(5,0xfff0000000000000),(6,0x7ff0000000000000),(11,0xfff8000000000021)]:
  pos=h+8*i;raw2=raw[:pos]+words((word,))+raw[pos+8:];yield bad(clone(base,'nonfinite',input_override={'c':raw2}),'nonfinite_global_'+str(i),'R_NATIVE_NONFINITE','input',element_index=i,input_offset=pos,raw_bits=H(word),case=0)
 # Chunk boundary real finite committed only atomically with second plane. Actual global index across 256-word chunk boundary.
 n=257;g=arr((n,1),itertools.repeat(MS,n));j=arr((n,1),itertools.repeat(NZ,n));q=pair(g,j);bd=simple('chunk',q,'Z','nvcompl1');r=q.full('nvcompl1');h=32
 for i in (255,256,257,512,513):
  word=0x7ff8000000001234;pos=h+8*i;rr=r[:pos]+words((word,))+r[pos+8:];yield bad(clone(bd,'late',input_override={'c':rr}),'chunk_poison_'+str(i),'R_NATIVE_NONFINITE','input',element_index=i,input_offset=pos,raw_bits=H(word),case=0)
 # Preflight resource one-short actual whole group; no ingress before rejection.
 for k,i in [('RESIDENT',0),('WORK',1),('PAYLOAD',2),('DISK',3)]:
  cap=bd['cap'][:];cap[i]-=1;yield bad(clone(bd,'cap',cap=cap),'one_short_'+k.lower(),'R_NATIVE_'+k+'_LIMIT','admission')
 # Poison final plane ensures wrong type/format/scope occurs before payload scan.
 poisoned=raw[:-8]+words((0x7ff8000000000042,));poison={'c':poisoned}
 for sel,fmt,mode in [('Z','nvdense1','alias'),('Z','nvarray1','alias'),('X','nvcompl1','projects')]:yield bad(clone(simple('wrong',z,sel,None,mode),'wrong',format=fmt,input_override=poison),'wrong_format_'+sel+'_'+fmt,'R_NATIVE_OUTPUT_FORMAT','admission')
 fbase=simple('output',z,'Z','nvcompl1');yield bad(clone(fbase,'exists',preexisting=b'keep this file',input_override=poison),'existing_output','R_NATIVE_OUTPUT_EXISTS','output')
 for label,source,sel in [('arith','Z=C+C;','Z'),('mixed_arith','X=real(C);Z=C+X;','Z'),('index','Z=C(1);','Z'),('slice','Z=nd_slice(C,2,1,1,1);','Z'),('reshape','Z=nd_reshape(C,6);','Z'),('conj','Z=conj(C);','Z'),('fft','Z=fft(C);','Z'),('complex_argument','X=real(C);Z=complex(X,C);','Z'),('real_real','X=real(C);Z=real(X);','Z'),('imag_real','Y=imag(C);Z=imag(Y);','Z'),('partial','X=real(C);Y=imag(C);P=nd_slice(X,2,1,2,1);Q=nd_slice(Y,2,1,2,1);Z=complex(P,Q);','Z'),('reverse','X=real(C);Y=imag(C);P=nd_slice(X,2,3,3,-1);Z=complex(P,Y);','Z'),('broadcast','X=real(C);Y=imag(C);P=nd_broadcast(X,2,3,2);Q=nd_broadcast(Y,2,3,2);Z=complex(P,Q);','Z'),('structured','if lt(0,1);Z=C;else;Z=C;end','Z'),('dense_lu','X=real(C);F=dense_lu(X);Z=X;','Z'),('dense_qr','X=real(C);F=dense_qr(X);Z=X;','Z'),('dense_chol','X=real(C);F=dense_chol(X);Z=X;','Z')]:yield bad(clone(base,label,source=source,select=sel,input_override=poison),label,'R_NATIVE_FFT_SHAPE' if label=='fft' else 'R_NATIVE_COMPLEX_SCOPE')
 # Genuine header-only Fast typed refusal without lexical complex operations.
 yield bad(clone(base,'fast',input_override=poison,flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma']),'fast_alias_only','R_NATIVE_COMPLEX_SCOPE')
 csc=b'NVCSC001'+words((2,3,2,0,1,2,2,0,1,U(2),U(3)))
 yield bad(clone(base,'csc',inputs=[src(z),('S','s','nvarray1',a)],input_override={'s':csc,'c':poisoned},source='Z=C;T=spmv(S,[1;2;3]);'),'mixed_csc','R_NATIVE_COMPLEX_SCOPE')
 if scale:
  for shape in [(100003,1),(2,3,17001)]:
   n=math.prod(shape);ap=(PZ,NZ,MS,MS|NZ,MF,MF|NZ,U(1.25),U(-2.5));bp=(MF,U(2.5),NZ,MS|NZ,PZ,U(-0.125),MS,MF|NZ,U(0.5));e=arr(shape,itertools.islice(itertools.cycle(ap),n));f=arr(shape,itertools.islice(itertools.cycle(bp),n));q=pair(e,f)
   for sel,fmt,mode in [('Z','nvcompl1','alias'),('X','nvarray1','projects'),('Y','nvarray1','projects'),('Z','nvcompl1','swap')]:yield simple(f'large_{shape}_{sel}_{mode}',q,sel,fmt,mode)
  n=(2097152-1153)//38
  for nn in (n,n+1):
   q=pair(arr((nn,1),itertools.repeat(MS,nn)),arr((nn,1),itertools.repeat(NZ,nn)));bd=simple('inline_limit_'+str(nn),q)
   yield bd if nn==n else bad(bd,'inline_limit_one_more','R5_RESPONSE_RESOURCE')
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
