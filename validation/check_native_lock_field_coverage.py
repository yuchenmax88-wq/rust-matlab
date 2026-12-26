"""Black-box mutation audit of the declared field vocabulary for the declared fixture families."""
import json,subprocess,sys,tempfile
from pathlib import Path
F=Path(__file__).resolve().parent/'fixtures'
CLI=Path(sys.argv[1]).resolve()
def attempt(work,db,deck,mp,ok):
    inputs=[work/n for n in ['db','deck','map']]
    for p,s in zip(inputs,[db,deck,mp],strict=True):p.write_text(s)
    out=work/'new.ruap'
    r=subprocess.run([CLI,'workbench','physical-project-pack-mixed',*inputs,out],capture_output=True)
    if ok:
        assert r.returncode==0 and out.is_file(),r.stdout
        result=out.read_bytes();out.unlink();return result
    assert r.returncode==2 and not out.exists() and not list(work.glob('.ruat-stage-*')),(r.returncode,mp,r.stdout[:300])
def mutate_native(deck,key):
    lines=deck.splitlines();fields=key.split(':')
    dev='time' if fields[0]=='clock' else fields[0]
    i=next(i for i,l in enumerate(lines) if (l.startswith('time ') if dev=='time' else len(l.split())>=4 and l.split()[1]==dev))
    tok=lines[i].split();field=fields[-1]
    if field=='max-newton-iterations':
        if 'max-iterations' in tok:tok[-1]=str(int(tok[-1])-1)
        else:tok+=['max-iterations','63']
    elif field in ['current-gain','transresistance']:
        tok[5]=str(float(tok[5])*1.01)
    elif tok[0]=='bjt-npn':
        pos={'saturation-current':5,'thermal-voltage':7,'alpha-forward':9,'alpha-reverse':11}[field]
        tok[pos]=str(float(tok[pos])*0.99)
    elif tok[0]=='switch' and field=='initial-closed':
        tok[5]='closed' if tok[5]=='open' else 'open'
    elif tok[0]=='switch' and 'event' in fields:
        j=int(fields[-2]);idx=6+3*(j-1)
        if field=='time':tok[idx]=str(float(tok[idx])*1.01)
        else:tok[idx+2]='closed' if tok[idx+2]=='open' else 'open'
    else:
        pos={'step':1,'end':3,'resistance':4,'inductance':4,'initial-current':6,'capacitance':4,
             'initial-voltage':6,'offset':4,'peak':6,'frequency':8,'phase':10,'dc-voltage':4,'dc-current':4,'saturation-current':4,'thermal-voltage':6,'transconductance':6,'voltage-gain':6}[field]
        tok[pos]=str(float(tok[pos])*1.01 or 0.001)
    lines[i]=' '.join(tok)
    return '\n'.join(lines)+'\n'
