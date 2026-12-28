"""Independent per-row exact Fraction/RNE CSC matvec, no production imports."""
from fractions import Fraction
from hashlib import sha256
import struct,sys
MASK=(1<<52)-1;SIGN=1<<63;INF=0x7ff0000000000000
def p2(e):return Fraction(1<<e) if e>=0 else Fraction(1,1<<-e)
def decode(w):
    e=(w>>52)&0x7ff; assert e!=0x7ff
    v=Fraction((w&MASK)+(1<<52 if e else 0))*p2(e-1075 if e else -1074)
    return -v if w&SIGN else v
def rn_int(v):
    q,r=divmod(v.numerator,v.denominator)
    return q+(2*r>v.denominator or (2*r==v.denominator and q%2!=0))
def encode(v,zero_sign=0):
    if not v:return zero_sign
    sign=SIGN if v<0 else 0;v=abs(v)
    e=v.numerator.bit_length()-v.denominator.bit_length()
    if v<p2(e):e-=1
    if e < -1022:return sign|rn_int(v/p2(-1074))
    if e>1023:return sign|INF
    q=rn_int(v/p2(e-52))
    if q==1<<53:e+=1;q=1<<52
    return sign|INF if e>1023 else sign|((e+1023)<<52)|(q-(1<<52))
def mul(a,b):return encode(decode(a)*decode(b),(a^b)&SIGN)
def add(a,b):return encode(decode(a)+decode(b),SIGN if a==b==SIGN else 0)
def bits(x):return struct.unpack('<Q',struct.pack('<d',x))[0]
def oracle(m,n,ptr,ri,v,x):
    # Group by output row; fold its independent contribution list in original
    # column order. First global slot of any row's failure is execution first.
    by_row=[[] for _ in range(m)]
    for col in range(n):
        for k in range(ptr[col],ptr[col+1]):by_row[ri[k]].append((col,k,v[k],x[col]))
    out=[];errors=[]
    for row,terms in enumerate(by_row):
        accum=0
        for col,k,a,b in terms:
            p=mul(a,b)
            if p&INF==INF:
                errors.append((k,row,col,'Product',p));break
            z=add(accum,p)
            if z&INF==INF:
                errors.append((k,row,col,'Add',z));break
            accum=z
        out.append(accum)
    if errors:
        k,row,col,op,raw=min(errors)
        a,b=ptr[col:col+2]
        upto=min(b-a,((k-a)//256+1)*256)
        paid=m+2*(col+1)+8*(a+upto)
        return paid,[],(op,row,col,k,raw)
    return m+2*n+8*len(ri),out,None
def case(m,n,p,r,v,x):return m,n,p,r,[bits(i) for i in v],[bits(i) for i in x]
def cases():
    yield case(4,3,[0,2,2,5],[0,3,0,1,3],[1.,-1.,2.,1.,-1.],[1.25,-2.5,0.5])
    yield case(0,3,[0,0,0,0],[],[],[-0.,1.,2.])
    yield case(4,0,[0],[],[],[])
    yield case(0,0,[0],[],[],[])
    yield case(2,3,[0,0,0,0],[],[],[1.,2.,3.])
    yield case(1,3,[0,1,2,3],[0,0,0],[2.**53,1.,-2.**53],[1.,1.,1.])
    yield case(1,3,[0,1,2,3],[0,0,0],[2.**53,-2.**53,1.],[1.,1.,1.])
    # Separate multiply then add, FMA would retain low cancellation bits.
    yield case(1,2,[0,1,2],[0,0],[-1.,1.+2.**-27],[1.,1.-2.**-27])
    # Finite signed zeros and subnormal rounding.
    yield case(4,2,[0,2,4],[0,1,2,3],[5e-324,-5e-324,-2.,2.],[0.5,-0.])
    yield case(2,3,[0,1,2,3],[0,1,0],[1.,-2.,3.],[-0.,0.,-0.])
    mx=float.fromhex('0x1.fffffffffffffp+1023')
    yield case(1,1,[0,1],[0],[mx],[2.])
    yield case(1,1,[0,1],[0],[-mx],[2.])
    yield case(1,2,[0,1,2],[0,0],[mx,mx],[1.,1.])
    yield case(1,2,[0,1,2],[0,0],[-mx,-mx],[1.,1.])
    # Failure on second genuine slot chunk.
    yield case(513,1,[0,513],list(range(513)),[1.]*257+[mx]+[1.]*255,[2.])
    # First column done; add overflow in second-column second chunk.
    yield case(513,2,[0,513,1026],list(range(513))*2,[1.]*257+[mx]+[1.]*255+[1.]*257+[mx]+[1.]*255,[1.,1.])
    # Final global slot product overflow.
    yield case(3,3,[0,1,2,3],[0,1,2],[1.,2.,mx],[1.,1.,2.])
    for width in (1,4):
        n=31;ptr=[0];ri=[];v=[]
        for j in range(n):
            for i in range(max(0,j-width),min(n,j+width+1)):ri.append(i);v.append(4. if i==j else -0.125)
            ptr.append(len(ri))
        yield case(n,n,ptr,ri,v,[float(i%5-2) for i in range(n)])
    yield case(5,4,[0,3,3,5,6],[0,2,4,1,3,4],[1.5,-2.5,0.125,-1.,4.,2.],[3.,-2.,1.,-0.5])
def arr(xs):return '&['+','.join(map(str,xs))+']'
def render():
    yield '// Independent per-row Fraction/RNE reference, canonical LF.'
    yield 'const CASES: &[Case] = &['
    for m,n,p,r,v,x in cases():
        paid,out,err=oracle(m,n,p,r,v,x)
        er='None' if err is None else f'Some(Failure{{op:SpmvArithmeticOpV1::{err[0]},row:{err[1]},column:{err[2]},slot:{err[3]},raw:{err[4]}}})'
        yield f'Case{{m:{m},n:{n},ptr:{arr(p)},rows:{arr(r)},words:{arr(v)},x:{arr(x)},paid:{paid},out:{arr(out)},err:{er}}},'
    yield '];'
    yield 'const LARGE: &[Large]=&['
    for n in (1000000,10000000):
        p=n//3;h=sha256()
        for v,k in ((2.5,p),(-5.,p),(2.5,n-2*p)):
            w=struct.pack('<d',v);q,r=divmod(k,8192)
            for _ in range(q):h.update(w*8192)
            h.update(w*r)
        yield f'Large{{n:{n},p:{p},total_work:{28*n-p+5},energy_num:{25*(n-p)+100*p},sha:"{h.hexdigest()}"}} ,'
    yield '];'
if __name__=='__main__':
    cs=list(cases());print(f'cases={len(cs)} finite={sum(oracle(*x)[2] is None for x in cs)} failures={sum(oracle(*x)[2] is not None for x in cs)}',file=sys.stderr)
    sys.stdout.buffer.write(('\n'.join(render())+'\n').encode('ascii'))
