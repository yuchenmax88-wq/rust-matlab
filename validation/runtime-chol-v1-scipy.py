#!/usr/bin/env python3
"""Independent installed SciPy synthetic cross-reference, not product benchmark.
Version pinned to observed environment. Uses no external/user data or installs.
Compare mathematical exact reference, not bitwise across different algorithms."""
from pathlib import Path
import argparse,hashlib,json,os
from fractions import Fraction as Q
def run(core,qr,ieee):
    core=Path(core);assert hashlib.sha256(core.read_bytes()).hexdigest()=="92d2809e6b823051fc0c2c41feb80c4db8f2630318a8edb10985f187cae4f750"
    ns={"__name__":"chol_external_math"};exec(compile(core.read_text(),str(core),"exec"),ns);ns["load_refs"](qr,ieee)
    import numpy as np
    import scipy
    from scipy.linalg import cho_factor,cho_solve
    assert np.__version__=="2.3.5" and scipy.__version__=="1.17.0"
    C=ns["Carrier"];value=ns["value"];raww=ns["raww"];hexd=ns["hexd"];rat=ns["rat"];num=ns["num"]
    def ratq(v):return Q(*map(int,v))
    def array(A):return np.frombuffer(raww(A.visible()),dtype="<f8").reshape(A.shape,order="F").copy(order="F")
    cases=[("base-3x3",ns["baseA"](),ns["baseB"](),None)]
    for dims in [(32,2,17031),(128,4,25413),(256,8,40991),(260,2,62011)]:
        a,b,x,_=ns["tridiag_inputs"](*dims);cases.append((f"tridiag-{dims[0]}x{dims[0]}-{dims[1]}rhs",a,b,x))
    p=100000;va=[ns["PZ"],ns["NZ"],num(9),num(-9),num(18),num(-18),num(27),num(-27)];kw=[ns["PZ"],ns["PZ"],num(1),num(-1),num(2),num(-2),num(3),num(-3)]
    a=C.owned("A-breadth-scalar",[[9]]);b=C.raw_owned("B-breadth-100000",(1,p),[va[j%8]for j in range(p)]);cases.append(("scalar-rhs-breadth-100000",a,b,[kw[j%8]for j in range(p)]))
    out=[]
    for label,a,b,known in cases:
        n=a.shape[0];p=b.shape[1];mat=array(a);rhs=array(b)
        # Input exact source carrier bits, not hidden projection.
        assert hexd(mat.tobytes(order="F"))==a.fact(True)["visible_column_major_sha256"]
        assert hexd(rhs.tobytes(order="F"))==b.fact(True)["visible_column_major_sha256"]
        raw_factor,lower=cho_factor(mat,lower=True,check_finite=True,overwrite_a=False);assert lower
        external=cho_solve((raw_factor,lower),rhs,check_finite=True,overwrite_b=False)
        xwords=np.asarray(external,dtype="<f8",order="F").view("<u8").ravel(order="F").tolist()
        Lw=[int(np.float64(raw_factor[i,j]).view(np.uint64))for j in range(n)for i in range(j,n)]
        assert np.isfinite(external).all() and all(ns["finite"](w)for w in Lw)
        truth=None
        if known is None:
            tr,truth=ns["exact_ldl"](a);assert tr["spd"]
        em=ns["math_metrics"](a,b,xwords,truth,known,True)
        # Rigorous strict-DD cond∞ upper bound, or exact tiny identity solve.
        if "condition_inf_upper_bound"in em:cond=ratq(em["condition_inf_upper_bound"])
        else:
            I=C.owned("condition-reference-identity",[[int(i==j)for j in range(n)]for i in range(n)])
            inv=ns["ldl_solve"](truth,I)
            cond=ratq(em["norm_a_inf"])*max(sum(abs(v)for v in row)for row in inv)
        gate=Q(128*n,1<<53)*max(Q(1),cond)
        assert ratq(em["max_scaled_coefficient_error"])<=gate
        # Exact LL^T original-source reconstruction of the rounded external L.
        rows=[{}for _ in range(n)];k0=0
        for j in range(n):
            for i in range(j,n):
                v=value(Lw[k0]);k0+=1
                if v:rows[i][j]=v
        scale=max(abs(value(w))for w in a.visible())
        external_reconstruction=Q(0)
        for j in range(n):
            for i in range(j,n):
                r1,r2=rows[i],rows[j]
                if len(r1)>len(r2):r1,r2=r2,r1
                dot=sum(v*r2.get(k,Q(0))for k,v in r1.items())
                external_reconstruction=max(external_reconstruction,abs(dot-value(a.at(i,j)))/scale)
        assert external_reconstruction<=Q(128*n,1<<53)
        # Independent RNE reference result (not product), compare against same
        # exact mathematical beta. For p100k compare ordinary scalar recipe
        # known output, including actual RNE signed-zero semantics from raw.
        fc,st=ns["factor"](a,True);assert fc["status"]=="computed"
        if p<=64:
            rc=ns["solve"](st,b,truth,False,known);assert rc["status"]=="computed"
            ref_words=[int(w,16)for w in rc["x_column_major"]]
            assert ratq(rc["exact_math"]["max_scaled_coefficient_error"])<=gate
        else:
            rc=ns["solve"](st,b,truth,True,known);assert rc["status"]=="computed"
            # A=9 normalized by9, L=1, each normalized x exactly equals
            # known integer modulo signed zero, checked full raw digest.
            ref_words=list(known);assert hexd(raww(ref_words))==rc["x_sha256"]
            assert ratq(rc["exact_math"]["max_scaled_coefficient_error"])<=gate
        diff=max(abs(value(x)-value(y))/max(Q(1),abs(value(y)))for x,y in zip(xwords,ref_words))
        assert diff<=2*gate
        out.append(dict(label=label,n=n,p=p,A_sha256=hexd(raww(a.visible())),B_sha256=hexd(raww(b.visible())),scipy_X_sha256=hexd(raww(xwords)),scipy_original_lower_sha256=hexd(raww(Lw)),rne_X_sha256=rc["x_sha256"],scipy_exact_math=em,rne_max_scaled_coefficient_error=rc["exact_math"]["max_scaled_coefficient_error"],scipy_normalized_reconstruction_max_abs=rat(external_reconstruction),cond_inf_bound_or_exact=rat(cond),coefficient_gate=rat(gate),relative_cross_algorithm_max_error=rat(diff),cross_algorithm_gate=rat(2*gate)))
    return dict(schema="chol-synthetic-external-reference-v1",status="external synthetic comparison only; product not run",numpy=np.__version__,scipy=scipy.__version__,provider="scipy.linalg.cho_factor(lower=True), scipy.linalg.cho_solve(check_finite=True)",cases=out)
if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("core");p.add_argument("qr");p.add_argument("ieee");a=p.parse_args()
    print(json.dumps(run(a.core,a.qr,a.ieee),sort_keys=True,separators=(",",":")))
