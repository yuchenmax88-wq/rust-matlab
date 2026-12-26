"""Generate frozen synthetic independent reference without RUAT.
Requires pinned numpy/scipy versions recorded alongside artifact.
"""
import csv,hashlib
from pathlib import Path
import numpy as np
import scipy
from scipy.integrate import solve_ivp
ROOT=Path(__file__).parent
assert hashlib.sha256((ROOT/'CONTRACT.md').read_bytes()).hexdigest()=='8e6751f6c121a4a3e54cbc90cedc1aa38001fad0268e8523f989789ecc442206'
def fields(y,i):
    x=(y/3.-i-.005*y)/(1./3.+.001)
    id=1e-7*np.expm1(y/.05)
    ir=(x-y)/3.
    return np.array([x,x,y,y,x-y,x]),np.array([i,.001*x,ir-id,id,ir,.005*y])
def rhs(t,z):
    v,i=fields(*z)
    return [i[2]/1e-5,v[0]/1e-3]
t=np.arange(2001,dtype=float)/(2000.*1000.)
r=solve_ivp(rhs,(0.,.001),[.6,.02],method='Radau',t_eval=t,rtol=2e-12,atol=2e-15)
s=solve_ivp(rhs,(0.,.001),[.6,.02],method='DOP853',t_eval=t,rtol=2e-13,atol=2e-16)
assert r.success and s.success
v,i=fields(*r.y);v2,i2=fields(*s.y)
assert np.max(np.abs(v-v2))<=5e-9 and np.max(np.abs(i-i2))<=1e-9
names=['L','Rs','C','D','R','F']
with (ROOT/'reference.csv').open('w',newline='') as f:
    w=csv.writer(f,lineterminator='\n')
    w.writerow(['time_s']+[k+'_V' for k in names]+[k+'_A' for k in names])
    for row in np.column_stack((t,v.T,i.T)):
        w.writerow([format(x,'.17g') for x in row])
print('NumPy',np.__version__,'SciPy',scipy.__version__)
print('max_diff_V',np.max(np.abs(v-v2)), 'max_diff_A',np.max(np.abs(i-i2)))
print('sha256',hashlib.sha256((ROOT/'reference.csv').read_bytes()).hexdigest())
