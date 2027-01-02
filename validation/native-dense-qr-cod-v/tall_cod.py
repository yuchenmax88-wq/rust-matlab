import json
from pathlib import Path
from cod_prelim import *
a,b,d,kb,kd=P.tall_inputs()
pf,primary=P.factor(a)
sf,sec=secondary(primary)
print('primary',pf['factor_digest'],'secondary',sf['factor_digest'],sf['permutation'],flush=True)
results=[]
for B,known in [(b,kb),(d,kd)]:
    ideal=[]
    for j in range(2):
        c=value(known[3*j+2]);v=value(known[3*j+1])
        ideal.append([4*c/17,v,16*c/17])
    g,o,rr,t=solve(primary,sec,B)
    assert o is not None,g
    g['exact_model']=minnorm_model(primary,t,o)
    g['original_exact']=original_exact_metrics(a,B,o,rr,ideal,[[4,0,-1]])
    g['ideal_coefficients']=[[R['rat'](v)for v in q]for q in ideal]
    print(B.owner,g['x_column_major'],g['residual_norm'],g['original_exact'],flush=True)
    results.append(g)
assert [v['exact_rss'] for v in results[0]['original_exact']]==[['6250','1'],['56250','1']]
assert [v['exact_rss'] for v in results[1]['original_exact']]==[['25000','1'],['156250','1']]
Path(__file__).with_name('tall-cod-preliminary.json').write_text(json.dumps(dict(primary=pf,secondary=sf,solves=results),sort_keys=True,separators=(',',':'))+'\n')
