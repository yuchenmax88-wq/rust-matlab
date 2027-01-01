#[test]
fn actual_v_i_g_selected_program_switches_numeric_pattern(){
    let(c,mut permit)=context();let j=c.open_job(limits(),&NO).unwrap();
    let t=j.import_u64(&[1,0,1,X,X,2,1,0,X,X,10,0,1,X,X],&NO).unwrap().0;
    let p=j.import_f64(&[1.,0.,1.],&NO).unwrap().0;let src=j.bind_native_mna_source_v2(1,&t,&p,&NO).unwrap();let s=j.compile_native_mna_structure_v1(&src,&NO).unwrap();
    let o=j.import_u64(&[0,1,2],&NO).unwrap().0;let ts=j.import_f64(&[0.,2.],&NO).unwrap().0;let v=j.import_f64(&[0.,0.,1.,4.,2.,0.],&NO).unwrap().0;let pr=j.bind_native_mna_drive_program_v3(&s,&o,&ts,&v,&NO).unwrap().0;
    let zero=j.import_f64(&[0.,0.],&NO).unwrap().0;let lp=linear(4);
    let(i,r)=j.accept_native_mna_driven_general_initial_v1(&mut permit,&s,&zero,&pr,0.,lp,policy(),&NO).unwrap();identity(&r,&i,&zero,Method::Initial,0.,None,None,None,1,false,3,1,lp);sample(r.acceptance.sample,&pr,0.,(0,0),&i);physical(&r,[0.;6]);assert_eq!(i.as_slice(),[0.,0.]);assert_eq!(r.gauge.open_devices,0);
    let(b,r)=j.accept_native_mna_driven_general_be_v1(&mut permit,&s,&zero,&pr,&i,1.,lp,policy(),&NO).unwrap();identity(&r,&b,&zero,Method::BackwardEuler,1.,Some(1.),Some(&i),None,2,true,3,0,lp);sample(r.acceptance.sample,&pr,1.,(0,1),&b);physical(&r,[2.,2.,0.,0.,0.,0.]);assert_eq!(b.as_slice(),[2.,0.]);assert_eq!(r.gauge.open_devices,0);
    let guess=j.import_f64(&[2.,0.],&NO).unwrap().0;let(z,r)=j.accept_native_mna_driven_general_be_v1(&mut permit,&s,&guess,&pr,&b,2.,lp,policy(),&NO).unwrap();identity(&r,&z,&guess,Method::BackwardEuler,2.,Some(1.),Some(&b),None,3,true,2,0,lp);sample(r.acceptance.sample,&pr,2.,(1,1),&z);physical(&r,[0.;6]);assert_eq!(z.as_slice(),[4.,2.]);assert_eq!(r.gauge.open_devices,1);
    assert_eq!(i.as_slice(),[0.,0.]);assert_eq!(b.as_slice(),[2.,0.]);
}
