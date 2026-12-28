#!/usr/bin/env python3
"""Independent public 01a2a scalar-copy-patch R trace and resource expectation."""
import json,hashlib
def result(src,off,n,po,p,value):
 assert off+n<=len(src) and po+p<=n
 return bytes(value if po<=i<po+p else src[off+i]for i in range(n))
def trace(off,n,po,p):
 seg=[('Copy',0,n)] if p==0 else [('Copy',0,po),('Fill',po,p),('Copy',po+p,n-po-p)]
 out=[];paid=0
 for k,start,l in seg:
  for i in range(start,start+l,256):
   count=min(256,start+l-i);cost=count*(2 if k=='Copy'else 1)
   out.append(dict(kind=k,initialized=i,chunk=count,source_offset=off+i if k=='Copy'else None,work_before=paid,work_after=paid+cost));paid+=cost
 assert paid==2*n-p
 return out
def fixture(name,src,off,n,po,p,value):
 v=result(src,off,n,po,p,value);t=trace(off,n,po,p)
 return dict(id=name,source_len=len(src),source_digest=hashlib.sha256(src).hexdigest(),source_range=[off,n],patch=[po,p,value],work=2*n-p,trace=t,output_digest=hashlib.sha256(v).hexdigest(),output_words=list(v)if n<=16 else None)
def main():
 src=bytes([0x11,0x22,0x33,0x44,0x55,0x66,0x77])
 cases=[fixture('genuine-range-five',src,1,5,2,2,0xb2),fixture('full-replace',src,0,7,0,7,0x91),fixture('no-change-new-owner',src,0,7,0,1,0x11),fixture('copy-empty-patch',src,0,7,3,0,0xff),fixture('empty-range-at-end',src,7,0,0,0,0)]
 large=bytes([0x5a])*1024
 cases.extend([fixture('n770-five-chunks',large,17,770,257,257,0xb2),fixture('n513-empty-patch',large,11,513,257,0,1),fixture('n513-all-fill',large,11,513,0,513,0xfe),fixture('boundary-1-255-256',large,7,512,1,255,0x31),fixture('boundary-257-513-255',bytes([0x5a])*1100,7,1025,257,513,0x32)])
 f=cases[5]; assert f['work']==1283
 # source initialization 1024 zero work, optional nonzero full fill work1024; 
 # actual resource cancellation/race controls below use baseline B=1024 (zero source).
 cuts=[('entry',0,None),('after-reservation',0,None),('after-native',0,770),('after-materialization',0,770)]
 for c in f['trace']:cuts.append(('before-chunk-'+str(c['initialized']),c['work_before'],770))
 cuts.extend([('after-paid-first-write-hook',512,770),('before-owner-shell',1283,770),('before-commit',1283,770),('after-commit',1283,770)])
 print(json.dumps(dict(cases=cases,cancellation_cuts=[dict(id=x,paid=w,actual=a,request=770)for x,w,a in cuts],dynamic_race=dict(source_work=1024,context_work_cap=2307,pause_initialized=257,copy_paid=514,other_debit=700,need=2494,cap=2307,work_after=2238,failed_job_work=1538,other_job_work=700),adaptive=dict(owner_slots=2,metadata_initial='B',first_owner_numeric=1024,first_owner_shell=256,copy_numeric=770,copy_shell=256,observed_cap='B+2306',after_copy_numeric='B+2050',before_commit='B+2306')),sort_keys=True,separators=(',',':')))
if __name__=='__main__':main()
