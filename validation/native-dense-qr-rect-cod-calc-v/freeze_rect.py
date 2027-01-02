"""Frozen rectangular numerical/reference cases, exact independent quotes."""
from wide_cod import *
import struct
K=S.C
ONE=S.ONE
def Hprice(b):return b+64*((b+72)//64)
def quote(m,n):
 d=min(m,n);hs=[m-k for k in range(d)];ws=[n-k for k in range(d)]
 q=sum(ws);v=sum(h*w for h,w in zip(hs,ws));t=sum(h-1 for h in hs);u=sum(w-1 for w in ws);D=sum((h-1)*(w-1)for h,w in zip(hs,ws))
 cch=sum(w*K(h)for h,w in zip(hs,ws));ct=sum(K(h-1)for h in hs);sch=sum((w-1)*K(h)for h,w in zip(hs,ws));L=m*n;swap=min(d,n-1)
 poll=8+K(L)+3*n*K(m)+3*K(n)+2*cch+swap*K(m)+2*d+2*ct+2*sch+K(n)
 work=L+2*L+5*L+16*L+8*v+4*q+3*q+n+3*(m+1)*swap+2*t+5*t+20*d+6*u+9*D+Hprice(35+8*L)+Hprice(125+8*L+16*n)+1536+64*n+64+n+poll
 if m>=n:
  ow,op=S.fp(m,n)
  old=ow-Hprice(84+8*L+16*n)+Hprice(125+8*L+16*n)+n+K(n)+64
  assert (work,poll)==(old,op+K(n))
 return work,poll
def primary_polls(m,n,f):
 r=f['numerical_rank'];poll=8+K(m*n)+3*n*K(m)+3*K(n)+K(n-r)
 for t in f['pivot_trace']:
  k=t['k'];poll+=((n-k)+sum(int(w,16)&((1<<63)-1)!=0 for w in t['norms']))*K(m-k)+1
  if not t['accepted']:break
  poll+=1+K(m-k-1)+(K(m)if t['selected_position']!=k else 0)
  if int(t['tau'],16)&((1<<63)-1):poll+=K(m-k-1)+2*(n-k-1)*K(m-k)
 assert poll<=quote(m,n)[1]
 return poll
def secondary_meta(pf,sf,T,packed):
 m,n=pf['shape'];r=pf['numerical_rank'];nr=n*r;mn=m*n
 if not r:return dict(work=64,polls=1,stored=0,implicit=0)
 h=b'NV-A04-QR-COD-T-v1\0'+S.U(m)+S.U(n)+S.U(r)+bytes.fromhex(pf['source_digest'])+bytes.fromhex(pf['factor_digest']);assert len(h)==107
 sd=hashlib.sha256(h+T).digest()
 h2=b'NV-A04-QR-CP-Ord-v1\0'+S.U(n)+S.U(r)+S.U(int(sf['scale'],16))+S.U(int(sf['rank_threshold'],16))+sd;assert len(h2)==84
 fd=hashlib.sha256(h2+S.raww(sf['permutation'])+S.raww(int(w,16)for w in sf['tau'])+packed).hexdigest()
 oldwork,oldpoll=S.fp(n,r)
 work=oldwork+mn-nr+K(mn)-K(nr)-Hprice(35+8*nr)+Hprice(107+8*nr)+64
 poll=S.factor_polls(n,r,sf)+K(mn)-K(nr)
 return dict(source_digest=sd.hex(),factor_digest=fd,source_bytes=107+8*nr,factor_bytes=84+8*nr+16*r,work=work,polls=poll,quote_polls=oldpoll+K(mn)-K(nr),stored=2*nr-r*(r-1),implicit=r*(r-1))
def solve_price(m,n,r,p):
 u=r*(r-1)//2;t=lambda d:r*(d-r)+u;j=lambda d:sum(K(i)for i in range(d-r+1,d+1))
 poll=8+K(m*p)+p*(K(m)+r+2*j(m)+2*K(m-r)+1+K(n)+K(r)+r+sum(K(i)for i in range(1,r))+r+2*j(n)+(2*K(n)if r else 0))
 work=m*p+5*m*p+8*m*p+r*p+p*(6*r+9*t(m))+p*(8*(m-r)+4)+5*p+n*p+8*r*p+4*u*p+5*r*p+r*p+p*(6*r+9*t(n))+(7*n*p if r else 0)+n*p+p+1536+64*n+64+poll
 return work,poll
def augment(pf,sf,g):
 m,n=pf['shape'];r=pf['numerical_rank'];p=len(g['residual_norm']);z=g['residual_norm'];tau=pf['tau'];t2=sf['tau']if sf else []
 nz=lambda w:int(w,16)&((1<<63)-1)!=0
 polls=8+K(m*p)
 for j in range(p):
  polls+=K(m)+r+sum(2*K(m-i)for i in range(r)if nz(tau[i]))+K(m-r)+(K(m-r)if nz(z[j])else 0)+1+K(n)+K(r)+r+sum(K(i)for i in range(1,r))+r+sum(2*K(n-i)for i in range(r)if nz(t2[i]))+(2*K(n)if r else 0)
 work,pq=solve_price(m,n,r,p);assert polls<=pq
 g.update(work=work,polls=polls,quote_polls=pq,cod_counts=dict(gather_words=r*p,gather_normalize_attempts=r*p,gather_normalized_words=r*p,forward_product_attempts=r*(r-1)//2*p,forward_add_attempts=r*(r-1)//2*p,forward_numerator_attempts=r*p,forward_divide_attempts=r*p,forward_rows_completed=r*p,secondary_decisions=r*p,secondary_applications=sum(nz(w)for w in t2)*p,secondary_identity_skips=sum(not nz(w)for w in t2)*p,copy_words=n*p if r else 0,cod_scatter_words=n*p if r else 0))
 return g
def case(label,A,bs,mode=None):
 f,st=W.factor(A);assert st
 sf,sec=second(st);m,n=A.shape;r=st[-1]
 e=secondary_meta(f,sf,S.raww(sec[0].visible())if r else b'',S.raww(w for col in sec[2]for w in col)if r else b'')
 f.update(work=quote(m,n)[0],quote_polls=quote(m,n)[1],polls=primary_polls(m,n,f),packed=R['raw_list']([w for col in st[2]for w in col]))
 sols=[]
 for B in bs:
  g,o,rr,t=solve(st,sec,B);assert o is not None,g
  g['exact_model']=exact_model(st,t,o)
  if mode=='full':
   g['original_exact']=exact_fullrow(A,B,o,rr);assert all(x==PZ for x in rr)
  elif mode=='threshold':
   assert rr==[num(1)] and g['x_column_major'][:3]==[bits(ONE),bits(ONE),bits(PZ)]
   g['original_exact_fit_rss']=['0','1'];g['model_rss']=['1','1']
  elif mode=='dependent':
   # rows 0/1 independent and row2=2*row0; exact minnorm from projection.
   a=[[value(A.at(i,k))for k in range(n)]for i in range(2)]
   bb=[[value(B.at(i,j))for j in range(B.shape[1])]for i in range(3)]
   rhs=[[(bb[0][j]+2*bb[2][j])/5 for j in range(B.shape[1])],bb[1]]
   G=[[sum(a[i][k]*a[l][k]for k in range(n))for l in range(2)]for i in range(2)]
   lam=R['gauss_exact'](G,rhs)
   ideal=[[sum(a[i][k]*lam[i][j]for i in range(2))for k in range(n)]for j in range(B.shape[1])]
   assert all(value(A.at(2,k))==2*a[0][k] for k in range(n))
   q=[[value(o[j*n+k])for k in range(n)]for j in range(B.shape[1])]
   orig=[]
   for j in range(B.shape[1]):
    error=max(abs(q[j][k]-ideal[j][k])for k in range(n));assert error<=Q(1,1<<40)
    res0=[bb[i][j]-sum(value(A.at(i,k))*ideal[j][k]for k in range(n))for i in range(3)]
    res=[bb[i][j]-sum(value(A.at(i,k))*q[j][k]for k in range(n))for i in range(3)]
    assert all(sum(value(A.at(i,k))*res0[i]for i in range(3))==0 for k in range(n))
    rss0=sum(v*v for v in res0);rss=sum(v*v for v in res)
    assert rss-rss0==sum((u-v)**2 for u,v in zip(res,res0))>=0
    den=sum(bb[i][j]**2 for i in range(3))+rss
    assert abs(value(rr[j])**2-rss)<=den*Q(512*max(m,n),1<<53)
    orig.append(dict(exact_rss=R['rat'](rss0),objective_excess=R['rat'](rss-rss0),max_abs_error=R['rat'](error)))
   g['original_exact']=orig
   g['original_exact_minimum']=[[R['rat'](v)for v in x]for x in ideal]
  sols.append(augment(f,sf,g))
 return dict(label=label,primary=f,secondary=sf,secondary_exact=e,solves=sols,inputs=[P.rawlist(A.visible())]+[P.rawlist(B.visible())for B in bs])
def small():
 yield case('row_1x4',AType.owned('A',[[2,-1,2,4]]),[Bcols('B',[[3],[-2]]),Bcols('C',[[1],[0]])],'full')
 q=case('fullrow_2x4_swap',AType.owned('A',[[-5,5,2,4],[1,-1,5,0]]),[Bcols('B',[[2,3],[-1,4]]),Bcols('C',[[0,1],[4,-3]])],'full')
 assert q['primary']['permutation']==[2,1,0,3]and q['secondary']['permutation']==[1,0];yield q
 yield case('wide_3x5_exact_dependent',AType.owned('A',[[1,0,2,-1,3],[0,1,2,2,-1],[2,0,4,-2,6]]),[Bcols('B',[[1,2,3],[0,-1,0]])],'dependent')
 t=Q(5,1<<48);a=AType.owned('A',[[1,0,0,0,0],[0,1,0,0,0],[0,0,t,0,0]])
 yield case('wide_threshold_equal',a,[Bcols('B',[[1,1,1]])],'threshold')
 a=AType.raw_owned('A',(3,5),[ONE,PZ,PZ,PZ,ONE,PZ,PZ,PZ,num(t)+1]+[PZ]*6)
 yield case('wide_threshold_nextup',a,[Bcols('B',[[1,1,value(num(t)+1)]])],'full')
 a=AType.raw_owned('A',(2,5),[PZ,NZ]*5)
 yield case('wide_rank0_signed_zero',a,[Bcols('B',[[3,4],[0,-2]])])
 # Real >256 rank padding; last nonzero pivot swap in 1×257.
 a=AType.raw_owned('A',(1,257),tuple(num(3)if i==256 else num((-1)**i)for i in range(257)))
 yield case('wide_1x257_pad',a,[Bcols('B',[[1],[-3]])],'full')
 # Known old tall direct exact guard.
 yield case('old_tall_duplicate',AType.owned('A',[[1,1],[0,0]]),[Bcols('B',[[1,0],[2,1]])])
 q=case('old_tall_fullcolumn',AType.owned('A',[[4,0],[0,2],[0,0]]),[Bcols('B',[[4,2,3],[8,-2,-4]])])
 assert q['primary']['rank_reason']=='full-column-rank' and q['solves'][0]['x_column_major']==P.rawlist([ONE,ONE,num(2),num(-1)]) and q['solves'][0]['residual_norm']==P.rawlist([num(3),num(4)])
 yield q
if __name__=='__main__':
 cases=list(small())
 for c in cases:print(c['label'],c['primary']['rank_reason'],c['primary']['numerical_rank'],c['primary']['work'],c['primary']['polls'],[(g['work'],g['polls'])for g in c['solves']],flush=True)
 Path(__file__).with_name('small-reference.json').write_text(json.dumps(cases,sort_keys=True,separators=(',',':'))+'\n')
def compact_pattern(raw,parts):
 ws=list(struct.unpack('<'+'Q'*(len(raw)//8),raw));assert len(ws)%parts==0
 n=len(ws)//parts;out=[]
 for k in range(parts):
  x=ws[k*n:(k+1)*n]
  hit=None
  for i in range(32):
   for period in (1,2,3,4,6,8,12,16,24):
    if all(x[j]==x[i+(j-i)%period] for j in range(i,n)):
     hit=dict(n=n,prefix=P.rawlist(x[:i]),period=P.rawlist(x[i:i+period]));break
   if hit:break
  assert hit,('no bounded compact exact pattern',k)
  out.append(hit)
 return out
def scale_final():
 path=Path(__file__).parent
 data=json.loads((path/'scale-preliminary.json').read_text())
 f=data['primary'];sf=data['secondary'];m,n=f['shape'];r=f['numerical_rank'];assert (m,n,r)==(3,100000,2)
 f['tau']=f['tau_samples'][:r]+[bits(PZ)]*(n-r);assert H(S.raww(int(w,16)for w in f['tau']))==f['tau_sha256']
 assert H(S.raww(range(n)))==f['permutation_sha256'];f['permutation_identity']=True
 c=f['counts'];pv=c['candidate_norms']+(c['norm_calls']-c['norm_zero_returns']);events=r+1
 actual=8+K(m*n)+3*n*K(m)+3*K(n)+K(n-r)+pv+events+2*r+c.get('permutation_swaps',0)+c['nontrivial_reflectors']+2*c['reflector_applications']
 f.update(work=quote(m,n)[0],quote_polls=quote(m,n)[1],polls=actual)
 assert actual<=f['quote_polls']
 ppacked=(path/'primary-packed.raw').read_bytes();assert H(ppacked)==f['packed_sha256'];f['packed_pattern']=compact_pattern(ppacked,1)
 T=(path/'secondary-T.raw').read_bytes();packed=(path/'secondary-packed.raw').read_bytes();assert H(packed)==sf['packed_column_major_sha256'];sf['packed_pattern']=compact_pattern(packed,r)
 e=secondary_meta(f,sf,T,packed)
 data['secondary_exact']=e
 for i,b in enumerate(('B','D')):
  g=data['solves'][i];raw=(path/f'scale-{b}.x.raw').read_bytes();assert H(raw)==g['x_sha256']
  g['x_pattern']=compact_pattern(raw,2);augment(f,sf,g)
 f['tau_pattern']=[dict(n=n,prefix=f['tau'][:r],period=[bits(PZ)])];del f['tau']
 data['label']='wide_true_3x100000'
 data['input_patterns']=[P.rawlist([num(x)for u,v in ((1,1),(1,-1),(-1,1),(-1,-1))for x in (u,2*v,4*u)]),P.rawlist([num(x)for x in (1,2,4,0,1,1)]),P.rawlist([num(x)for x in (3,-4,0,-2,1,-8)])]
 print('scale primary',f['factor_digest'],f['work'],f['polls'],f['quote_polls'],'secondary',e,flush=True)
 for g in data['solves']:print('scale solve',g['work'],g['polls'],g['x_sha256'],g['residual_norm'],flush=True)
 (path/'scale-final.json').write_text(json.dumps(data,sort_keys=True,separators=(',',':'))+'\n')
