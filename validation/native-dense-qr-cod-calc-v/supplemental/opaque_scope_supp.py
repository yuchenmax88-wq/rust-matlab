#!/usr/bin/env python3
"""Additive independent N7d3b compile-lane scope fixtures.
Run alongside frozen score.py/strict_ref.py, not a replacement."""
from pathlib import Path
import sys
# The published primary V runner and its frozen mathematical refs must
# be supplied explicitly; no product source or candidate output imported.
if len(sys.argv)<4:
    raise SystemExit('usage: opaque_scope_supp.py FROZEN_V_DIR ACTUAL_RUAT NEW_OUT')
frozen=Path(sys.argv.pop(1)).resolve()
sys.path.insert(0,str(frozen))
import score as C
import strict_ref as S
def cases(scale):
    ref=next(x for x in C.loads() if x['label']=='duplicate')
    a,b,*_=C.matrices(ref)
    ins=S.inp(a,b)
    pre=C.ftext('F')+C.ctext(cap=1)+C.stext()
    for label,expr in [('opaque_rank_arithmetic_in_cod','F+F'),('opaque_rank_index_in_cod','F(:,1)'),('opaque_pair_arithmetic_in_cod','P+P'),('opaque_pair_index_in_cod','P(:,1)')]:
        yield S.bad(label,pre+'out='+expr+';',ins,dict(code='R_NATIVE_DENSE_QR_COD_SCOPE'),stream=True)
    # Source-spelled [0-9]+ token, not an expression even if equivalent.
    yield S.bad('cap_parenthesized_expression',C.ftext('F')+C.ctext(cap='(1)')+C.stext()+C.proj('out','R','P'),ins,dict(code='R_NATIVE_DENSE_QR_COD_SCOPE'),stream=True)
    # Control cases ensure new lane-specific spelling does not mutate
    # old ranked scope wire, including pre-existing F/P opaque paths.
    old=C.ftext('F')+S.stext('P','F','B')
    for label,expr in [('old_rank_arithmetic_no_cod','F+F'),('old_pair_index_no_cod','P(:,1)')]:
        yield S.bad(label,old+'out='+expr+';',ins,dict(code='R_NATIVE_DENSE_QR_SCOPE'),stream=True)
def fail(g,c):
    assert g['schema']==3 and g['status']=='error' and g['scope']=='typed-calc-v1',g
    assert g['code']==c['err']['code'] and g['stage']=='compile' and g['kernels_started']==0,g
    assert 'qr_detail'not in g and 'variables'not in g and 'receipt'not in g,g
S.cases=cases
S.fail=fail
if __name__=='__main__':raise SystemExit(S.main())
