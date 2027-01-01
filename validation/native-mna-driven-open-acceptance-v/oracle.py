"""Independent exact Fraction reference for open-aware actual accepted-state cases.
No product code or solver output."""
from fractions import Fraction as F
from pathlib import Path
import json
P=Path(__file__).parent
g=F(3,2);c=F(1);h=F(2)
v0=F(1);v1=v0/(1+g*h/c);v2=(2*v1-v0/2)/(F(3,2)+g*h/c)
assert [v0,v1,v2]==[1,F(1,4),0]
energy=lambda v:c*v*v/2
G=lambda a,b:c*(a*a+(2*a-b)**2)/4
methods=['Initial','BackwardEuler','Bdf2']
rows=[]
for i,v in enumerate([v0,v1,v2]):
    effective_g=g+F(1,2) if i==0 else g
    j=-effective_g*v
    d={'method':methods[i],'time':2*i,'v':str(v),'i_c':str(j),'P_R':str(effective_g*v*v),'P_C':str(v*j),'E_C':str(energy(v))}
    if i==1:
        d.update(work_R=str(h*g*v*v),delta_E=str(energy(v)-energy(v0)),be_damping=str(c*(v-v0)**2/2))
        assert F(d['work_R'])+F(d['delta_E'])+F(d['be_damping'])==0
    if i==2:
        d.update(work_R='0',delta_E=str(energy(v)-energy(v1)),defect=str(h*v*j-(energy(v)-energy(v1))),g_change=str(G(v,v1)-G(v1,v0)),g_dissipation=str(c*(v-2*v1+v0)**2/4))
        assert F(d['delta_E'])+F(d['defect'])==0 and F(d['g_change'])+F(d['g_dissipation'])==0
    rows.append(d)
def det(a):
    m=[list(map(F,r))for r in a];d=F(1)
    for i in range(len(m)):
        k=next((k for k in range(i,len(m))if m[k][i]),None)
        if k is None:return F(0)
        if k!=i:m[k],m[i]=m[i],m[k];d=-d
        p=m[i][i];d*=p
        for k in range(i+1,len(m)):
            f=m[k][i]/p
            for j in range(i,len(m)):m[k][j]-=f*m[i][j]
    return d
matrices={
'rc_initial':[[g+F(1,2),1],[1,0]],'rc_be':[[g,1],[-c/h,1]],'rc_bdf2':[[g,1],[-F(3,2)*c/h,1]],
'floating':[[0]],'parallel_V':[[0,1,1],[1,0,0],[1,0,0]],
'equilibrium_initial':[[1,1],[1,0]],'equilibrium_be_unproven':[[1,1],[-1,1]],'equilibrium_be_retry':[[1,1],[-F(1,2),1]],
'corrected_scalar_all_modes':[[1]],'physical_refusal_scalar':[[1]],
}
proofs={k:dict(matrix=[[str(x)for x in r]for r in a],determinant=str(det(a))) for k,a in matrices.items()}
assert F(proofs['equilibrium_be_unproven']['determinant'])==2
(P/'reference.json').write_text(json.dumps(dict(rc=rows,matrices=proofs,floating_retry={'before_G':1,'middle_G':0,'after_G':1,'x':0,'before_lineage':1,'after_lineage':2},base_zero_override={'base_raw_bits':2**63,'effective_G':2,'J':2,'x':0,'P':0},scale={'n':100000,'nnz':299998,'strict':1,'reached':100000,'selected_open':100000,'records':200000,'P_R':'0','P_source':'0','energy':'0'}),indent=2)+'\n')
print('PASS exact RC recurrence, interval energy and represented rank determinants')
