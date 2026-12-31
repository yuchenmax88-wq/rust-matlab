"""Source-free exact discrete BE controller scenario.
Illustrative dyadic h/2 reject, grow2 on worst<=1/4; final contract may differ.
No product import or continuum accuracy claim."""
from fractions import Fraction as F
import json
from pathlib import Path
def v(t):return 1+4*t if t<=1 else 5+(t-1)/4
def trial(t,i,h):
 m=t+h/2;end=t+h
 co=i+h*v(end);mid=i+h/2*v(m);fine=mid+h/2*v(end)
 x=lambda t,i:[v(t),-v(t)-i,i]
 coarse,half,last=x(end,co),x(m,mid),x(end,fine)
 err=[abs(a-b) for a,b in zip(coarse,last)]
 return {'from':t,'h':h,'mid':m,'target':end,'coarse':coarse,'half':half,'fine':last,'diff':err,'worst_ratio':max(err[0]/F(1,8),err[1]/F(1,2),err[2]/F(1,2))}
def simulation():
 t=F(0);i=F(1);h=F(1);end=F(3)
 rows=[];lineage=2;prior=1
 while t<end:
  target=min(t+h,end)
  q=trial(t,i,target-t);accepted=q['worst_ratio']<=1
  q.update(accepted=accepted,coarse_lineage=lineage,mid_lineage=lineage+1,fine_lineage=lineage+2,coarse_parent=prior,mid_parent=prior,fine_parent=lineage+1)
  rows.append(q);lineage+=3
  if accepted:
   t=target;i=q['fine'][-1];prior=q['fine_lineage']
   if q['worst_ratio']<=F(1,4):h=min(F(1),q['h']*2)
   else:h=q['h']
  else:h=q['h']/2
 assert [q['accepted'] for q in rows]==[False,True,True,True,True,True]
 assert [q['target'] for q in rows]==[F(1),F(1,2),F(1),F(3,2),F(5,2),F(3)]
 return rows
if __name__=='__main__':
 rows=simulation();out=Path(__file__).with_name('reference.json');out.write_text(json.dumps(rows,default=str,indent=2)+'\n')
 for q in rows:print('accept' if q['accepted'] else 'reject',q['from'],q['target'],q['diff'],q['worst_ratio'],q['fine'])
