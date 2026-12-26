"""Independent physical-index MNA for these two synthetic decks only; NumPy/SciPy (not RUAT)."""
import json
from pathlib import Path
import numpy as np
from scipy.sparse import csc_matrix
from scipy.sparse.linalg import splu

def solve(path):
    g=np.zeros((32,32)); src=np.zeros(32); inc=np.zeros((32,32)); li=np.zeros(32); init=np.zeros(32); k=0
    node=lambda s: int(s[1:]) if s!='G' else None
    def rel(a,b):
        x=np.zeros(32)
        if a!='G':x[node(a)]+=1
        if b!='G':x[node(b)]-=1
        return x
    for line in path.read_text().splitlines():
        f=line.split();tag=f[0]
        if tag=='resistor':i=rel(f[2],f[3]);g+=np.outer(i,i)/float(f[4])
        elif tag=='current':src-=rel(f[2],f[3])*float(f[4])
        elif tag=='voltage-controlled-current':g+=np.outer(rel(f[2],f[3]),rel(f[4],f[5]))*float(f[6])
        elif tag=='inductor':inc[:,k]=rel(f[2],f[3]);li[k]=float(f[4]);init[k]=float(f[6]);k+=1
        elif tag not in ('ruat-physics','node','time','ground'):raise ValueError(tag)
    assert k==32; history=[]
    for k in range(4):
        if k==0:
            A=np.block([[g,inc],[np.zeros_like(g),np.eye(32)]]);b=init
        else:
            a,h,s=(1.,-1.,0.)if k==1 else(1.5,-2.,.5)
            A=np.block([[g,inc],[inc.T,-a/.125*np.diag(li)]])
            b=li/.125*(h*history[-1][32:]+s*history[max(0,k-2)][32:])
        rhs=np.r_[src,b];x=splu(csc_matrix(A),permc_spec='COLAMD').solve(rhs)
        y=splu(csc_matrix(A),permc_spec='NATURAL').solve(rhs)
        assert max(abs(A@x-rhs))<1e-13 and max(abs(A@y-rhs))<1e-13 and max(abs(x-y))<1e-13
        history.append(x)
    return [float(history[-1][i])for i in [0,3,8,15,23,31]]
if __name__=='__main__':print(json.dumps({f.stem:solve(f) for f in sorted(Path(__file__).parent.glob('*.physics'))},indent=2))
