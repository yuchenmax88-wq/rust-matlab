"""Independent metadata-only 01b draft quote arithmetic. Not product execution."""
def quote(n,m,f,u,S=None,P=None):
    h=(m-n)//2;d=f-n
    assert n>0 and n<=100000 and n<=m<=300000 and n<=f<=300000 and (m-n)%2==0
    assert 0<=u<=d*(d+1)//2
    S=8*(n+1+2*m)if S is None else S
    P=4*(3*n+3+m+3*f)if P is None else P
    B=S+P+8*f+12*n
    bs=76+8*m;bf=140+8*f;blocks=(bs+9+63)//64+(bf+9+63)//64
    H=76+140+bs+bf+64*blocks+2*f
    fixed=2048+4*(n+1)+8*m+4*n+8*m+12*h+H+192+2*f+4*n+4*n+8*f+5*m+12*(h+n)+8*d+12*u+8*f+12*n+6*d+128
    lo=4*h;hi=4*h*n.bit_length();upper=fixed+hi
    return dict(n=n,m=m,f=f,u=u,S=S,P=P,B=B,payload=B+8192,retained=S+P+8*f,
        fixed_nonpoll=fixed,mirror_compare_min=h,mirror_compare_max=h*n.bit_length(),floor=fixed+lo+14,
        upper=upper+14+(upper-2048)//129,hash=H,h=h,d=d)
if __name__=="__main__":
    for n in (1,100000):print("diag",quote(n,n,n,0))
    for n in (32,512,774):
        m=3*n-2
        print("center",quote(n,m,n*(n+1)//2,(n-1)*n*(n+1)//6))
        print("leaf",quote(n,m,2*n-1,n-1))
