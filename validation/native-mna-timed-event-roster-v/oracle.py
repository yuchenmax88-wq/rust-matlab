from fractions import Fraction as F
import json
T=[0,1,1,2,2,3,4,4]; M=[0,1,3,1,3,1,2,3]; P=['A','A','B','B','A','A','A','C']; G={'A':F(3),'B':F(1,2),'C':F(3)}; I={'A':F(3),'B':F(2),'C':F(3)}
y=F(1);older=None;rows=[]
for k,(t,m,p) in enumerate(zip(T,M,P)):
 g,i=G[p],I[p];prev=y
 if m==1:y=(prev+i)/(1+g)
 elif m==2:y=(2*prev-older/2+i)/(F(3,2)+g)
 z=i-g*y;src=i*y;res=g*y*y;e=y*y/2;assert src==res+y*z
 if m==1:assert z==y-prev
 if m==2:assert z==F(3,2)*y-2*prev+older/2
 row={'ordinal':k,'time':t,'tag':m,'active':p,'G':str(g),'I':str(i),'x':list(map(str,[y,z])),'power':list(map(str,[src,res,y*z])),'stored_J':str(e)}
 if m==1:row['BE']={'delta_E':str(e-prev*prev/2),'damping':str((y-prev)**2/2)};assert F(row['BE']['delta_E'])+F(row['BE']['damping'])==y*z
 if m==2:row['BDF2']={'delta_E':str(e-prev*prev/2),'defect':str(y*z-(e-prev*prev/2))}
 if m==3:row['roster_selection']={2:{'row_index':0,'comparisons':[1,0],'work':128},4:{'row_index':1,'comparisons':[1],'work':64},7:{'row_index':2,'comparisons':[1,2],'work':128}}[k]
 rows.append(row);older=None if m==3 else prev
assert rows[-2]['BDF2']=={'delta_E':'-9/32','defect':'9/32'}
assert [r['x'] for r in rows]==[['1','0'],['1','0'],['1','3/2'],['2','1'],['2','-3'],['5/4','-3/4'],['1','0'],['1','0']]
print(json.dumps({'schedule':rows,'bind_metadata':64,'bind_scan':16*8+64*3,'scale_bind_rows':100000,'scale_actual_pulls':4,'scale_roster_events':3,'immutable_failure':{'old_x':['1','-1','0'],'incompatible_v':'2','required_capacitor_v':'1','retries':2}},indent=2))
