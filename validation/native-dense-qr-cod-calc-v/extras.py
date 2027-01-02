"""Independent extra primary fixtures, wire classification pending freeze."""
from score import *
from cod_fixture_ref import case, augment
def extra_numeric_cases():
 ref=next(x for x in loads()if x['label']=='rank2_secondary_swap')
 a,b,d=matrices(ref)
 # Same path source alias should dedup actual A owner, not rehash bytes
 c=fixture(ref,'Y',cap=2,aliases=True,pair=True)
 c['label']='same_path_source_alias'
 c['inputs'].append(('A2','A.dense',S.dense(a)))
 c['source']=c['source'].replace('qr_cod_factor(A,','qr_cod_factor(A2,').replace('qr_cod_solve(A,','qr_cod_solve(A2,')
 yield c
 # Genuine A itself is RHS, owner shared. Preserve exact rank2 math.
 pf,st=R.factor(a);sf,sec=secondary(st);g,o,rr,t=solve(st,sec,a)
 assert o is not None
 g['exact_model']=minnorm_model(st,t,o)
 # RHS A is exactly represented regardless of rank2, A*P_row=A.
 g=augment(pf,sf,g)
 script=ftext('F')+ctext(cap=2)+stext(B='A')+proj('X','R','P')
 ops=[dict(kind='factor',source='A',shape=a.shape,expected=pf),dict(kind='cod_factor',factor_index=0,cap=2,expected=ref),dict(kind='cod_solve',cod_index=1,factor_index=0,rhs_name='A',shape=a.shape,expected=g)]
 yield S.good('source_as_rhs',script,S.inp(a),'X',(a.shape[1],a.shape[1]),w(g['x_column_major']),ops,1,1)
 # Different authentic ranked F of the same source, same byte digests
 # but separate authorities, each with separate C and real solve.
 x=ref['solves'][0];y=ref['solves'][1]
 src=ftext('F')+ftext('G')+ctext('K',F='F',cap=2)+ctext('L',F='G',cap=2)+stext('P',F='G',K='L',B='B')+proj('X','R','P')+stext('T',F='F',K='K',B='D')+proj('Y','S','T')+'out=X+Y;'
 ops=[dict(kind='factor',source='A',shape=a.shape,expected=pf),dict(kind='factor',source='A',shape=a.shape,expected=pf),dict(kind='cod_factor',factor_index=0,cap=2,expected=ref),dict(kind='cod_factor',factor_index=1,cap=2,expected=ref),dict(kind='cod_solve',cod_index=3,factor_index=1,rhs_name='B',shape=b.shape,expected=x),dict(kind='cod_solve',cod_index=2,factor_index=0,rhs_name='D',shape=d.shape,expected=y)]
 z=[S.R['add'](u,v)for u,v in zip(w(x['x_column_major']),w(y['x_column_major']))]
 yield S.good('two_rank_two_cod_authorities',src,S.inp(a,b,d),'out',(a.shape[1],b.shape[1]),z,ops,2,2,add=len(z))
def pre_errors():
 ref=next(x for x in loads()if x['label']=='rank2_secondary_swap');a,b,d=matrices(ref)
 ins=S.inp(a,b,d)+[('A2','equal.dense',S.dense(a))]
 pre=ftext('F');cod=ctext(cap=2);complete=pre+cod+stext()+proj('out','R','P')
 def bad(label,script,kind,op=None,fc=0,cc=0,sc=0,selected='out',inputs=ins,flags=None):
  return S.bad(label,script,inputs,dict(kind=kind,operation=op,fc=fc,cc=cc,sc=sc),selected=selected,stream=True,flags=flags)
 yield bad('wrong_A_cod_factor_equal_bytes',pre+ctext(A='A2',cap=2)+stext()+proj('out','R','P'),'source','cod_factor',1)
 yield bad('wrong_A_cod_solve_equal_bytes',pre+cod+stext(A='A2')+proj('out','R','P'),'source','cod_solve',1,1)
 yield bad('wrong_F_same_A_equal_digest',pre+ftext('G')+cod+stext(F='G')+proj('out','R','P'),'source','cod_solve',2,1)
 yield bad('wrong_C_same_A_equal_digest',pre+ftext('G')+ctext(F='G',cap=2)+stext(F='F')+proj('out','R','P'),'source','cod_solve',2,1)
 yield bad('wrong_A_after_valid_solve',pre+cod+stext()+proj('X','R','P')+stext('T',A='A2',B='D')+proj('out','S','T'),'source','cod_solve',1,1,1)
 yield bad('cap_smaller_than_rank',pre+ctext(cap=1)+stext()+proj('out','R','P'),'rank_cap','cod_factor',1)
 for label,cap in [('cap_zero_rank2',0),('cap_larger_than_n',5),('cap_negative','-1'),('cap_fraction','1.5'),('cap_dynamic','k')]:
  prefix='k=2;' if cap=='k' else ''
  yield bad(label,prefix+pre+ctext(cap=cap)+stext()+proj('out','R','P'),'cap_pending','cod_factor')
 for tag,src,sel in [('opaque_cod_selected',pre+cod,'K'),('opaque_cod_arithmetic',pre+cod+'out=K+K;','out'),('opaque_cod_index',pre+cod+'out=K(:,1);','out'),('opaque_rank_selected',pre+cod,'F'),('opaque_pair_selected',pre+cod+stext(),'P'),('wrong_factor_kind',pre+ctext(F='A',cap=2)+'out=B;','out'),('wrong_cod_kind',pre+cod+stext(K='F')+proj('out','R','P'),'out'),('mixed_basic_ranked',complete+'T=dense_qr_solve(A,F,B);','out'),('mixed_strict',complete+'J=dense_qr(A);','out'),('mixed_lu',complete+'J=dense_lu(A);','out'),('mixed_chol',complete+'J=dense_chol(A);','out'),('structured_scope','if lt(0,1);'+complete+'else;out=B;end','out')]:
  yield bad(tag,src,'scope',selected=sel)
 yield bad('fast_scope',complete,'scope',flags=['--gemm-profile','ordinary-fast-fma-v1','--gemm-backend','scalar-fma'])
 yield dict(bad('persistent_cod_scope',pre+cod,'scope'),repl=True,stream=False)
if __name__=='__main__':
 print([c['label']for c in extra_numeric_cases()])
 print([c['label']for c in pre_errors()])
