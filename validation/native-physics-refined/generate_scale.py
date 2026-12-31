"""Independently author actual connected uniform RC binary input, no product code."""
import struct,hashlib,json,sys
from pathlib import Path
N=100_000
out=Path(sys.argv[1]);out.parent.mkdir(parents=True,exist_ok=True)
with out.open('wb') as f:
 def uq(*x):f.write(struct.pack('<%dQ'%len(x),*x))
 def fq(*x):f.write(struct.pack('<%dd'%len(x),*x))
 f.write(b'NVMNA001');uq(N,4*N-1,5*N-1,N,2,5,2*N)
 na=2**64-1
 for k in range(N):
  uq(0,k,N,na,na);uq(4,k,N,na,na);uq(2,N,k,na,na)
 for k in range(1,N):uq(0,k-1,k,na,na)
 for k in range(N):fq(1.,1.,1.,99.)
 for k in range(N-1):fq(1.)
 for k in range(N):uq(3*k+2)
 fq(0.,2.)
 for k in range(2*N):fq(1.)
 fq(0.,.5,1.,1.5,2.);uq(0,1,2,1,2)
 for k in range(N):fq(1.)
 for k in range(N):fq(0.)
assert out.stat().st_size==64+(4*N-1)*40+(5*N-1)*8+N*8+2*8+2*N*8+5*8+5*8+2*N*8
print(json.dumps({'nodes':N,'devices':4*N-1,'unknowns':2*N,'targets':5,'bytes':out.stat().st_size,'sha256':hashlib.sha256(out.read_bytes()).hexdigest(),'expected_v':1,'expected_a':0,'source_W':N,'resistor_W':N,'storage_J':N/2}))
