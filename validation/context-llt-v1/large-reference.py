#!/usr/bin/env python3
"""Independent analytic compact diagonal and tridiagonal factor references."""
import json,sys,hashlib,struct,math
from pathlib import Path
from itertools import islice
from fractions import Fraction as Q
P=Path(__file__).parent
def feed(h,it,w=8):
 it=iter(it);fmt='I'if w==4 else'Q'
 while z:=list(islice(it,8192)):
  h.update(struct.pack('<'+str(len(z))+fmt,*z))
def word(v):return struct.unpack('<Q',struct.pack('<d',v))[0]
def sqrt(v):
 x=math.sqrt(v);lo=math.nextafter(x,-math.inf);hi=math.nextafter(x,math.inf)
 assert ((Q(lo)+Q(x))/2)**2<=Q(v)<=((Q(x)+Q(hi))/2)**2
 return x
def generate(n,band=False):
 M=3*n-2 if band else n;F=2*n-1 if band else n;U=n-1 if band else 0
 def ptr():
  if not band:yield from range(n+1);return
  yield 0
  for j in range(1,n):yield 3*j-1
  yield M
 def row():
  for j in range(n):
   if band:yield from range(max(0,j-1),min(n,j+2))
   else:yield j
 def raw():
  for j in range(n):
   if band:
    for i in range(max(0,j-1),min(n,j+2)):yield word(4. if i==j else -1.)
   else:yield word(2.)
 def lp():
  if not band:yield from range(n+1);return
  for j in range(n):yield 2*j
  yield F
 def lr():
  for j in range(n):
   yield j
   if band and j+1<n:yield j+1
 def ip():
  if not band:yield from (0 for _ in range(n+1));return
  yield 0;yield from range(n)
 def pairs():
  if band:
   for j in range(n-1):yield j;yield 2*j+1
 h=hashlib.sha256(b'nv-context-sparse-pattern-v1\0'+struct.pack('<QQ',n,M));feed(h,ptr());feed(h,row());pat=h.digest()
 h=hashlib.sha256(b'nv-context-sparse-llt-plan-v1\0'+bytes([4,0])+struct.pack('<QQQ',n,M,F)+U.to_bytes(16,'little')+pat)
 for a in (range(n),range(n),lp(),lr(),ip(),pairs()):feed(h,a,4)
 plan=h.digest()
 h=hashlib.sha256(b'nv-context-sparse-llt-source-v1\0'+plan+struct.pack('<QQ',n,M));feed(h,raw());source=h.digest()
 scale=word(4. if band else 2.);th=word(32.*2**-52*n)
 h=hashlib.sha256(b'nv-context-sparse-llt-factor-v1\0'+plan+source+struct.pack('<QQQ',n,M,F)+U.to_bytes(16,'little')+struct.pack('<QQ',scale,th))
 worst=Q(0)
 def fac():
  nonlocal worst
  if not band:
   for _ in range(n):yield word(1.0)
   return
  prev=0.
  for j in range(n):
   d=sqrt(float(Q(1)-Q(float(Q(prev)*Q(prev)))))
   residual=abs(Q(1)-Q(d)*Q(d)-Q(prev)*Q(prev));worst=max(worst,residual)
   yield word(d)
   if j+1<n:
    prev=float(Q(-1,4)/Q(d));worst=max(worst,abs(Q(prev)*Q(d)+Q(1,4)));yield word(prev)
 feed(h,fac());factor=h.digest()
 return dict(n=n,band=band,m=M,f=F,u=U,pattern=pat.hex(),plan=plan.hex(),source=source.hex(),factor=factor.hex(),scale=scale,threshold=th,max_abs_residual=str(worst))
out=[generate(n)for n in (100001,1000000,10000000)]+[generate(100003,True)]
sys.stdout.buffer.write((json.dumps(out,sort_keys=True,separators=(',',':'))+'\n').encode())
