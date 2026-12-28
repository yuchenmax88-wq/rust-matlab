"""Public 100k diagonal predicted exact resource and digests; no E or product build."""
import json,sys,pathlib,importlib.util
spec=importlib.util.spec_from_file_location("resource_oracle",pathlib.Path(__file__).with_name("nv-sparse-01b-r2-resource-public-oracle.py"))
mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
n=100000;c=[[i]for i in range(n)];v=[1.]*n;out={}
for tag,order in [("natural",None),("provided-identity",list(range(n)))]:
    plan=mod.plan(c,order,large_diag=True)
    a=mod.Oracle(plan,v,c,cuts=False).run()
    assert a["outcome"]=="SUCCESS"and(a["work"],a["polls"],a["peak"])==(11353680,50556,7200020)
    a["input"]=dict(order=tag,n=n,source="diagonal-ones",plan_digest=plan["plan_digest"],pattern_digest=plan["pattern_digest"])
    out[tag]=a
    exact=a.copy();exact["caps"]=[a["peak"],a["work"],a["quote"]["payload"]];out[tag+"-exact"]=exact
    print(tag,a["work"],a["polls"],a["peak"],a["result"])
    if tag=="natural":
        B,W,P=a["peak"],a["work"],a["quote"]["payload"]
        for name,caps in [("resident-1",(B-1,W,P)),("payload-1",(B,W,P-1)),("work-1",(B,W-1,P)),("floor-1",(B,a["quote"]["floor"]-1,P))]:
            b=mod.Oracle(plan,v,c,caps=caps,cuts=False).run();b["input"]=a["input"];out[tag+"-"+name]=b
            print(name,b["outcome"],b["work"],b["polls"],b["peak"])
pathlib.Path(sys.argv[1]).write_text(json.dumps(out,sort_keys=True,separators=(",",":"))+"\n")
