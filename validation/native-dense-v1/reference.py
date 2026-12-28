#!/usr/bin/env python3
from fractions import Fraction
from hashlib import sha256
import struct,json,sys
sys.stdout.reconfigure(newline="\n")
def word(x):return struct.pack('>d',x).hex()
def run(n):
    start=n//3; plen=n//3
    h=sha256();g=sha256();energy=Fraction(0)
    for i in range(n):
        x=Fraction(-5,2) if start<=i<start+plen else Fraction(5,4)
        y=x*Fraction(2)
        h.update(struct.pack('<d',float(x)));g.update(struct.pack('<d',float(y)));energy+=y*y
    return dict(n=n,patch_start=start,patch_len=plen,source_sha256=h.hexdigest(),scaled_sha256=g.hexdigest(),energy_num=energy.numerator,energy_den=energy.denominator,work_fill=n,work_patch=2*n-plen,work_scale=4*n,logical_bytes=8*n)
x={'small_source':[word(v)for v in [1.,-0.,3.,4.,5.,6.]],'small_scaled':[word(v)for v in [-2.,0.,-6.,-8.,-10.,-12.]],'large':[run(n)for n in (100003,1000000)]}
sys.stdout.write(json.dumps(x,sort_keys=True,separators=(',',':'))+'\n')
