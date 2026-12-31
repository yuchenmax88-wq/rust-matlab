from fractions import Fraction as F
from pathlib import Path
import json
p=Path(__file__).parent
out={}
for G in [F(1,2), F(1)]:
    a=F(3); b=a/(1+2*G); ir=(a-b)/2
    out[f'static_G={G}']={'x':list(map(str,[a,b,-ir])),'F_at_3_0_minus1':['1/2','-3/2','0'],'J_CSC':list(map(str,[F(1,2),-F(1,2),F(1),-F(1,2),F(1,2)+G,F(1)])),'R_power':str((a-b)*ir),'G_power':str(G*b*b),'source_power':str(a*ir)}
# RC G=.5,C1,I2; RL dual G=2,L1,V2 constant, no switching.
G=F(1,2);I=F(2);v0=F(1);v1=(I+v0)/(1+G);v2=(I+(4*v1-v0)/2)/(F(3,2)+G)
for k,v in enumerate([v0,v1,v2]):
    ic=I-G*v
    a={'v_or_i':str(v),'iC_or_vL':str(ic),'source_power':str(I*v),'resistive_power':str(G*v*v),'storage_power':str(v*ic),'stored':str(v*v/2)}
    if k==1:a.update(change=str((v*v-v0*v0)/2),BE_damping=str((v-v0)**2/2))
    if k==2:
        g0=(v1*v1+(2*v1-v0)**2)/4;g1=(v*v+(2*v-v1)**2)/4
        a.update(change=str((v*v-v1*v1)/2),discrete_defect=str(v*ic-(v*v-v1*v1)/2),G_change=str(g1-g0),G_damping=str((v-2*v1+v0)**2/4))
    out[f'rc_rl_{k}']=a
out['mixed_initial']={'x':['2','0','-2','0','1'],'source_power':'4','G_power':'2','L_power':'2','diode_power':'0','controlled_source_absorption':'0','L_storage':'1/2'}
# Non-ground C/L constant G1: genuine old BE and new V/I drive Event,
# both share unchanged G, storage differential1/L2 retained.
for name,x,V,I_b in [('initial',[2,2,-2,2,0],2,0),('BE',[2,1,-3,1,2],2,0),('Event',[3,2,-3,1,2],3,1),('fresh_BE',[4,3,-6,0,6],4,3),('BDF2',[4,3,-10,0,10],4,3)]:
    a,b,iv,ic,il=map(F,x)
    assert iv+ic+il==0 and b-ic-I_b==0
    out['constant_G_event_'+name]={'x':list(map(str,x)),'source_power':str(-a*iv+b*I_b),'G_power':str(b*b),'C_power':str((a-b)*ic),'L_power':str(a*il),'C_stored':str((a-b)**2/2),'L_stored':str(il*il/2)}
# Real ring 100k: even v1, odd v2, each ground passive1S, each adjacent edge .5S, I_even0,I_odd3A. True connected sparse J: diag2, offdiag−1/2.
N=100000
out['scale']={'nodes':N,'devices':3*N,'terms':5*N,'nnz':3*N,'power':str(F(N,2)*3*2),'ground_power':str(F(N,2)*(1+4)),'ring_power':str(F(N,2)),'x_even':1,'x_odd':2,'I_even':0,'I_odd':3}
(p/'reference.json').write_text(json.dumps(out,indent=2)+'\n')