def main():
    configs=[('M1','g2_mixed_m1/case.physics','native_m1_workspace/locked.tsv','native_m1_workspace/parameters.lock',12),
             ('M2','g2_mixed_m2/g2.physics','native_oriented_workspace/m2.tsv','native_oriented_workspace/m2.lock',13),
             ('VCVS','g3_vcvs_transient/load.physics','g3_vcvs_transient/load.tsv','g3_vcvs_transient/load.lock',10),
             ('DC','g3_dc_sources/rail.physics','g3_dc_sources/rail.tsv','g3_dc_sources/rail.lock',8),
             ('Sine','g3_sine_sources/mixed.physics','g3_sine_sources/mixed.tsv','g3_sine_sources/mixed.lock',14),
             ('NPN','g3_bjt_sources/bias.physics','g3_bjt_sources/bias.tsv','g3_bjt_sources/bias.lock',11),
             ('Meter','g3_meter_control/meter.physics','g3_meter_control/meter.tsv','g3_meter_control/meter.lock',14)]
    report={};m=0
    with tempfile.TemporaryDirectory() as scratch:
        w=Path(scratch)
        for family,k,d,b,count in configs:
            deck,db,mp=((F/p).read_text() for p in [k,d,b])
            if family=='M1':mp=mp.replace('ruat-mixed-bindings 1','ruat-mixed-bindings 2').replace('mixed-M1-six-branch','native-oriented-scalars').replace('solver native-unified-default\n','solver native-unified-default\nground G\nnodes X Y\n')
            fields={};ports={}
            records=[row for row in mp.splitlines()[5:] if not row.startswith('current-meter ')]
            meters=[row for row in mp.splitlines()[5:] if row.startswith('current-meter ')]
            assert len(records)==count
            saved=attempt(w,db,deck,mp,True)
            for row in records:
                key,pin=row.split();id_,rev=pin.split('@')
                line=next(x for x in db.splitlines() if x.startswith(id_+'\t'));cols=line.split('\t')
                wrong=cols.copy();wrong[3]='mol'
                dollar=cols.copy();dollar[2]='131.125'
                mutations={'missing field':(db,deck,mp.replace(row+'\n','')),'repeated field':(db,deck,mp+row+'\n'),
                           'wrong revision':(db,deck,mp.replace(row,key+' '+id_+'@99')),'missing record':(db.replace(line+'\n',''),deck,mp),
                           'wrong dimension':(db.replace(line,'\t'.join(wrong)),deck,mp),'changed recorded value':(db.replace(line,'\t'.join(dollar)),deck,mp),
                           'changed deck field':(db,mutate_native(deck,key),mp)}
                for tag,args in mutations.items():
                    try:attempt(w,*args,False)
                    except AssertionError as e:raise AssertionError((family,key,tag)) from e
                fields[key]=len(mutations);m+=len(mutations)
            for row in meters:
                _,meter,a,b=row.split()
                wrongs=[mp.replace(row+'\n',''),mp.replace(row+'\n',row+'\n'+row+'\n'),mp.replace(row,f'current-meter {meter} {b} {a}'),mp.replace(row,f'current-meter Unbound {a} {b}'),mp.replace(row,row.replace('current-meter ','voltage-meter '))]
                for wrong in wrongs:attempt(w,db,deck,wrong,False);m+=1
                attempt(w,db,deck.replace(f'current-sensor {meter} {a} {b}',f'current-sensor {meter} {b} {a}'),mp,False);m+=1
            for line in deck.splitlines():
                q=line.split()
                if len(q)<5 or q[0]=='time':continue
                swaps=[('out',2,3)]
                if q[0].startswith('voltage-controlled-'):swaps.append(('sense',4,5))
                if q[0]=='bjt-npn':swaps=[('C/B',2,3),('B/E',3,4),('C/E',2,4)]
                for side,a,b in swaps:
                    swapped=q.copy();swapped[a],swapped[b]=swapped[b],swapped[a]
                    attempt(w,db,deck.replace(line,' '.join(swapped)),mp,False);m+=1;ports[q[1]+':'+side]=True
                if q[0].startswith('current-controlled-'):
                    for ref in ['M2','UNKNOWN','VS']:
                        diverted=q.copy();diverted[4]=ref
                        attempt(w,db,deck.replace(line,' '.join(diverted)),mp,False);m+=1
            for old,new in [('nodes ','nodes wrong '),('ground ','ground wrong')]:
                attempt(w,db,deck,mp.replace(old,new),False);m+=1
            # A pre-existing model must not be replaced, even by a valid pack.
            (w/'new.ruap').write_bytes(saved);r=subprocess.run([CLI,'workbench','physical-project-pack-mixed',w/'db',w/'deck',w/'map',w/'new.ruap'],capture_output=True)
            assert r.returncode==2 and (w/'new.ruap').read_bytes()==saved;(w/'new.ruap').unlink()
            # Repeat the collision with the known good inputs.
            (w/'db').write_text(db);(w/'deck').write_text(deck);(w/'map').write_text(mp);(w/'new.ruap').write_bytes(saved)
            r=subprocess.run([CLI,'workbench','physical-project-pack-mixed',w/'db',w/'deck',w/'map',w/'new.ruap'],capture_output=True)
            assert r.returncode==2 and (w/'new.ruap').read_bytes()==saved;(w/'new.ruap').unlink();m+=2
            report[family]={'scalar_keys':fields,'terminal_reversals':ports,'topology_mismatch':2,'collisions':2}
    print(json.dumps({'cases':report,'refused_calls':m,'scope':'declared vocabulary, not proof over every legal netlist'},indent=2,sort_keys=True))
if __name__=='__main__':main()
