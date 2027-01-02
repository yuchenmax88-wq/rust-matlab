"""New wide CLI identity and compatibility fixtures from independent oracle."""
from score import *
from freeze_rect import case
def migrated_ref():
 a=AType.owned('A',[[1,2,3],[3,2,1]])
 b=Bcols('B',[[1,0],[2,1]])
 ref=case('migrated_previous_underdetermined',a,[b],'full')
 # Exact original A/B from actual old frozen source-free fixture values.
 assert ref['primary']['rank_reason']=='full-row-rank'
 return ref
def extra_numeric_cases():
 ref=migrated_ref()
 c=fixture(ref,'X',stream=True,aliases=False)
 c['source']=c['source'].replace('X=qr_solution(P);','out=qr_solution(P);')
 c['selected']='out';c['label']='migrated_previous_underdetermined'
 # exact old source and carrier hashes; no product output used as reference.
 assert H(c['source'].encode())=='ed110196259c86ede570e97f6843b0b8e2a445227131b7ada333c5cb1715bf94'
 assert {p:H(x)for _,p,x in c['inputs']}=={'A.dense':'a6259b109362d93e71041e4b0155ebc4660407f7c12179c54c2ad6d419e7cb2b','B.dense':'3431e4b4539e95ce2f0cfb04f883a64710d48ac36e80d3c4c47a9b88ebf9fddf'}
 yield c
 ref=next(x for x in loads()if x['label']=='fullrow_2x4_swap');a,b,d=matrices(ref)
 c=fixture(ref,'Y',cap=2,aliases=True,pair=True)
 c['label']='wide_same_path_source_alias'
 c['inputs'].append(('A2','A.dense',S.dense(a)))
 c['source']=c['source'].replace('qr_cod_factor(A,','qr_cod_factor(A2,').replace('qr_cod_solve(A,','qr_cod_solve(A2,')
 yield c
 # Original A as RHS (wide 2x4 produces X4x4), genuine shared input owner.
 pf,st=W.factor(a);sf,sec=second(st);g,o,rr,t=solve(st,sec,a);assert o is not None
 g['exact_model']=exact_model(st,t,o);g=augment(pf,sf,g)
 script=ftext('F')+ctext(cap=2)+stext(B='A')+proj('X','R','P')
 ops=[dict(kind='factor',source='A',shape=a.shape,expected=ref['primary']),dict(kind='cod_factor',factor_index=0,cap=2,expected=ref),dict(kind='cod_solve',cod_index=1,factor_index=0,rhs_name='A',shape=a.shape,expected=g)]
 yield S.good('wide_source_as_rhs',script,S.inp(a),'X',(a.shape[1],a.shape[1]),w(g['x_column_major']),ops,1,1)
 # Two independent authentic same-source/same-digest factors, no sharing
 # ownership merely because the numerical digests coincide.
 x=ref['solves'][0];y=ref['solves'][1]
 src=ftext('F')+ftext('G')+ctext('K',F='F',cap=2)+ctext('L',F='G',cap=2)+stext('P',F='G',K='L',B='B')+proj('X','R','P')+stext('T',F='F',K='K',B='D')+proj('Y','S','T')+'out=X+Y;'
 ops=[dict(kind='factor',source='A',shape=a.shape,expected=ref['primary']),dict(kind='factor',source='A',shape=a.shape,expected=ref['primary']),dict(kind='cod_factor',factor_index=0,cap=2,expected=ref),dict(kind='cod_factor',factor_index=1,cap=2,expected=ref),dict(kind='cod_solve',cod_index=3,factor_index=1,rhs_name='B',shape=b.shape,expected=x),dict(kind='cod_solve',cod_index=2,factor_index=0,rhs_name='D',shape=d.shape,expected=y)]
 z=[S.R['add'](u,v)for u,v in zip(w(x['x_column_major']),w(y['x_column_major']))]
 yield S.good('wide_two_rank_two_cod_authorities',src,S.inp(a,b,d),'out',(a.shape[1],b.shape[1]),z,ops,2,2,add=len(z))
