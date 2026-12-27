#!/usr/bin/env python3
"""Public synthetic test adapter; independent numerical inputs/expected outputs frozen before E."""
from pathlib import Path
import hashlib,json,sys
P=Path(sys.argv[1]);O=Path(sys.argv[2]);O.mkdir(parents=True,exist_ok=True)
def load(name,hexsha):
 b=(P/name).read_bytes();assert hashlib.sha256(b).hexdigest()==hexsha;return json.loads(b)
pub=load('public-numerical.json','2213d12af9e481d67c4403d6f3ad9872cbc0bbeb17c72145d14f794ea141a2cf')
scale=load('public-scale.json','d61505797c12547a8c361e68a1a26ab5177d2c89b18a28f70a4cb05529becb2d')
FC='full_source_scan_words source_visible_scale_words normalization_attempts normalized_coefficients pivot_search_comparisons pivots_completed pivot_active_growth_checks pivot_suffix_swaps multiplier_divisions coefficient_products coefficient_subtractions coefficient_growth_checks'.split()
SC='full_rhs_scan_words rhs_normalization_attempts normalized_rhs_words forward_pivots_completed forward_row_swaps forward_products forward_subtractions back_products back_adds back_numerator_subtractions back_divisions back_rows_completed'.split()
def s(x): return json.dumps(x,ensure_ascii=True)
def arr(x): return '['+','.join(map(str,x))+']'
def raw(x):return '0x'+x
def bits(xs):return '&['+','.join(map(raw,xs))+']'
def digest(x):return '['+','.join('0x'+x[i:i+2]for i in range(0,64,2))+']'
def opt(x):return 'None' if x is None else f'Some({x})'
def cv(a):
 if 'physical' in a: physical=a['physical']
 elif a['owner']=='A-wilkinson':
  n=a['shape'][0]
  physical=['3ff0000000000000' if j==n-1 or i==j else 'bff0000000000000' if i>j else '0000000000000000' for j in range(n)for i in range(n)]
  assert hashlib.sha256(b''.join(bytes.fromhex(w)[::-1] for w in physical)).hexdigest()==a['physical_sha256']
 else: physical=[]
 return ('Carrier{owner:'+s(a['owner'])+',shape:'+arr(a['shape'])+',parent:'+arr(a['parent_shape'])+',offset:'+str(a['offset_elements'])+',strides:'+arr(a['strides'])+',derived:'+str(a['derived']).lower()+',raw:'+bits(physical)+',physical_sha:'+digest(a['physical_sha256'])+'}')
def failure(x,stage):
 reason=x['reason'];ph=x['phase'];op=x['operation']
 if reason=='pivot_threshold':code='R_A04_NEAR_PIVOT'
 elif reason=='growth_threshold':code='R_A04_GROWTH'
 elif reason=='zero_matrix':code='R_A04_ZERO_SCALE'
 elif reason=='nonfinite_input':code='R_A04_A_NONFINITE' if stage=='factor' else 'R_A04_B_NONFINITE';ph='ScanChunk'
 elif reason=='normalization_erasure':code='R_A04_A_NORMALIZATION_ERASURE' if stage=='factor' else 'R_A04_B_NORMALIZATION_ERASURE'
 elif reason=='nonfinite_arithmetic':code={'PackRow':'R_A04_A_NORMALIZATION_NONFINITE','NormalizeColumn':'R_A04_B_NORMALIZATION_NONFINITE','Eliminate':'R_A04_FACTOR_NONFINITE','ForwardPivot':'R_A04_FORWARD_NONFINITE','BackRow':'R_A04_BACK_NONFINITE'}[ph]
 else:raise ValueError((reason,ph))
 col=x.get('column');k=x.get('pivot_step')
 return f'Failure{{code:{s(code)},phase:{s(ph)},op:{s(op)},row:{opt(x.get("row"))},col:{opt(col if stage=="factor" else None)},rhs_col:{opt(col if stage=="solve" else None)},pivot:{opt(k if ph!="BackRow" else None)},term:{opt(k if ph=="BackRow" else None)},raw_word:{("Some("+raw(x["raw_word"])+")") if x.get("raw_word") else "None"},counts:&{arr([x["counts_prefix"][k]for k in FC if stage=="factor"] if stage=="factor" else [x["counts_prefix"][k]for k in SC])}}}'
