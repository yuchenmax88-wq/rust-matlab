"""Literal adapter for independently frozen 01c R1 + approved affine amendment."""
import hashlib,json,sys,pathlib
root=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2])
small=root/'nv-sparse-01c-public-resource-small.json';large=root/'nv-sparse-01c-public-resource-large.json'
assert hashlib.sha256(small.read_bytes()).hexdigest()=='3ca3849e93c6de08c6f3a7b3976b22c3bc343aed29ae8d6a354db176c94bd0c6'
assert hashlib.sha256(large.read_bytes()).hexdigest()=='3532a4a94cec3b6b975bbaaae16209f55313dd4f4229a03a596f2d29519b5c7a'
groups='OpenMetadata Poll PhysicalRhsWord AllocateOutput NormalizeWord ForwardRowSetup ForwardTerm ForwardCell BackwardRowSetup BackwardTerm BackwardCell AdoptMetadata AdoptWord AdoptBuild FinalMetadata'.split()
coord_fields='rhs physical_word original_row permuted_row prior_row term_slot csc_slot output_word'.split()
def arr(a):return '['+','.join(str(v)for v in a)+']'
def opt(x):return 'None'if x is None else f'Some({x})'
def en(e,x):return 'None'if x is None else f'Some({e}::{x})'
def optstr(x):return 'None'if x is None else 'Some('+json.dumps(x)+')'
def coords(x):return 'Co{'+','.join(k+':'+opt(x.get(k))for k in coord_fields)+'}'
def state(x):
 c=x['counts'];g=x['groups']
 main=[x[k]for k in ('work','polls','factor_owner','rhs_owner','current_resident','peak_resident','reserve_requests','successful_reserves','output_capacity')]+[c.get(k,0)for k in ('physical_completed','normalization_attempts','normalization_completed','output_initialized','columns_completed','adoption_attempts','adoption_completed','adopt_build_completed')]
 def direction(d):return arr([c.get(d+'_'+k,0)for k in ('row_setup_completed','product_attempts','product_completed','add_attempts','add_completed','terms_completed','subtract_attempts','subtract_completed','divide_attempts','divide_completed','stores','rows_completed')])
 return 'ExpectedState{main:'+arr(main)+',forward:'+direction('f')+',backward:'+direction('b')+',groups:'+arr([g.get(k,0)for k in groups])+',requested:'+opt(x['requested_capacity'])+',actual:'+opt(x['actual_capacity'])+',scale:'+opt(x['scale_bits'])+'}'
def event(e):
 k=e['kind'];kind='K::'+k
 if k=='Meter':kind='K::Meter(G::'+e['meter']+')'
 if k=='BeforeAlloc':kind='K::BeforeAlloc(A::Output)'
 return 'LltSolveEventV1{phase:P::'+e['phase']+',kind:'+kind+',coords:'+coords(e['coords'])+'}'
def fixture(name,v):
 q=v['quote'];i=v['input'];caps=v.get('caps',(8388608,40000000,16777216))
 fields=('n','p','F','d','Q','H','factor_owner','rhs_owner','output_bytes','retained_output','metadata','resident','payload','response_bytes','nonpoll','explicit_polls','meter_upper','work_floor','work_upper')
 qq='ExpectedQuote{main:'+arr([q[k]for k in fields])+',tariff:'+arr([q['group_work'].get(k,0)for k in groups])+',order:SparseOrderKindV1::'+i['order_kind']+'}'
 # input source matrix words in row-major; actual canonical CSC construction independent.
 matrix=[x for row in i.get('source_matrix_words') or[]for x in row]
 diag=i.get('source_diagonal_words')or[]
 order=i['order']if isinstance(i['order'],list)else[]
 src='Input{matrix:&'+arr(matrix)+',diagonal:&'+arr(diag)+',uniform:'+opt(i['source_diagonal_uniform'])+',order:&'+arr(order)+',rotate:'+str(i['order']=='rotate').lower()+',rhs:&'+arr(i['rhs_words']or[])+',offset:'+str(i['offset'])+',strides:'+arr(i['strides'])+'}'
 o=v['outcome'];err='None';res='None'
 if o=='SUCCESS':
  res='Some(ExpectedResult{digest:'+arr(bytes.fromhex(v['output_digest']))+',words:&'+arr(v['output_words']or[])+'})'
 else:
  err='Some(ExpectedError{reason:'+json.dumps(o['reason'])+',phase:P::'+o['phase']+',coords:'+coords(o['coords'])+',group:'+en('G',o['group'])+',resource:'+en('Res',o.get('resource'))+',need:'+opt(o.get('need'))+',cap:'+opt(o.get('cap'))+',delta:'+opt(o.get('requested_delta'))+',op:'+optstr(o.get('operation'))+',raw:'+opt(o.get('raw_word'))+',original:'+opt(o.get('original_raw_word'))+'})'
 cut=',\n'.join('ExpectedCut{event:'+event(c['event'])+',state:'+state(c['state'])+'}'for c in v['cuts'])
 return 'ExpectedFixture{name:'+json.dumps(name)+',quote:'+qq+',caps:'+arr(caps)+',input:'+src+',result:'+res+',error:'+err+',final_state:'+state(v['final'])+',cuts:&[\n'+cut+'\n]}'
s='// Independent frozen public literal conversion (no E arithmetic).\n'
for title,path in [('SMALL',small),('LARGE',large)]:
 s+='const '+title+':&[ExpectedFixture]=&[\n'+',\n'.join(fixture(k,v)for k,v in json.load(open(path)).items()if k!='affine-hidden-nonfinite-guard')+'\n];\n'
out.write_text(s)
