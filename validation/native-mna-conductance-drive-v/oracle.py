from fractions import Fraction as F
import json
q=lambda x: str(x)
def state(v,g,i,ic,il=0,va=None):
    # RC relative branch orientations; finite algebraic current balance
    assert i==g*v+ic
    return list(map(q,[v,ic,i*v,g*v*v,v*ic,v*v/2]))
def coupled(va,vb,g,i,ic,il):
    assert g*vb-ic-i==0
    iv=-ic-il
    src=-va*iv+i*vb;pr=g*vb*vb;pc=(va-vb)*ic;pl=va*il
    assert src==pr+pc+pl
    return {'x':list(map(q,[va,vb,iv,ic,il])),'power':list(map(q,[src,pr,pc,pl])),'energy':list(map(q,[(va-vb)**2/2,il**2/2]))}
rc=[state(F(1),F(1,4),F(2),F(7,4)),state(F(2),F(1,2),F(2),F(1))]
assert F(2)-F(1)==F(1)
# BE storage and damping: E2-E1 = (4-1)/2; damping=(2-1)^2/2
assert F(4)-F(2)==F(3,2)+F(1,2)
a=[coupled(*map(F,row)) for row in [(2,2,1,0,2,0),(2,1,1,0,1,2),(3,2,F(1,2),-1,2,2),(4,3,F(1,2),F(3,2),0,6),(4,3,F(1,2),F(3,2),0,10)]]
assert F(2)-F(0)==F(2) # old BE inductor
assert F(6)-F(2)==F(4) # restart BE
assert F(3,2)*10-2*6+F(1,2)*2==4 # actual BDF2
assert F(3)-F(2)==F(2)-F(1)==1 # storage continuity at Event
n=50000
left=F(2)*2+F(1);right=F(7,2)*2+F(5,2);diss=F(1,2)*(F(7,2)**2+F(5,2)**2);pc=F(1,4)
assert right==diss+pc
out={'mixed_midpoint':['3','0','2'],'minsub_units_midpoint':'2 (nearest ties-even at exact 3/2)','rc':rc,'rc_be_energy':['4','2','3/2','1/2'],'non_ground':a,'scale':{'nodes':2*n,'components':7*n,'unknowns':3*n,'old_point':['2','1','0'],'event_point':['7/2','5/2','1/4'],'old_power':q(left*n),'event_power':list(map(q,[right*n,diss*n,pc*n])),'stored_energy':q(F(n,2))}}
print(json.dumps(out,indent=2))
