"""Independent native scalar locks and PI block wiring; does not import the oracle."""
def fixture(name='basic',n=32):
 q={
 'basic':('4.25',None,'0.0625','-0.21875','-0.3125','0.4125','1.375','2.625','-0.10625'),
 'integral-only':('3.625',None,'0.09375','0.1875','0.275','-0.29375','0','3.875','0.14375'),
 'reverse-sensor':('4.125','7.625','0.109375','0.09375','0.3375','-0.3125','-1.625','-2.875','0.2125'),
 'reverse-drive':('3.75','8.375','0.125','-0.24375','-0.4125','0.3375','-1.25','0','-0.1875')}
 R,load,C,initial,source,target,kp,ki,bias=q[name]
 rev=str(list(q).index(name)+1)
 step,gr={8:('0.00390625','1'),32:('0.0009765625','2'),128:('0.000244140625','3')}[n]
 c=('G','X') if name=='reverse-sensor' else ('X','G');v=('G','U') if name=='reverse-drive' else ('U','G')
 fields=[('clock:step','dt',gr,step,'s'),('clock:end','endTime',rev,'0.25','s'),
  (':'.join(['Vsrc',*v,'dc-voltage']),'startup',rev,source,'V'),('Feed:U:X:resistance','res',rev,R,'ohm'),
  (':'.join(['Ct',*c,'capacitance']),'cap',rev,C,'F'),(':'.join(['Ct',*c,'initial-voltage']),'initialV',rev,initial,'V')]
 d='ruat-physics 2\ntime '+step+' s 0.25 s\nground G\nnode U\nnode X\nvoltage Vsrc '+' '.join(v)+' '+source+' V\nresistor Feed U X '+R+' ohm\ncapacitor Ct '+' '.join(c)+' '+C+' F '+initial+' V\n'
 if load:
  d+='resistor Load X G '+load+' ohm\n';fields.append(('Load:X:G:resistance','load',rev,load,'ohm'))
 head='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'
 db=head+''.join('\t'.join([id,revision,val,u,'demo','Synthetic PI',key])+'\n' for key,id,revision,val,u in fields)
 m='ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\nground G\nnodes U X\n'+''.join(key+' '+id+'@'+revision+'\n' for key,id,revision,_,_ in fields)
 g=f"""ruat-graph 1
time 0.03125 0.25
solver discrete
block sense constant V 0
block reference constant V {target}
block error sum V +-
block p gain V {kp}
block ki gain V/s {ki} 1/s V
block integral discrete_integrator V 0.03125 {bias}
block drive sum V ++
block command scope V
wire reference error.0
wire sense error.1
wire error p
wire error ki
wire ki integral
wire p drive.0
wire integral drive.1
wire drive command
"""
 b='ruat-feedback-bindings 4\nprofile sampled-voltage-RC-PI\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-voltage-directed\nclock coincident-read-state-then-hold-right\nintegrator native-discrete-delayed-rectangle\nexternal-observation read-only\nsense storage-to-graph Ct '+' '.join(c)+'\ndrive graph-to-source Vsrc '+' '.join(v)+'\n'
 locks=[('period','1','0.03125','s','Fixed sample period'),('setpoint',rev,target,'V','Oriented voltage target'),('kp',rev,kp,'1','Proportional multiplier'),('ki',rev,ki,'1/s','Signed integral gain per second'),('bias',rev,bias,'V','Integrator contribution at first tick')]
 b+='period-reference-kp-ki-integral0 '+' '.join(id+'@'+revision for id,revision,_,_,_ in locks)+'\n[controller-database]\n'+head+''.join('\t'.join([id,revision,val,u,'demo','Synthetic PI',conditions])+'\n' for id,revision,val,u,conditions in locks)
 return d,db,m,g,b
