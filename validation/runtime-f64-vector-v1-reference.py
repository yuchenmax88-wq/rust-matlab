"""Independent exact finite binary64 product RNE oracle and streaming large hashes."""
from fractions import Fraction
from hashlib import sha256
import random, sys
MASK=(1<<52)-1
SIGN=1<<63
INF=0x7ff0000000000000
def power2(e):
    return Fraction(1<<e) if e>=0 else Fraction(1,1<<-e)
def magnitude(bits):
    e=(bits>>52)&0x7ff
    assert e!=0x7ff
    return Fraction((bits&MASK)+(1<<52 if e else 0))*power2(e-1023-52 if e else -1074)
def rn_integer(x):
    q,r=divmod(x.numerator,x.denominator)
    return q+(2*r>x.denominator or (2*r==x.denominator and q%2==1))
def product(a,b):
    v=magnitude(a)*magnitude(b); sign=(a^b)&SIGN
    if not v:return sign
    e=v.numerator.bit_length()-v.denominator.bit_length()
    if v<power2(e):e-=1
    if e < -1022:
        q=rn_integer(v/power2(-1074))
        return sign|q  # includes min-normal transition
    if e>1023:return sign|INF
    q=rn_integer(v/power2(e-52))
    if q==1<<53:e+=1;q=1<<52
    if e>1023:return sign|INF
    return sign|((e+1023)<<52)|(q-(1<<52))
def cases():
    one=0x3ff0000000000000; half=0x3fe0000000000000; two=0x4000000000000000; maxf=0x7fefffffffffffff
    p=[(0,SIGN),(SIGN,0),(SIGN,SIGN),(SIGN,one),(0,one|SIGN),
       (1,half),(1|SIGN,half),(3,half),(5,half),(2,half),(1,two),
       (0x000fffffffffffff,one+1),(0x0010000000000000,half),
       (0x0010000000000000,one-1),(maxf,one),(maxf,two),(maxf|SIGN,two),
       (maxf,one+1),(maxf,half),(one+1,one+1),(one+1,one-1),
       (0x3ff5555555555555,0x4005555555555555),
       (0x7fe0000000000000,one+0xfffffffffffff)]
    rng=random.Random(183702)
    for _ in range(64):
        a,b=[rng.randrange(1<<64) for _ in range(2)]
        # Exclude nonfinite operands by resetting just exponent if needed.
        if a&INF==INF:a^=1<<52
        if b&INF==INF:b^=1<<52
        p.append((a,b))
    assert len(set(p))==len(p)
    return p
def digest_segments(segments):
    h=sha256()
    for bits,n in segments:
        word=bits.to_bytes(8,'little'); block=word*8192
        q,r=divmod(n,8192)
        for _ in range(q):h.update(block)
        h.update(word*r)
    return h.hexdigest()
def large(n):
    p=n//3; q=n-p-p
    a=0x3ff4000000000000;b=0xc004000000000000
    ascale=product(a,0x3fe0000000000000);bscale=product(b,0x3fe0000000000000)
    return (n,p,7*n-p,25*(n-p)+100*p,
            digest_segments([(a,n)]),digest_segments([(a,p),(b,p),(a,q)]),
            digest_segments([(ascale,p),(bscale,p),(ascale,q)]))
def render():
    yield '// Independently generated exact Fraction/RNE and hashlib streaming references.'
    yield 'const PRODUCTS: &[(u64,u64,u64)] = &['
    for a,b in cases():yield f'    (0x{a:016x},0x{b:016x},0x{product(a,b):016x}),'
    yield '];'
    yield 'const LARGE: &[LargeReference] = &['
    for n,p,w,energy,fill,patch,scale in map(large,(1_000_000,10_000_000)):
        yield f'    LargeReference {{ n:{n}, p:{p}, total_work:{w}, energy_num:{energy}, fill_sha:"{fill}", patch_sha:"{patch}", scale_sha:"{scale}" }},'
    yield '];'
if __name__=='__main__':
    ps=cases(); print(f'products {len(ps)} finite {sum(product(a,b)&INF!=INF for a,b in ps)} overflow {sum(product(a,b)&INF==INF for a,b in ps)}',file=sys.stderr)
    print(*map(large,(1_000_000,10_000_000)),sep='\n',file=sys.stderr)
    sys.stdout.buffer.write(('\n'.join(render())+'\n').encode('ascii'))