def pre_errors():
 ref=next(x for x in loads()if x['label']=='fullrow_2x4_swap');a,b,d=matrices(ref)
 ins=S.inp(a,b,d)+[('A2','equal.dense',S.dense(a))]
 pre=ftext('F');cod=ctext(cap=2);complete=pre+cod+stext()+proj('out','R','P')
 def bad(label,script,kind,op=None,fc=0,cc=0,sc=0,selected='out',inputs=ins,flags=None,**kw):
  return S.bad(label,script,inputs,dict(kind=kind,operation=op,fc=fc,cc=cc,sc=sc,**kw),selected=selected,stream=True,flags=flags)
 yield bad('wide_wrong_A_cod_factor_equal_bytes',pre+ctext(A='A2',cap=2)+stext()+proj('out','R','P'),'source','cod_factor',1,rank_capacity=2)
 yield bad('wide_wrong_A_cod_solve_equal_bytes',pre+cod+stext(A='A2')+proj('out','R','P'),'source','cod_repin',1,1,rank_capacity=2)
 yield bad('wide_wrong_F_same_A_equal_digest',pre+ftext('G')+cod+stext(F='G')+proj('out','R','P'),'source','cod_repin',2,1,rank_capacity=2)
 yield bad('wide_wrong_C_same_A_equal_digest',pre+ftext('G')+ctext(F='G',cap=2)+stext(F='F')+proj('out','R','P'),'source','cod_repin',2,1,rank_capacity=2)
 yield bad('wide_wrong_A_after_valid_solve',pre+cod+stext()+proj('X','R','P')+stext('T',A='A2',B='D')+proj('out','S','T'),'source','cod_repin',1,1,1,rank_capacity=2)
 for k in (0,1):
  yield bad('wide_cap_rank2_'+str(k),pre+ctext(cap=k)+stext()+proj('out','R','P'),'rank_cap','cod_factor',1,rank_capacity=k,rank=2)
 for k in (3,4):
  src=pre+ctext(cap=k)+stext()+proj('out','R','P')
  yield bad('wide_cap_above_d_'+str(k),src,'compile_shape',span=[src.index('qr_cod_factor'),src.index(';',src.index('qr_cod_factor'))])
 for k,name in [('-1','negative'),('1.0','decimal'),('(1)','group'),('1e0','exponent'),('1+0','expression'),('18446744073709551616','u64_overflow'),('k','dynamic')]:
  prefix='k=2;'if name=='dynamic'else''
  yield bad('wide_cap_literal_'+name,prefix+pre+ctext(cap=k)+stext()+proj('out','R','P'),'scope')
 for tag,src,sel in [('wide_opaque_cod_selected',pre+cod,'K'),('wide_opaque_rank_selected',pre+cod,'F'),('wide_opaque_pair_selected',pre+cod+stext(),'P'),('wide_opaque_cod_arithmetic',pre+cod+'out=K+K;','out'),('wide_opaque_rank_arithmetic',pre+cod+'out=F+F;','out'),('wide_opaque_pair_index',pre+cod+stext()+'out=P(:,1);','out'),('wide_mixed_basic',complete+'T=dense_qr_solve(A,F,B);','out'),('wide_mixed_strict',complete+'J=dense_qr(A);','out'),('wide_mixed_lu',complete+'J=dense_lu(A);','out'),('wide_mixed_chol',complete+'J=dense_chol(A);','out'),('wide_structured', 'if lt(0,1);'+complete+'else;out=B;end','out')]:
  yield bad(tag,src,'scope',selected=sel)
 yield bad('wide_fast_scope',complete,'scope',flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'])
 yield dict(bad('wide_persistent_scope',pre+cod,'scope'),repl=True,stream=False)
 # No-COD strict/basic and plain-ranked wide all keep old factor span.
 for label,src in [('wide_old_strict_shape',S.ftext('F')+S.stext('P','F','B')+proj('out','R','P')),('wide_old_ranked_basic_shape',pre+S.stext('P','F','B')+proj('out','R','P')),('wide_old_ranked_only_shape',pre+'out=B;')]:
  yield bad(label,src,'compile_shape',span=[src.index('dense_qr'),src.index(';')])
 # New valid wide A2x3 formerly refused; deliberately wrong B rows is
 # now a genuine solve-shape refusal rather than the old factor-span one.
 a=AType.owned('A',[[1,2,3],[3,2,1]]);b=Bcols('B',[[1,0,2],[2,1,3]])
 src=ftext('F')+ctext()+stext()+proj('out','R','P')
 yield bad('wide_actual_wrong_rhs_rows',src,'compile_shape',inputs=S.inp(a,b),span=[src.index('qr_cod_solve'),src.index(';',src.index('qr_cod_solve'))])
 yield bad('wide_rhs_zero_cols',src,'compile_shape',inputs=S.inp(a)+[('B','B.array',S.arr((2,0),[]))],span=[src.index('qr_cod_solve'),src.index(';',src.index('qr_cod_solve'))])
 # Actual ordinary numerical refusal retained on wide primary and
 # genuine zero-rank COD, not confused with compile scope or cap refusal.
 a=AType.owned('A',[[bits(MAX),0,0,0],[0,bits(MIN),0,0]])
 b=Bcols('B',[[1,2]])
 e,st=W.factor(a);assert st is None
 er=S.lower(e,'factor');er.update(kind='wide_primary_lower',cc=0,work=quote(2,4)[0])
 yield S.bad('wide_primary_normalization_erasure',ftext('F')+ctext(cap=2)+stext()+proj('out','R','P'),S.inp(a,b),er,stream=True)
 a=AType.owned('A',[[0,0,0,0],[0,0,0,0]])
 b=Bcols('B',[[bits(MAX),bits(MAX)]])
 f,st=W.factor(a)
 import ranked_ref as Old
 er=S.lower(Old.solve(st,b),'solve',1);er.update(kind='wide_cod_lower',cc=1,work=solve_price(2,4,0,1)[0])
 yield S.bad('wide_rank0_residual_overflow',ftext('F')+ctext(cap=0)+stext()+proj('out','R','P'),S.inp(a,b),er,stream=True)
if __name__=='__main__':
 for c in extra_numeric_cases():print(c['label'],c['shape'],c['source'],{p:H(x)for _,p,x in c['inputs']})
 print(len(list(pre_errors())),'preliminary wide errors')
