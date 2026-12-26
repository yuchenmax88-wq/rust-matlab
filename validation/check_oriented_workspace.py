"""Portable Linux CLI experiment for locked devices, checked against frozen independent M2."""
import csv
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "validation/fixtures/g2_mixed_m2"
LOCK = ROOT / "validation/fixtures/native_oriented_workspace"
NEW, OLD = [Path(x).resolve() for x in sys.argv[1:3]]
def sha(data): return hashlib.sha256(data).hexdigest()
def digest(p): return sha(p.read_bytes())
def invoke(cli, args, code):
    r = subprocess.run([cli, *args], capture_output=True, timeout=60)
    assert r.returncode == code, (r.returncode, args, r.stdout[:500], r.stderr[:500])
    return r.stdout
def wb(cli, op, args, code=0): return invoke(cli, ["workbench", "physical-project-" + op, *args], code)
def rows(p): return list(csv.DictReader(p.read_text().splitlines()))
def inventory(p): return {x.name: digest(x) for x in sorted(p.iterdir())}
def case_lock(name):
    db, mapping = (LOCK/"m2.tsv").read_text(), (LOCK/"m2.lock").read_text()
    def revise(key, before, value, revision):
        nonlocal db,mapping
        assert db.count(f"{key}\t1\t{before}\t")==1
        db=db.replace(f"{key}\t1\t{before}\t",f"{key}\t{revision}\t{value}\t")
        mapping=mapping.replace(" "+key+"@1\n"," "+key+f"@{revision}\n")
    if name in ("g0","g1"):
        revised={"g0":("1.9073486328125e-06",3),"g1":("9.5367431640625e-07",2)}[name]
        revise("step","4.76837158203125e-07",*revised)
    if name in ("left1","left2"):
        t,rev={"left1":("7.337e-05",3),"left2":("0.00024361",2)}[name]
        revise("endTime","0.0006103515625",t,rev)
        keys=["eventTwoTime","eventTwoState"]
        if name=="left1": keys+=["eventOneTime","eventOneState"]
        for key in keys:
            db="".join(z for z in db.splitlines(True) if not z.startswith(key+"\t"))
            mapping="".join(z for z in mapping.splitlines(True) if not z.endswith(" "+key+"@1\n"))
    return db,mapping
def channels(folder):
    by={}
    for r in rows(folder/"audit.csv"):
        t=float(r["time_s"])
        if r["kind"]=="branch":
            by.setdefault(t,{})[r["label"]]=[float(r[x]) for x in ("voltage_V","current_a_A","power_absorbed_W")]
    return by,{float(r["time_s"]):r for r in rows(folder/"waveforms.csv")}
