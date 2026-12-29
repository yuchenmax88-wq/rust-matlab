#!/usr/bin/env python3
"""Independent source quote model over public synthetic valid tokens; no product lexer import."""
import re
# Exact public lexical subset of these fixtures. No implementation source consumed.
TOK=re.compile(r'%[^\n]*|[ \t\r]+|[\n;=(),]|[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?|[A-Za-z_][A-Za-z0-9_]*')
def tokenize(s):
 ts=[];i=0
 while i<len(s):
  m=TOK.match(s,i);assert m and m.end()>i,(i,s[i:]);v=m.group();i=m.end()
  if not (v.startswith('%')or v[0]in ' \t\r'):ts.append(v)
 return ts
def quote(s,initial):
 ts=tokenize(s);T=len(ts);A=min(ts.count('='),512)
 segs=[];curr=[]
 for t in ts:
  if t in (';','\n'):
   if curr:segs.append(curr);curr=[]
  else:curr.append(t)
 if curr:segs.append(curr)
 count=lambda name:min(sum(z[0]==name for z in segs),512)
 pair=lambda z:sum(a=='call' and b=='(' for a,b in zip(z,z[1:]))
 I,Q,F=map(count,('if','repeat','function'));C=min(pair(ts),512)
 headers=[z for z in segs if z[0]=='function'];P=sum(map(len,headers));M=max(map(len,headers),default=0)
 U=sum(len(z) for z in segs if pair(z))
 c2=bool(F or C)
 V=min(128,max(initial,M)+A if c2 else initial+A)
 R=max(1,A);K=1+2*I+Q+(F if c2 else 0);N=min(512,A+I+Q);J=min(8192,R*V+T);D=min(32,I+Q+(C if c2 else 0));H=min(32,F,C)
 B=len(s.encode('ascii'));L=512+B+256*min(B,8192)
 base=L+256*T+1024*N+1024*J+1024*min(8192,R*V)+256*A+1024*K*V+512*(1+R+I+2*Q+(C if c2 else 0))*V+256*K*V+1024*(3*(D+1)+4)*V+256*K+512
 extra=2048*F+1024*P+1024*C+256*U+256*(F+C)+4096*(H+1)+1024*H*V if c2 else 0
 return dict(L=L,T=T,A=A,I=I,Q=Q,F=F,C=C,P=P,M=M,U=U,V=V,R=R,K=K,N=N,J=J,D=D,H=H,program=base+extra)
def context(owners,pins=2):
 # Prior released exact x86_64 public receipt slope: fresh 1 owner 8880,
 # two 9168, 3-Pin variant adds72; prior session 16 slots 13272.
 # Program-only amendment fixed shell +8192, same table/owner-shell rules.
 return 16384+400+288*owners+72*(pins-2)
