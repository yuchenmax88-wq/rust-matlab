#!/usr/bin/env python3
"""Independent bounded cancellation prefix from prereg contract, not actual source."""
import json,sys
rows=[]
for n in (1,513):
    w=4*n
    seq=[(stage,0,0,0,0)for stage in range(4)]
    prior=0
    for start in range(0,n,256):
        take=min(256,n-start)
        seq.append((4,0 if prior==0 else w,4*prior,prior,prior)) # before auth
        old=prior
        prior+=take
        seq.append((5,w,4*prior,old,prior)) # already paid span may complete
        seq.append((6,w,4*prior,prior,prior)) # after write
    seq.extend((stage,w,w,n,n)for stage in (7,8,9))
    rows.extend(dict(n=n,cut=i,stage=stage,prepaid=paid,authorized=auth,completed_min=lo,completed_max=hi,success=(stage==9))for i,(stage,paid,auth,lo,hi)in enumerate(seq))
assert len(rows)==26
sys.stdout.buffer.write((json.dumps(rows,sort_keys=True,separators=(',',':')) + '\n').encode('utf-8'))