def screen(by,waves,grid,reference,limit,events):
    axis=sorted([k*2**(-19-grid) for k in range(1+(320<<grid))]+events)
    assert len(by)==len(axis)==len(waves)
    peak=[0.]*6
    def stored(frame):
        return (1e-5*frame["C"][0]**2+.001*frame["L"][1]**2)/2
    initial=stored(by[axis[0]])
    assert float(waves[axis[0]]["E_storage_J"])==0.0
    for t in axis:
        a=by[t]; w=waves[t]; r=reference[t]
        assert set(a)=={"L","C","Rbase","Rd","S"}
        v,i,heat=map(float,(r["expm_V"],r["expm_A"],r["DOP853_loss_J"]))
        closed=bool(int(r["closed"])); arm=v/8 if closed else 0; y=0 if closed else v
        expected={"L":(v,i),"C":(v,-i-v/220-arm),"Rbase":(v,v/220),"Rd":(v-y,arm),"S":(y,arm)}
        norm=max(max(abs(a[k][0]-vr),10*abs(a[k][1]-ir)) for k,(vr,ir) in expected.items())
        state=max(abs(a["C"][0]-v),10*abs(a["L"][1]-i))
        kcl=max(abs(sum(a[k][1] for k in ("C","L","Rbase","Rd"))),abs(a["Rd"][1]-a["S"][1]))
        power=max(abs(sum(z[2] for z in a.values())),max(abs(z[2]-z[0]*z[1]) for z in a.values()))
        e=.5*(1e-5*v*v+.001*i*i)
        loss=abs(float(w["E_resistor_J"])-heat)
        defect=abs(float(w["E_balance_J"]))
        # E_storage_J is the change since t0, not absolute stored energy (frozen
        # M2 contract, screen()). Check BOTH physical state and reported change;
        # no fitted offset or relaxation of the frozen external oracle bounds.
        observed=stored(a)
        assert abs(observed-e)<=limit["storage_J_per_grid"][grid]
        assert abs(float(w["E_storage_J"])-(observed-initial))<=1e-13
        assert abs(observed-initial+float(w["E_resistor_J"]))<=limit["energy_defect_J_per_grid"][grid]
        for j,z in enumerate([state,norm,kcl,power,loss,defect]): peak[j]=max(peak[j],z)
    for j,(z,lim) in enumerate(zip(peak,[limit["state_Veq_per_grid"][grid],limit["full_branch_Veq_per_grid"][grid],limit["kcl_A"],limit["power_W"],limit["integrated_loss_J_per_grid"][grid],limit["energy_defect_J_per_grid"][grid]],strict=True)):
        assert z<=lim,(j,z,lim)
    return dict(zip(["state_Veq","branches_Veq","KCL_A","power_W","loss_J","defect_J"],peak,strict=True))
