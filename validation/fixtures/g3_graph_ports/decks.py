"""Independent native graph/deck authoring; all numeric expectations live in a different module."""
T='0.03125'
HEAD='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'
def bindings(whose,st,dev,ports,source,driver,graph,revision='1'):
    p='ruat-feedback-bindings 6\nprofile sampled-graph-ports\nsolver native-unified-dense-be-zoh-1\nclock coincident-read-state-then-hold-right\nexternal-observation read-only\n'
    p+='plant '+st+' '+('inductor-current' if st=='RL' else 'capacitor-voltage')+'\nsense '+dev+' -> '+ports+'\ndrive '+driver+' -> '+source+'\nperiod clock@1\n'
    period=next(x.split()[1] for x in graph.splitlines() if x.startswith('time '))
    db=HEAD+'clock\t1\t'+period+'\ts\tdemo\tSynthetic '+whose+'\trole=clock.period; Single coincident control period\n'
    ix=0
    for line in graph.splitlines():
        a=line.split()
        if not a or a[0]!='block' or a[1]==ports:continue
        _,id,op,unit,*args=a
        if op=='constant':vals=[('value',unit,args[0])]
        elif op=='gain':vals=[('gain',args[1] if len(args)>1 else '1',args[0])]
        elif op in ('delay','discrete_integrator'):vals=[('initial',unit,args[-1])]
        elif op=='saturation': vals=[('lower',unit,args[0]),('upper',unit,args[1])]
        else:vals=[]
        for field,ut,x in vals:
            key=id+'.'+field;rid='param'+str(ix);ix+=1
            p+='parameter '+key+' '+rid+'@'+revision+'\n'
            db+='\t'.join([rid,revision,x,ut,'demo','Synthetic '+whose,'role='+key+'; Fixed controller parameter in this synthetic case'])+'\n'
    return p+'[controller-database]\n'+db
def fixture(name='rc-fir',n=32,renamed=False):
    params={
      'rc-fir':('RC','fir','4.25','0.0625','-0.21875','-0.3125','0.4125','1.375','-0.40625','0.15','0','0'),
      'rl-fir':('RL','fir','3.25','0.4375','-0.0875','-0.3125','0.2125','2.625','0.8125','-0.1','0','0'),
      'rc-rec':('RC','rec','3.625','0.09375','0.1875','0.275','-0.29375','1.125','0.75','0.825','0','0'),
      'rl-rec':('RL','rec','2.75','0.3125','0.09375','-0.3125','-0.1625','-3.125','0.5','-0.75','0','0'),
      'dual-memory':('RC','two','4.125','0.109375','0.09375','0.3375','-0.3125','-1.625','0.55','0.24','-2.875','0.2125'),
    }
    st,mode,R,stor,x0,u0,ref,k0,k1,m0,ki,bias=params[name];rev=str(list(params).index(name)+1);unit='V' if st=='RC' else 'A'
    step,gr={8:('0.00390625','1'),32:('0.0009765625','2'),128:('0.000244140625','3')}[n]
    pair=('G','X') if name in ('dual-memory','rl-rec') else ('X','G')
    op,device,ss,pr,ip=('capacitor','Cmain','F','capacitance','initial-voltage') if st=='RC' else ('inductor','Lmain','H','inductance','initial-current')
    pre=':'.join([device,*pair])+':'
    fields=[('clock:step','dt',gr,step,'s'),('clock:end','endTime',rev,'0.25','s'),('Vsrc:U:G:dc-voltage','startup',rev,u0,'V'),('Feed:U:X:resistance','res',rev,R,'ohm'),(pre+pr,'storage',rev,stor,ss),(pre+ip,'initial',rev,x0,unit)]
    db=HEAD+''.join('\t'.join([id,v,x,ut,'demo','Synthetic composed plant',k])+'\n' for k,id,v,x,ut in fields)
    m='ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\nground G\nnodes U X\n'+''.join(k+' '+id+'@'+v+'\n' for k,id,v,_,_ in fields)
    d=f'ruat-physics 2\ntime {step} s 0.25 s\nground G\nnode U\nnode X\nvoltage Vsrc U G {u0} V\nresistor Feed U X {R} ohm\n'+op+' '+device+' '+' '.join(pair)+f' {stor} {ss} {x0} {unit}\n'
    ratio='' if st=='RC' else ' V/A A'
    nodes={'pickup':'constant '+unit+' 0','target':'constant '+unit+' '+ref,'err':'sum '+unit+' +-','fast':'gain V '+k0+ratio,'scopeOut':'scope V'}
    wires=[('target','err.0'),('pickup','err.1'),('err','fast')]
    if mode=='rec':
        lo,hi={'rc-rec':('-0.45','0.65'),'rl-rec':('-0.325','0.61')}[name]
        nodes.update(lag='delay V '+T+' '+m0,pole='gain V '+k1,mixer='sum V ++',clip='saturation V '+lo+' '+hi)
        wires.extend([('clip','lag'),('lag','pole'),('fast','mixer.0'),('pole','mixer.1'),('mixer','clip')]);out='clip'
    else:
        nodes.update(lag='delay '+unit+' '+T+' '+m0,tap='gain V '+k1+ratio,mixer='sum V '+('+++' if mode=='two' else '++'))
        wires.extend([('err','lag'),('lag','tap'),('fast','mixer.0'),('tap','mixer.1')]);out='mixer'
        if mode=='two':
            nodes.update(slope='gain V/s '+ki+' 1/s V',integral='discrete_integrator V '+T+' '+bias)
            wires.extend([('err','slope'),('slope','integral'),('integral','mixer.2')])
    wires.append((out,'scopeOut'))
    names={id:'node'+str(51-j*3) if renamed else id for j,id in enumerate(nodes)}
    def pin(s):
        base,dot,tail=s.partition('.');return names[base]+dot+tail
    blocks=['block '+names[id]+' '+expr for id,expr in nodes.items()]
    wires=['wire '+pin(a)+' '+pin(b) for a,b in wires]
    if renamed:blocks.reverse();wires.reverse()
    g='ruat-graph 1\ntime '+T+' 0.25\nsolver discrete\n'+'\n'.join(blocks+wires)+'\n'
    link=bindings(name,st,device+' '+' '.join(pair),names['pickup'],'Vsrc U G',names[out],g,rev)
    rows='observe delayed '+names['lag']+'\n'
    if mode=='two':rows+='observe accum '+names['integral']+'\n'
    link=link.replace('[controller-database]\n',rows+'[controller-database]\n')
    return d,db,m,g,link
