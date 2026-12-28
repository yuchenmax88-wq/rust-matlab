#!/usr/bin/env python3
"""Independent intended typed-source numerical cases, no candidate access.
Exact decimal (rational) -> RNE binary64, separate product and sum RNE.
Source-profile syntax and diagnostic mapping remain pending root freeze.
"""
from fractions import Fraction
from hashlib import sha256
import math,struct,json,sys
sys.stdout.reconfigure(newline="\n")  # canonical portable fixture bytes
def word(x):return struct.pack('>d',x).hex()
def lit(s):
    z=Fraction(s)
    if not z and s.startswith('-'):return -0.0
    return float(z)
def rn(z):
    try:return float(z)
    except OverflowError:return math.copysign(math.inf, -1.0 if z<0 else 1.0)
def product(a,b):
    z=Fraction(a)*Fraction(b)
    if not z:return -0.0 if math.copysign(1,a)!=math.copysign(1,b) else 0.0
    return rn(z)
def add(a,b):
    z=Fraction(a)+Fraction(b)
    if not z:return -0.0 if a==b==0 and math.copysign(1,a)<0 and math.copysign(1,b)<0 else 0.0
    return rn(z)
def gemm(a,b):
    m,k,n=len(a),len(a[0]),len(b[0]);assert len(b)==k
    out=[[0.0]*n for _ in range(m)]
    for i in range(m):
        for j in range(n):
            y=0.0
            for p in range(k):
                v=product(a[i][p],b[p][j])
                if not math.isfinite(v):raise OverflowError('product')
                y=add(y,v)
                if not math.isfinite(y):raise OverflowError('sum')
            out[i][j]=0.0 if y==0 else y
    return out
def arr(texts):return [[lit(x)for x in row]for row in texts]
def expr(texts):return '['+';'.join(' '.join(row) for row in texts)+']'
def expected(name,a):
    m,n=len(a),len(a[0]);v=[a[i][j]for j in range(n)for i in range(m)]
    return dict(name=name,shape=[m,n],words=[word(x)for x in v],sha256=sha256(b''.join(struct.pack('<d',x)for x in v)).hexdigest())
def case(label,source,name,a,profile='ordinary'):
    return dict(label=label,source=source,result=name,profile=profile,source_sha256=sha256(source.encode('ascii')).hexdigest(),expected=expected(name,a))
def matcase(label,A,B):
    s=f'A={expr(A)};\nB={expr(B)};\nY=gemm_f64(A,B);\n'
    try:return case(label,s,'Y',gemm(arr(A),arr(B)))
    except OverflowError as e:return dict(label=label,source=s,result='Y',profile='ordinary',source_sha256=sha256(s.encode('ascii')).hexdigest(),expected_refusal='nonfinite_'+str(e))
def main():
    a=[['1','2','3'],['4','5','6']]
    f=arr(a)
    cases=[
        case('literal_column_major','A=[1 2 3;4 5 6];\n','A',f),
        case('aliases','A=[1 2 3;4 5 6];\nB=A;\n','B',f),
        case('last_column','A=[1 2 3;4 5 6];\nC=A(:,end);\n','C',[[3.0],[6.0]]),
        case('flatten','A=[1 2 3;4 5 6];\nC=A(:);\n','C',[[1.0],[4.0],[2.0],[5.0],[3.0],[6.0]]),
        case('literal_signed_zero','A=[-0 0;0 -0];\n','A',arr([['-0','0'],['0','-0']])),
        case('minsub_literal','A=[5e-324 -5e-324];\n','A',arr([['5e-324','-5e-324']])),
        matcase('rectangular',a,[['7','8'],['9','10'],['11','12']]),
        matcase('ordinary_rounding_order',[['9007199254740992','1','-9007199254740992']],[['1'],['1'],['1']]),
        matcase('nonfused_discriminator',[['-1','1.0000000000000002']],[['1'],['0.9999999999999998']]),
        matcase('minsub_round_zero',[['5e-324']],[['0.5']]),
        matcase('negative_underflow_canonical_zero',[['-5e-324']],[['0.5']]),
        matcase('product_overflow',[['1.7976931348623157e308']],[['2']]),
        matcase('sum_overflow',[['1.7976931348623157e308','1.7976931348623157e308']],[['1'],['1']]),
        case('view_gemm','A=[1 2 3;4 5 6];\nC=A(:,end);\nZ=gemm_f64(C,[2 -1]);\n','Z',[[6.,-3.],[12.,-6.]]),
        case('cow_immutable_view','A=[1,-0,3;4,5,6];C=A(:,2);D=cow_set_f64(C,2,1,-0);\n','C',[[-0.0],[5.]],'cow'),
        case('cow_detached','A=[1,-0,3;4,5,6];C=A(:,2);D=cow_set_f64(C,2,1,-0);\n','D',[[-0.0],[-0.0]],'cow'),
    ]
    for x in ['1','2','3']:
        s=f'A=[1,2;3,4]; X={x};\nif lt(X,2)\n B=cow_set_f64(A,1,2,-0); C=A(:,1);\nelse\n B=cow_set_f64(A,2,1,-7); C=A(:,2);\nend\nZ=gemm_f64(B,C);\n'
        b=arr([['1','-0'],['3','4']]) if x=='1' else arr([['1','2'],['-7','4']])
        c=[[1.],[3.]] if x=='1' else [[2.],[4.]]
        cases.append(case('branch_x_'+x,s,'Z',gemm(b,c),'branch'))
    s='X=0;\nif lt(X,1)\n Y=gemm_f64([2],[3]);\nelse\n Y=gemm_f64([1.7976931348623157e308],[2]);\nend\n'
    cases.append(case('untaken_overflow',s,'Y',[[6.]],'branch'))
    s=s.replace('X=0','X=2');cases.append(dict(label='taken_overflow',source=s,result='Y',profile='branch',source_sha256=sha256(s.encode()).hexdigest(),expected_refusal='nonfinite_product'))
    dom=dict(scope='independent math and source seeds, CLI profile/diagnostic mapping not yet frozen',cases=cases)
    sys.stdout.write(json.dumps(dom,sort_keys=True,separators=(',',':'))+'\n')
if __name__=='__main__':main()