def main():
    assert digest(DATA/"contract.json")=="863e7d9a328af45de7db48c67e17cbeab602fcdcd569224e9e02c80e6e42e329"
    assert digest(DATA/"reference.csv")=="1ec7871569ebb2bd35b1e4a1c3c8ecabba6959cd86aa2d86b1367b48895d8a7a"
    contract=json.loads((DATA/"contract.json").read_text());limits=contract["criteria"];events=contract["events_s"]
    reference={float(r["time_s"]):r for r in rows(DATA/"reference.csv")}
    results={}; runs={}; rejects=0
    with tempfile.TemporaryDirectory() as tmp:
        t=Path(tmp)
        legacy=ROOT/"validation/fixtures/native_m1_workspace"
        m1deck=ROOT/"validation/fixtures/g2_mixed_m1/case.physics"
        m1inputs=[legacy/"locked.tsv",m1deck,legacy/"parameters.lock"]
        m1old=t/"legacy_old.ruap";m1new=t/"legacy_new.ruap"
        for cli,f in [(OLD,m1old),(NEW,m1new)]:
            wb(cli,"pack-mixed",[*m1inputs,f])
        assert m1new.read_bytes()==m1old.read_bytes()
        assert wb(NEW,"inspect",[m1old])==wb(OLD,"inspect",[m1old])
        wb(NEW,"save-as",[m1old,t/"resaved"]);assert (t/"resaved").read_bytes()==m1old.read_bytes()
        for name in ("g0","g1","g2","perm","left1","left2"):
            d=t/name; d.mkdir(); src=d/"auth"; src.mkdir(); dest=d/"destination"; dest.mkdir()
            deck=DATA/(name+".physics"); assert digest(deck)==contract["inputs"][deck.name]
            db,mapping=case_lock(name); (src/"data").write_text(db); (src/"map").write_text(mapping); shutil.copyfile(deck,src/"deck")
            assets=[src/f for f in ("data","deck","map")]; saved=src/"first.ruap"; moved=dest/"saved.ruap"
            wb(NEW,"pack-mixed",[*assets,saved]); wb(NEW,"save-as",[saved,moved]); assert moved.read_bytes()==saved.read_bytes()
            wb(OLD,"inspect",[moved],2) # Old M1-only reader must explicitly reject the new binding dialect.
            direct=invoke(OLD,["physics",deck,d/"old-output"],3); shutil.rmtree(src)
            (dest/"unrelated-record").write_text("external observation; not a native model")
            meta=json.loads(wb(NEW,"inspect",[moved])); assert meta["profile"]=="native-oriented-scalars" and meta["executed"] is False and not meta["external_record_input"]
            assert meta["checked_scalar_locks"]==len(db.splitlines())-1
            restored=dest/"restored-data"; wb(NEW,"unpack-data",[moved,restored]); assert restored.read_text()==db
            folder=dest/"result";out=wb(NEW,"run",[moved,folder],3); assert out==direct
            assert inventory(folder)==inventory(d/"old-output") and len(inventory(folder))==3
            z=json.loads(out); expected={"left1":0,"left2":1}.get(name,2); assert z["status"]=="unchecked" and z["solver"]["switch_events"]==expected
            by,waves=channels(folder); runs[name]=by,waves
            metrics={} if name.startswith("left") else screen(by,waves,{"g0":0,"g1":1}.get(name,2),reference,limits,events)
            results[name]={"samples":len(by),"locks":meta["checked_scalar_locks"],"events":expected,"sha256":inventory(folder),"max":metrics}
        for a,b in [("g0","g1"),("g1","g2")]: assert results[a]["max"]["state_Veq"]>=1.5*results[b]["max"]["state_Veq"]
        assert results["g2"]["sha256"]==results["perm"]["sha256"]
        jumps=[]
        for j,time in enumerate(events):
            left,wl=runs[f"left{j+1}"];right,wr=runs["g2"]; assert max(left)==time
            v=abs(left[time]["C"][0]-right[time]["C"][0]);i=abs(left[time]["L"][1]-right[time]["L"][1])
            dl=abs(float(wl[time]["E_resistor_J"])-float(wr[time]["E_resistor_J"]))
            jump=abs(left[time]["S"][1]-right[time]["S"][1])
            assert max(v,10*i)<=limits["left_right_state_Veq"] and dl<=limits["left_right_E_J"] and jump>=limits["switch_current_jump_A_min"]
            jumps.append(jump)
        # Reversion of an allowed assertion is not enough: each role, record and reference node must agree.
        db,m=case_lock("g2"); deck=(DATA/"g2.physics").read_text();bad=t/"bad";bad.mkdir()
        def refuse(d,k,mp):
            nonlocal rejects
            for filename,txt in zip(("db","deck","map"),(d,k,mp),strict=True): (bad/filename).write_text(txt)
            out=bad/"must-not-exist"; wb(NEW,"pack-mixed",[*[bad/x for x in ("db","deck","map")],out],2)
            assert not out.exists(); rejects+=1
        for row in m.splitlines()[5:]:
            key,id_=row.split()
            for altered in [m.replace(row,key+" "+id_+"9"),m.replace(row+"\n",""),m+row+"\n"]:refuse(db,deck,altered)
        for old,new in [("ground G","ground X"),("nodes X Y","nodes Y X"),("initial-closed","initial-voltage"),("event:1:time","event:2:time"),("eventTwoState@1","initialClosed@1")]:
            assert old in m;refuse(db,deck,m.replace(old,new))
        for old,new in [("S Y G","S G Y"),("0.00007337 s","0.00007338 s"),("0.00024361 s","0.00024360 s"),("0.00024361 s open","0.00024361 s open 0.0003 s closed"),("schedule open 0.00007337 s closed 0.00024361 s open","schedule closed 0.00007337 s open 0.00024361 s closed")]:
            assert old in deck;refuse(db,deck.replace(old,new),m)
        refuse(db,(DATA/"invalid.physics").read_text(),m)
        refuse(db.replace("1\t0\t1\tdemo","1\t0\tA\tdemo"),deck,m)
        assert not list(t.rglob(".ruat-stage-*")) and not list(t.rglob(".ruat-physics-stage-*"))
        print(json.dumps({"scope":"synthetic M2, native unified only","cases":results,"rejections":rejects,"switch_current_jumps_A":jumps},indent=2,sort_keys=True))
if __name__=="__main__":main()