def fs(x):
 if x['status']!='computed':return 'FExpect::Bad('+failure(x,'factor')+')'
 return 'FExpect::Ok(FGood{scale:'+raw(x['scale_raw'])+',eps:'+raw(x['eps_raw'])+',source:'+digest(x['source_digest'])+',factor:'+digest(x['factor_digest'])+',pack_sha:'+digest(x['packed_row_major_sha256'])+',pivot_sha:'+digest(x['pivot_tape_sha256'])+',pivots:&'+arr(x['pivots'])+',pack:'+bits(x.get('packed_row_major',[]))+',counts:'+arr([x['counts'][k]for k in FC])+',source_bytes:'+str(x['source_retained_full_bytes'])+',packed_bytes:'+str(x['packed_bytes'])+',pivot_bytes:'+str(x['pivot_bytes'])+',resident:'+str(x['factor_numeric_resident_bytes'])+'})'
def ss(x):
 if x['status']!='computed':return 'SExpect::Bad('+failure(x,'solve')+')'
 sample='&['+','.join('('+k+','+raw(v)+')' for k,v in x.get('x_sample',{}).items())+']'
 return 'SExpect::Ok(SGood{x:'+bits(x.get('x_column_major',[]))+',samples:'+sample+',x_sha:'+digest(x['x_column_major_sha256'])+',counts:'+arr([x['counts'][k]for k in SC])+',shared:'+str(x['rhs_owner_shared_with_retained_a']).lower()+',rhs_full:'+str(x['rhs_full_bytes'])+',rhs_additional:'+str(x['rhs_additional_resident_bytes'])+',output:'+str(x['output_bytes'])+',resident:'+str(x['solve_numeric_resident_bytes'])+'})'
def case(c):
 return 'Case{label:'+s(c['label'])+',seed:'+opt(c.get('seed'))+',a:'+cv(c['A'])+',f:'+fs(c['factor'])+',solves:&['+','.join('Solve{label:'+s(z['label'])+',b:'+cv(z['B'])+',s:'+ss(z['expected'])+'}'for z in c['solves'])+']}'
hdr='''// Generated from frozen, public-only independent numerical corpus. No protected data.
#[derive(Clone, Copy, Debug)] struct Carrier {owner:&'static str,shape:[u64;2],parent:[u64;2],offset:u64,strides:[i64;2],derived:bool,raw:&'static[u64],physical_sha:[u8;32]}
#[derive(Clone, Copy, Debug)] struct Failure {code:&'static str,phase:&'static str,op:&'static str,row:Option<u64>,col:Option<u64>,rhs_col:Option<u64>,pivot:Option<u64>,term:Option<u64>,raw_word:Option<u64>,counts:&'static[u64]}
#[derive(Clone,Copy,Debug)] struct FGood {scale:u64,eps:u64,source:[u8;32],factor:[u8;32],pack_sha:[u8;32],pivot_sha:[u8;32],pivots:&'static[u64],pack:&'static[u64],counts:[u64;12],source_bytes:u64,packed_bytes:u64,pivot_bytes:u64,resident:u64}
#[derive(Clone,Copy,Debug)] enum FExpect {Ok(FGood),Bad(Failure)}
#[derive(Clone,Copy,Debug)] struct SGood {x:&'static[u64],samples:&'static[(usize,u64)],x_sha:[u8;32],counts:[u64;12],shared:bool,rhs_full:u64,rhs_additional:u64,output:u64,resident:u64}
#[derive(Clone,Copy,Debug)] enum SExpect {Ok(SGood),Bad(Failure)}
#[derive(Clone,Copy,Debug)] struct Solve {label:&'static str,b:Carrier,s:SExpect}
#[derive(Clone,Copy,Debug)] struct Case {label:&'static str,seed:Option<u64>,a:Carrier,f:FExpect,solves:&'static[Solve]}
'''
assert len(FC)==len(SC)==12
text=hdr+'static PUBLIC:&[Case]=&[\n'+',\n'.join(map(case,pub['cases']))+'\n];\nstatic SCALES:&[Case]=&[\n'+',\n'.join(map(case,scale['cases']))+'\n];\n'
(O/'public-table.inc.rs').write_text(text)
print(len(pub['cases']),len(scale['cases']),hashlib.sha256(text.encode()).hexdigest(),len(text))
