#!/usr/bin/env python3
"""Generate compact public synthetic LU condition regression from independent oracle.
Usage: python -I -B validation/runtime-lu-condition-v1-prepare-table.py validation
No product output or private fixture input. Output canonical LF bytes.
"""
import hashlib,json,sys
from pathlib import Path
p=Path(sys.argv[1]);source=p/'runtime-lu-condition-v1-oracle.py'
b=source.read_bytes().replace(b'\r\n',b'\n')
assert hashlib.sha256(b).hexdigest()=='d74fb96a5d811b28f0c9879ff15b09b46edf0a8607a0649bea83c79b1c0f893a'
N={'__name__':'independent_lu_condition'};exec(compile(b,str(source),'exec'),N);N['load'](p);d=N['cases']()
assert hashlib.sha256((json.dumps(d,sort_keys=True,separators=(',',':'))+'\n').encode()).hexdigest()=='e37e1d5fd55956cd721b5fce9df097313b173a3e965ebfbb08fd89a0db6d4669'
def q(x):return json.dumps(x)
def rec(typ,**fields):return typ+'{'+','.join(k+':'+str(v)for k,v in fields.items())+'}'
def arr(xs):return '['+','.join(map(str,xs))+']'
def opt(x):return 'None' if x is None else f'Some({x})'
def raw(x):return '0x'+x
def mag(x):return '('+raw(x['mantissa_word'])+','+str(x['exponent'])+','+opt(None if x['finite_f64_word']is None else raw(x['finite_f64_word']))+')'
def digest(s):return arr('0x'+s[i:i+2]for i in range(0,64,2))
def counts(d,x):
    if d=='inverse':k='full_rhs_scan_words rhs_normalization_attempts normalized_rhs_words forward_pivots_completed forward_row_swaps forward_products forward_subtractions back_products back_adds back_numerator_subtractions back_divisions back_rows_completed affine_reads polls output_capacity_bytes output_adopt_finite_scan output_adoptions'.split()
    else:k='upper_products upper_adds upper_numerator_subtractions upper_divisions upper_rows_completed reverse_pivot_reads history_products history_subtractions reverse_row_swaps reverse_pivots_completed polls'.split()
    assert set(x)<=set(k);return [x.get(y,0)for y in k]+[0]*(17-len(k))
def role(h):return 'ConditionRoleV1::'+({'forward':f'Main{{iteration:{h["iteration"]}}}','adjoint':f'Adjoint{{iteration:{h["iteration"]}}}','alternating':'Alternating'}[h['role']])
def hook_event(h,t):
    cr=rec('ConditionHookCoordsV1',physical_word='None',row=opt(t['row']),col='None',pivot=opt(t['pivot']),rhs_col=opt(t['rhs_col']),term=opt(t['term']))
    if t['event']=='inverse':return 'LuConditionHookEventV1::'+rec('InverseBody',phase='LuPhaseV1::'+t['phase'],coords=cr)
    if t['event']=='transpose':return 'LuConditionHookEventV1::'+rec('TransposeBody',phase='LuConditionTransposePhaseV1::'+t['phase'],coords=cr)
    if t['phase']=='InputChunk':return f'LuConditionHookEventV1::InputChunk{{start:{t["start"]}}}'
    return 'LuConditionHookEventV1::'+t['phase']
def progress(n,hs,computed):
    # All common fields and aggregates derived from independent numerical hook
    # roster, not from candidate receipts or iterations estimated by work quote.
    c=(n+255)//256;v=[0]*33
    v[0]=3+n*c;v[1:7]=[n*n]*6;v[7]=n;v[8]=8*n
    agg={'inverse':[0]*4,'transpose':[0]*4};cnt={'inverse':[0]*17,'transpose':[0]*17}
    for h in hs:
        r=h['role'];dr=h['direction'];v[0]+=c+1;v[25]+=1
        if r=='adjoint':v[12]+=n;v[13]+=n;v[14]+=1
        else:
            v[9]+=n;v[10]+=n;v[11]+=1
            if r=='forward':v[23]+=1
        if h['error']is not None:break
        v[0]+=2*c+2;v[26]+=1;v[27+['forward','adjoint','alternating'].index(r)]+=1
        bp=h['boundary_progress'];g=[1,h['reserved_work'],bp['checked_words'],bp['boundary_polls']]
        v[30]+=g[1];v[31]+=g[2];v[32]+=g[3]
        agg[dr]=[x+y for x,y in zip(agg[dr],g)];cnt[dr]=[x+y for x,y in zip(cnt[dr],counts(dr,h['counts']))]
        if r=='adjoint':v[18]+=n;v[19]+=n;v[20]+=1;v[22]+=1
        else:
            v[15]+=n;v[16]+=n;v[17]+=1;v[21]+=1
            if r=='forward':v[24]+=1
    if computed:v[0]+=2
    return rec('ExpectedProgress',common=arr(v),inverse=arr(agg['inverse']),transpose=arr(agg['transpose']),inverse_counts=arr(cnt['inverse']),transpose_counts=arr(cnt['transpose']))
