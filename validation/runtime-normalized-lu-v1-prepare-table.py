#!/usr/bin/env python3
"""Render compact Rust regression for public synthetic R1 LU actions.
Usage: python -I -B validation/runtime-normalized-lu-v1-prepare-table.py validation > src/runtime_foundation/views_runtime/host/factor_v1/normalized_lu_public_table.inc.rs
Inputs: independent public reference and immutable prior LU serializer;
no product output or candidate build. CRLF sources are canonicalized for SHA.
"""
import hashlib, json, pathlib, struct, sys
p=pathlib.Path(sys.argv[1])
def load(name,expected):
    b=(p/name).read_bytes().replace(b'\r\n',b'\n')
    assert hashlib.sha256(b).hexdigest()==expected,name
    return b
ref={'__name__':'normalized_lu_public'}
b=load('runtime-normalized-lu-v1-oracle.py','2b40bacd6f3447506bd9e50558791c58af2e5192afe5a58cc91d50761724f146')
exec(compile(b,'runtime-normalized-lu-v1-oracle.py','exec'),ref);ref['load'](p)
d=ref['cases']()
# Check original frozen mathematically generated corpus (canonical LF).
assert hashlib.sha256((json.dumps(d,sort_keys=True,separators=(',',':'))+'\n').encode()).hexdigest()=='9a73182dc2bb2efc0773a499ca9a7ff030379aa45c3e7267cf069dafcd60a16a'
old=load('runtime-factor-v1-prepare-table.py','12bed591949352b442c0f80bce90630f9b351b01d342d65a1c297f0a7c73ebd9').decode()
ns={'json':json,'hashlib':hashlib};exec(old[old.index('FC='):old.index('hdr=')],ns)
cv=ns['cv'];arr=ns['arr'];opt=ns['opt'];digest=ns['digest'];bits=ns['bits'];q=ns['s']
def carrier(x):
    if x.get('recipe')=='identity-columns':
        return cv(dict(x,physical=[])).replace('raw:&[]',f'raw:identity_words({x["shape"][0]})')
    return cv(x)
def rec(name,**fields):return name+'{'+','.join(k+':'+str(v)for k,v in fields.items())+'}'
def counts(direction,d):
    if direction=='inverse':
        keys='full_rhs_scan_words rhs_normalization_attempts normalized_rhs_words forward_pivots_completed forward_row_swaps forward_products forward_subtractions back_products back_adds back_numerator_subtractions back_divisions back_rows_completed affine_reads polls output_capacity_bytes output_adopt_finite_scan output_adoptions'.split()
    else:
        keys='upper_products upper_adds upper_numerator_subtractions upper_divisions upper_rows_completed reverse_pivot_reads history_products history_subtractions reverse_row_swaps reverse_pivots_completed polls'.split()
    assert set(d)<=set(keys)
    return arr([d.get(k,0)for k in keys]+[0]*(17-len(keys)))
def progress(t):return arr([t['checked_words'],t['boundary_polls']])
def eventbytes(t):
    phase={'Entry':1,'Admitted':2,'InputChunk':3,'BeforeBody':4,'ForwardPivot':5,'BackRow':6,'UpperTransposeRow':7,'ReverseHistoryPivot':8}[t['phase']]
    # All coordinates included: start, physical_word, row, col, pivot, rhs_col, term.
    coords=[t['start'],None,t['row'],None,t['pivot'],t['rhs_col'],t['term']]
    return bytes([phase])+b''.join(struct.pack('<Q',2**64-1 if k is None else k)for k in coords)
def action(a):
    direction=a['direction'];err=a['error'];trace=a['trace']
    e='None'if err is None else 'Some('+rec('FailureSpec',code=q(err['code']),phase=q(err['phase']),word=opt(err.get('word')),row=opt(err.get('row')),pivot=opt(err.get('pivot')),rhs_col=opt(err.get('rhs_col')),term=opt(err.get('term')),operation=opt(q(err['operation'])if 'operation'in err else None),raw='0x'+err['raw_word'])+')'
    # Cancellation representative: first Entry, BeforeBody, second finite
    # chunk if available, first body event, and final event. Full schedule
    # checked independently via digest for all successful and failing actions.
    body=next((i for i,t in enumerate(trace)if t['event']!='boundary'),None)
    cuts={0,len(trace)-1}
    if body is not None:cuts.add(body)
    cuts.update(i for i,t in enumerate(trace)if t['phase']=='BeforeBody' or t['phase']=='InputChunk'and t['start']==256)
    picked=[rec('Cut',index=i,phase=q(trace[i]['phase']),scratch_sha=digest(trace[i]['scratch_sha256']),counts=counts(direction,trace[i]['counts']),progress=progress(trace[i]['progress']))for i in sorted(cuts)]
    return rec('Action',direction='NormalizedLuDirectionV1::'+('Inverse'if direction=='inverse'else'TransposeInverse'),input=bits(a['input']),scratch=bits(a['scratch']),counts=counts(direction,a['counts']),progress=progress(a['boundary_progress']),work=a['reserved_work'],error=e,event_count=len(trace),event_sha=digest(hashlib.sha256(b''.join(map(eventbytes,trace))).hexdigest()),cuts='&['+','.join(picked)+']')
lines=['// Public synthetic generated table. Reproduce with runtime-normalized-lu-v1-prepare-table.py.', '#[rustfmt::skip]','fn cases()->Vec<ReferenceCase>{vec![']
for c in d['cases']:
    lines.append('    '+rec('ReferenceCase',label=q(c['label']),a=carrier(c['A']),factor=ns['fs'](c['factor']),actions='&['+','.join(action(a)for a in c['actions'])+']')+',')
lines+= [']}', '#[rustfmt::skip]','fn adjacent_cap()->Carrier{'+carrier(d['adjacent_old_factor_cap']['A'])+'}']
x=d['legacy_order_discriminator'];lines+=['#[rustfmt::skip]','fn legacy_discriminator()->Case{'+ns['case'](dict(label='legacy-order',A=x['A'],factor=x['factor'],solves=[dict(label='old-all-forward',B=x['B'],expected=x['legacy'])]))+'}','']
sys.stdout.buffer.write('\n'.join(lines).encode())
