"""Independent scalar CSC validity and paid-prefix reference; canonical LF fixtures."""
from hashlib import sha256
from itertools import chain
import struct,sys
MAX=(1<<64)-1
ONE=0x3ff0000000000000; TWO=0x4000000000000000; NEG=0xbff0000000000000
def bad(op,code,paid,index=None,col=None,raw=None,need=None,cap=None):
    return paid,(op,code,index,col,raw,need,cap)
def oracle(rows,cols,ptr,ri,v):
    nnz=len(ri);logical=rows*cols
    if cols==MAX:return bad('Pointer','CountOverflow',0,need=cols+1,cap=MAX)
    if len(ptr)!=cols+1:return bad('Pointer','Length',0,need=cols+1,cap=len(ptr))
    if len(v)!=nnz:return bad('Values','Length',0,need=nnz,cap=len(v))
    if nnz>logical:return bad('Shape','StoredExceedsLogical',0,need=nnz,cap=logical)
    paid=0
    for k,x in enumerate(ptr):
        if k%256==0:paid+=2*min(256,len(ptr)-k)
        code='PointerStart' if k==0 and x else 'PointerRange' if x>nnz else 'PointerOrder' if k and x<ptr[k-1] else 'PointerEnd' if k==cols and x!=nnz else None
        if code:return bad('Pointer',code,paid,k,raw=x)
    for col,(a,b) in enumerate(zip(ptr,ptr[1:])):
        paid+=1
        for k in range(a,b):
            if (k-a)%256==0:paid+=2*min(256,b-k)
            x=ri[k]
            if x>=rows:return bad('RowIndex','RowRange',paid,k,col,x)
            if k>a and ri[k-1]>=x:return bad('RowIndex','RowOrder',paid,k,col,x)
    for k,x in enumerate(v):
        if k%256==0:paid+=2*min(256,len(v)-k)
        if x&0x7ff0000000000000==0x7ff0000000000000:return bad('Values','NonFinite',paid,k,raw=x)
        if x&0x7fffffffffffffff==0:return bad('Values','ExplicitZero',paid,k,raw=x)
    assert paid==2*(cols+1)+cols+4*nnz
    return paid,None
def cases():
    yield (4,3,[0,2,2,5],[0,3,0,1,3],[ONE,NEG,TWO,ONE,NEG])
    yield (0,3,[0,0,0,0],[],[])
    yield (7,0,[0],[],[])
    yield (0,0,[0],[],[])
    yield (MAX,2,[0,1,2],[MAX-1,0],[ONE,TWO])
    yield (1,MAX,[0],[],[])
    yield (3,2,[0,1],[4],[ONE])
    yield (3,2,[0,1,1],[0],[])
    yield (0,2,[0,1,1],[0],[ONE])
    yield (2,2,[1,0,2],[0,1],[ONE,0])
    yield (2,2,[0,3,2],[0,1],[ONE,0])
    yield (3,3,[0,3,2,3],[0,1,2],[ONE,ONE,ONE])
    yield (2,2,[0,1,1],[0,1],[ONE,ONE])
    yield (2,2,[0,2,2],[2,1],[ONE,0])
    yield (2,2,[0,2,2],[1,0],[ONE,0])
    yield (2,2,[0,2,2],[1,1],[ONE,0])
    yield (2,2,[0,1,2],[0,1],[0,ONE])
    yield (2,2,[0,1,2],[0,1],[ONE,1<<63])
    # 3x5 irregular, empty interior columns, nonzero subnormal.
    yield (3,5,[0,1,1,4,5,5],[2,0,1,2,0],[1,ONE,TWO,NEG,ONE])
    # Genuine tridiagonal.
    n=17;ptr=[0];ri=[];v=[]
    for j in range(n):
        for i in range(max(0,j-1),min(n,j+2)):ri.append(i);v.append(TWO if i==j else NEG)
        ptr.append(len(ri))
    yield (n,n,ptr,ri,v)
    # Failure past first chunk in each array.
    yield (1,257,[0]*256+[1,0],[],[])
    yield (257,1,[0,257],list(range(256))+[257],[ONE]*257)
    yield (257,1,[0,257],list(range(257)),[ONE]*256+[0])
def opt(v):return 'None' if v is None else f'Some({v})'
def arr(xs):return '&['+','.join(map(str,xs))+']'
def digest_seq(n):
    h=sha256()
    for i in range(0,n,8192):
        h.update(b''.join(x.to_bytes(8,'little') for x in range(i,min(i+8192,n))))
    return h.hexdigest()
def digest_repeat(raw,n):
    h=sha256();word=raw.to_bytes(8,'little');q,r=divmod(n,8192)
    for _ in range(q):h.update(word*8192)
    h.update(word*r);return h.hexdigest()
def render():
    yield '// Independent CSC contract reference; canonical LF.'
    yield 'const CASES: &[Case] = &['
    for rows,cols,ptr,ri,v in cases():
        paid,e=oracle(rows,cols,ptr,ri,v)
        if e:
            op,code,index,col,raw,need,cap=e
            er=f'Some(CscInputErrorV1{{operand:CscOperandV1::{op},code:CscInputCodeV1::{code},index:{opt(index)},column:{opt(col)},raw_word:{opt(raw)},need:{opt(need)},cap:{opt(cap)}}})'
        else:er='None'
        yield f'Case{{shape:CscShapeV1{{rows:{rows},cols:{cols}}},ptr:{arr(ptr)},rows:{arr(ri)},words:{arr(v)},paid:{paid},err:{er}}},'
    yield '];'
    yield 'const LARGE: &[Large] = &['
    for n in [1000000,10000000]:
        a,b,c=digest_seq(n+1),digest_seq(n),digest_repeat(TWO,n)
        print(n,14*n+5,a,b,c,file=sys.stderr)
        yield f'Large{{n:{n},ptr_sha:"{a}",row_sha:"{b}",value_sha:"{c}"}},'
    yield '];'
if __name__=='__main__':
    cs=list(cases());print(f'cases={len(cs)} ok={sum(oracle(*x)[1] is None for x in cs)}',file=sys.stderr)
    sys.stdout.buffer.write(('\n'.join(render())+'\n').encode('ascii'))
