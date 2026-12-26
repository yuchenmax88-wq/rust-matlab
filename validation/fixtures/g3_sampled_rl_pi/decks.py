"""Independent native scalar locks and PI block wiring; does not import the oracle."""
def fixture(name='signed-pi',n=32):
 q={
 'signed-pi':('3.75',None,'0.4375','-0.0875','-0.3125','0.2125','2.625','4.75','-0.145'),
 'pure-i':('2.875',None,'0.3125','0.13125','0.45','-0.1875','0','5.125','0.1625'),
 'reversed-coil':('2.75','7.625','0.3125','0.09375','-0.3125','-0.1625','-3.125','-4.125','0.18125'),
 'reversed-drive':('4.125','8.375','0.28125','-0.14375','0.45','0.23125','-2.875','0','-0.2125')}
 R,load,L,initial,source,target,kp,ki,bias=q[name]
 rev=str(list(q).index(name)+1)
 step,gr={8:('0.00390625','1'),32:('0.0009765625','2'),128:('0.000244140625','3')}[n]
 c=('G','X') if name=='reversed-coil' else ('X','G');v=('G','U') if name=='reversed-drive' else ('U','G')
 fields=[('clock:step','dt',gr,step,'s'),('clock:end','endTime',rev,'0.25','s'),
  (':'.join(['Vsrc',*v,'dc-voltage']),'startup',rev,source,'V'),('Feed:U:X:resistance','res',rev,R,'ohm'),
  (':'.join(['Lc',*c,'inductance']),'coil',rev,L,'H'),(':'.join(['Lc',*c,'initial-current']),'initialI',rev,initial,'A')]
 d='ruat-physics 2\ntime '+step+' s 0.25 s\nground G\nnode U\nnode X\nvoltage Vsrc '+' '.join(v)+' '+source+' V\nresistor Feed U X '+R+' ohm\ninductor Lc '+' '.join(c)+' '+L+' H '+initial+' A\n'
 if load:
  d+='resistor Load X G '+load+' ohm\n';fields.append(('Load:X:G:resistance','load',rev,load,'ohm'))
 head='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'
 db=head+''.join('\t'.join([id,revision,val,u,'demo','Synthetic PI',key])+'\n' for key,id,revision,val,u in fields)
 m='ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\nground G\nnodes U X\n'+''.join(key+' '+id+'@'+revision+'\n' for key,id,revision,_,_ in fields)
 g=f"""ruat-graph 1
time 0.03125 0.25
solver discrete
block sense constant A 0
block reference constant A {target}
block error sum A +-
block p gain V {kp} V/A A
block ki gain V/s {ki} V/A/s A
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
 b='ruat-feedback-bindings 5\nprofile sampled-current-RL-PI\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-current-to-voltage-directed\nclock coincident-read-state-then-hold-right\nintegrator native-discrete-delayed-rectangle\nexternal-observation read-only\nsense storage-to-graph Lc '+' '.join(c)+'\ndrive graph-to-source Vsrc '+' '.join(v)+'\n'
 locks=[('period','1','0.03125','s','Fixed sample period'),('setpoint',rev,target,'A','Oriented coil current target'),('kp',rev,kp,'V/A','Signed transresistance'),('ki',rev,ki,'V/A/s','Voltage per ampere per second'),('bias',rev,bias,'V','Integrator contribution at first tick')]
 b+='period-reference-kp-ki-integral0 '+' '.join(id+'@'+revision for id,revision,_,_,_ in locks)+'\n[controller-database]\n'+head+''.join('\t'.join([id,revision,val,u,'demo','Synthetic PI',conditions])+'\n' for id,revision,val,u,conditions in locks)
 return d,db,m,g,b
