"""Recompute six tested voltages from physical-index MNA. Requires NumPy/SciPy, not RUAT."""
import numpy as np
from scipy.sparse import csc_matrix
from scipy.sparse.linalg import splu
n=32
G=np.diag([1/(1+(i%7)*.078125) for i in range(n)])
B=np.eye(n)-np.roll(np.eye(n),1,axis=0)
L=np.array([.25+(i%5)*.015625 for i in range(n)])
drive=np.zeros(n);drive[0]=.8125;drive[15]=-.34375;drive[21]=.34375
G[7,11]+=.0625;G[7,29]-=.0625;G[20,11]-=.0625;G[20,29]+=.0625
G[9,19]-=.03125;G[9,5]+=.03125
history=[]
for k in range(4):
    if k==0:
        A=np.block([[G,B],[np.zeros_like(G),np.eye(n)]]);r=np.zeros(n);r[3]=.03125
    else:
        a,b,c=(1,-1,0) if k==1 else(1.5,-2,.5)
        A=np.block([[G,B],[B.T,-a/.125*np.diag(L)]])
        r=L/.125*(b*history[-1][n:]+c*history[max(0,k-2)][n:])
    f=np.r_[drive,r];x=splu(csc_matrix(A),permc_spec='NATURAL').solve(f)
    z=splu(csc_matrix(A),permc_spec='COLAMD').solve(f)
    assert max(abs(A@x-f))<1e-13 and max(abs(A@z-f))<1e-13 and max(abs(x-z))<1e-13
    history.append(x)
print({f'N{i:02}':history[-1][i].item() for i in [0,3,7,11,21,29]})
