from fractions import Fraction as F
import json,struct
T=[0,1,1,2,2,3,4]; M=[0,1,3,1,3,1,2]; G=[2,2,F(1,2),F(1,2),1,1,1]; I=[2,2,2,2,F(3,4),F(3,4),F(3,4)]
y=F(1);older=None;rows=[]
for k,(t,m,g,i) in enumerate(zip(T,M,G,I)):
 g,i=F(g),F(i); prev=y
 if m==1:y=(prev+i)/(1+g)
 elif m==2:y=(2*prev-older/2+i)/(F(3,2)+g)
 z=i-g*y;p=i*y;d=g*y*y;storage=y*y/2;assert p==d+y*z
 if m==1:assert z==y-prev
 if m==2:assert z==F(3,2)*y-2*prev+older/2
 row={'time':t,'tag':m,'Grc':str(g),'Grl':str(1/g),'Irc_Vrl':str(i),'state':str(y),'storage_flow':str(z),'source_W':str(p),'passive_W':str(d),'storage_W':str(y*z),'E_J':str(storage),'RC':list(map(str,[y,z])),'RL':list(map(str,[i,z,-y,y]))}
 if m==1:row['BE']={'delta_E':str(storage-prev*prev/2),'damping':str((y-prev)**2/2)};assert F(row['BE']['delta_E'])+F(row['BE']['damping'])==y*z
 if m==2:row['BDF2']={'delta_E':str(storage-prev*prev/2),'defect':str(y*z-(storage-prev*prev/2))}
 rows.append(row)
 older=None if m==3 else prev
assert [r['state'] for r in rows]==['1','1','1','2','2','11/8','1']
assert rows[-1]['BDF2']=={'delta_E':'-57/128','defect':'25/128'}
raw={str(t):struct.pack('>d',t).hex() for t in [0.002,0.004]}
print(json.dumps({'schedule':rows,'authored_ms_bits':raw,'scale_count':100000,'actual_pulls_scale':4,'physical_conflict':{'left':['1','-1','0'],'incompatible_V':'2','required_C_voltage':'1','good_right':['1','-2','0']}},indent=2))
