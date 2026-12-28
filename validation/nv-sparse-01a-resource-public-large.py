"""Realizable public 100k diagonal resource prediction, not implementation.
Imports public independent R1 oracle only, no E code/data."""
import json,sys,pathlib,importlib.util
spec=importlib.util.spec_from_file_location("resource_oracle",pathlib.Path(__file__).with_name("nv-sparse-01a-resource-public-oracle.py"))
oracle=importlib.util.module_from_spec(spec);spec.loader.exec_module(oracle)
Oracle,HARD=oracle.Oracle,oracle.HARD
n=100000
cols=[[i]for i in range(n)]
res={}
for tag,p,pc in [("natural",None,None),("provided-identity",list(range(n)),n)]:
    v=Oracle(cols,p,pc,cuts=False,clique_check=False).run()
    assert v["outcome"]=="SUCCESS" and (v["work"],v["polls"])==(21805082,101462)
    res[tag]=v
    print(tag,v["work"],v["polls"],v["peak"],v["result"]["plan_digest"])
pathlib.Path(sys.argv[1]).write_text(json.dumps(res,sort_keys=True,separators=(",",":"))+"\n")