def carrier(a):
    n=a['shape'][0]
    if a.get('recipe')=='identity-columns':lanes=[(i*(n+1),'3ff0000000000000')for i in range(n)]
    else:lanes=[(i,w)for i,w in enumerate(a['physical'])if w!='0000000000000000']
    return rec('Carrier',n=n,parent=arr(a['parent_shape']),offset=a['offset_elements'],strides=arr(a['strides']),view=str(a['derived']).lower(),nonzero='&['+','.join(f'({i},{raw(w)})'for i,w in lanes)+']')
lines=['// Public synthetic LU condition cases. Generate with runtime-lu-condition-v1-prepare-table.py.','#[rustfmt::skip]','static CASES:&[Case]=&[']
for c in d['cases']:
    a,f=c['A'],c['factor'];n=a['shape'][0]
    if f['status']=='refused':
        code={'pivot_threshold':'R_A04_NEAR_PIVOT','zero_matrix':'R_A04_ZERO_SCALE','normalization_erasure':'R_A04_A_NORMALIZATION_ERASURE'}[f['reason']]
        out='Outcome::FactorRefused('+rec('FactorFailure',code=q(code),phase='LuPhaseV1::'+f['phase'],row=opt(f['row']),col=opt(f['column']),pivot=opt(f['pivot_step']),operation=q(f['operation']),raw=opt(None if f['raw_word']is None else raw(f['raw_word'])))+')'
    else:
        e=c['estimate'];hs=[t for t in e['trace']if t['role']in('forward','adjoint','alternating')]
        assert len(hs)==e['hook_calls_started'];assert sum(h['error']is None for h in hs)==e['applications']
        p=progress(n,hs,e['status']=='computed')
        if e['status']=='computed':
            w=e['best_witness'];witness='ConditionWitnessV1::'+(w['kind']if w['kind']!='Basis'else f'Basis{{index:{w["index"]}}}')
            est='EstimateOutcome::Computed(&'+rec('EstimateGood',magnitudes=arr(mag(e[k])for k in ('source_norm','inverse_norm_estimate','raw_condition_estimate','condition_estimate','reciprocal_condition_estimate')),clamped=str(e['clamped_to_unity']).lower(),witness=witness,iteration=opt(w['main_iteration']),stop='ConditionStopV1::'+e['main_stop'],main=e['main_iterations'],applications=e['applications'])+')'
        else:
            h=hs[-1];x=h['error'];assert x is not None
            direction='LuConditionDirectionV1::'+('Inverse'if h['direction']=='inverse'else'TransposeInverse')
            event=rec('LuConditionEventV1::Hook',role=role(h),direction=direction,event=hook_event(h,h['trace'][-1]))
            est='EstimateOutcome::Refused(&'+rec('HookFailure',role=role(h),event=event,direction=direction,code=q(x['code']),phase=q(x['phase']),row=opt(x['row']),pivot=opt(x['pivot']),rhs_col=opt(x['rhs_col']),term=opt(x['term']),operation=q(x['operation']),raw=raw(x['raw_word']),counts=arr(counts(h['direction'],h['counts'])),boundary=arr([h['boundary_progress']['checked_words'],h['boundary_progress']['boundary_polls']]))+')'
        out='Outcome::Factored(&'+rec('Factored',source=digest(f['source_digest']),factor=digest(f['factor_digest']),scale=raw(f['scale_raw']),eps=raw(f['eps_raw']),progress=p,outcome=est)+')'
    lines.append('    '+rec('Case',label=q(c['label']),carrier=carrier(a),outcome=out)+',')
lines+= ['];','']
sys.stdout.buffer.write('\n'.join(lines).encode('utf-8'))
