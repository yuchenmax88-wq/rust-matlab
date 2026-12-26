"""Authored native input deck generation. No solve, oracle parameters or validation outputs used."""
def fixtures(name='series',n=32,fault=None):
    values={
      'series':('1.75','0.15625','0.375','-0.21875','0.11875','-0.3125','0.4125','1.625'),
      'parallel':('3.25','0.1875','0.4125','0.1875','-0.1625','0.275','-0.21875','1.375'),
      'reverse-storage':('2.125','0.21875','0.34375','0.09375','-0.10625','0.3375','-0.3625','-1.875'),
      'reverse-source':('2.75','0.14375','0.53125','-0.24375','0.1125','-0.4125','0.2875','-1.25'),
    }
    r,c,l,v0,i0,u0,sp,k=values[name]
    # All voltages/currents below are signed in the textual device terminal order.
    h={8:'0.00390625',32:'0.0009765625',128:'0.000244140625'}[n]
    rev={'series':'1','parallel':'2','reverse-storage':'3','reverse-source':'4'}[name]
    gridrev={8:'1',32:'2',128:'3'}[n]
    series=name in ('series','reverse-storage')
    nodes=['B','U','X'] if series else ['U','X']
    caps=('G','X') if name=='reverse-storage' else ('X','G')
    drive=('G','U') if name=='reverse-source' else ('U','G')
    coil={'series':('B','X'),'parallel':('X','G'),'reverse-storage':('X','B'),'reverse-source':('X','G')}[name]
    feed=('U',('B' if series else 'X'))
    if fault=='cutset':
        feed=('U','X');coil=('X','B')
    elif fault=='clamp':
        caps=drive
    fields=[
        ('clock:step','dt',h,'s','BE step',gridrev),('clock:end','endTime','0.25','s','Final sample',rev),
        (':'.join(['Vsrc',*drive,'dc-voltage']),'startup',u0,'V','Left limit at zero',rev),
        (':'.join(['Feed',*feed,'resistance']),'res',r,'ohm','Ideal series resistance',rev),
        (':'.join(['Ct',*caps,'capacitance']),'cap',c,'F','Linear capacitance',rev),
        (':'.join(['Ct',*caps,'initial-voltage']),'initialV',v0,'V','Signed terminal voltage',rev),
        (':'.join(['Lc',*coil,'inductance']),'coil',l,'H','Linear inductance',rev),
        (':'.join(['Lc',*coil,'initial-current']),'initialI',i0,'A','Signed branch current',rev),
    ]
    d='ruat-physics 2\ntime '+h+' s 0.25 s\nground G\n'+''.join('node '+x+'\n' for x in nodes)
    d+='voltage Vsrc '+' '.join(drive)+' '+u0+' V\nresistor Feed '+' '.join(feed)+' '+r+' ohm\n'
    d+='capacitor Ct '+' '.join(caps)+' '+c+' F '+v0+' V\ninductor Lc '+' '.join(coil)+' '+l+' H '+i0+' A\n'
    if fault=='extra-coil':
        d+='inductor Extra '+' '.join(coil)+' 0.43 H 0.125 A\n'
        for ident,val,unit,prop in [('extraL','0.43','H','inductance'),('extraI','0.125','A','initial-current')]:
            fields.append((':'.join(['Extra',*coil,prop]),ident,val,unit,'Scope refusal',rev))
    head='id\trevision\tvalue\tunit\treview\tsource\tconditions\n'
    db=head+''.join('\t'.join([ident,ver,val,ut,'demo','Synthetic RLC',desc])+'\n' for _,ident,val,ut,desc,ver in fields)
    bind='ruat-mixed-bindings 2\nprofile native-oriented-scalars\nsolver native-unified-default\nground G\nnodes '+' '.join(nodes)+'\n'+''.join(key+' '+ident+'@'+ver+'\n' for key,ident,_,_,_,ver in fields)
    graph='ruat-graph 1\ntime 0.03125 0.25\nsolver discrete\nblock command scope V\nblock p gain V '+k+'\nblock reference constant V '+sp+'\nblock error sum V +-\nblock sense constant V 0\nwire reference error.0\nwire sense error.1\nwire error p\nwire p command\n'
    lock='ruat-feedback-bindings 3\nprofile sampled-voltage-RLC-P\nsolver native-unified-dense-be-zoh-1\nports ordinary-SI-dual-storage-capacitor-feedback-directed\nclock coincident-read-state-then-hold-right\nexternal-observation read-only\nsense storage-to-graph Ct '+' '.join(caps)+'\ndrive graph-to-source Vsrc '+' '.join(drive)+'\nperiod-reference-gain period@1 setpoint@'+rev+' gain@'+rev+'\n[controller-database]\n'+head
    lock+='period\t1\t0.03125\ts\tdemo\tSynthetic RLC\tCommon control period\nsetpoint\t'+rev+'\t'+sp+'\tV\tdemo\tSynthetic RLC\tDirected target voltage\ngain\t'+rev+'\t'+k+'\t1\tdemo\tSynthetic RLC\tSigned proportional multiplier\n'
    return d,db,bind,graph,lock
