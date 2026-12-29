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
 ts=tokenize(s);T=len(ts);A=min(ts.count('='),512);I=min(sum(v=='if'and(i==0 or ts[i-1]in ('\n',';'))for i,v in enumerate(ts)),512);Q=min(sum(v=='repeat'and(i==0 or ts[i-1]in ('\n',';'))for i,v in enumerate(ts)),512)
 V=min(128,initial+A);R=max(1,A);K=1+2*I+Q;N=min(512,A+I+Q);J=min(8192,R*V+T);D=min(32,I+Q);B=len(s.encode('ascii'));L=512+B+256*min(B,8192)
 total=L+256*T+1024*N+1024*J+1024*min(8192,R*V)+256*A+1024*K*V+512*(1+R+I+2*Q)*V+256*K*V+1024*(3*(D+1)+4)*V+256*K+512
 return dict(L=L,T=T,A=A,I=I,Q=Q,V=V,R=R,K=K,N=N,J=J,D=D,program=total)
def context(owners,pins=2):
 # Prior released exact x86_64 public receipt slope: fresh 1 owner 8880,
 # two 9168, 3-Pin variant adds72; prior session 16 slots 13272.
 # Program-only amendment fixed shell +8192, same table/owner-shell rules.
 return 16384+400+288*owners+72*(pins-2)

def decorate_session(cases):
 """Success state only: independent actual binding-name count, not allocated owner count."""
 for c in cases:
  names={name for name,_ in c['startup']};ctx=context(c['cap']['slots'],3)
  for r in c['records']:
   if 'error' in r:continue
   line=r['line'];program=0
   if line.startswith(':'):
    if line.startswith(':load '):names.update(r['variables'])
    elif line==':clear':names.clear()
   else:
    program=quote(line,len(names))['program'];ts=tokenize(line)
    names.update(ts[i-1]for i,v in enumerate(ts)if v=='=')
   r['metadata_context_expected']=ctx;r['program_metadata_expected']=program;r['effective_metadata_expected']=ctx+program
 return cases
