#[test]
fn genuine_empty_roster_and_foreign_permit_authority(){
    let(c,mut permit)=context();let(_foreign_ctx,mut foreign)=context();let j=c.open_job(limits(),&NO).unwrap();
    let tags=j.import_u64(&[10,0,1,X,X],&NO).unwrap().0;let p=j.import_f64(&[1.],&NO).unwrap().0;let src=j.bind_native_mna_source_v2(1,&tags,&p,&NO).unwrap();let s=j.compile_native_mna_structure_v1(&src,&NO).unwrap();
    let o=j.import_u64(&[0],&NO).unwrap().0;let ts=j.import_f64(&[0.,2.],&NO).unwrap().0;let v=j.import_f64(&[1.,1.],&NO).unwrap().0;let a=j.bind_native_mna_drive_program_v3(&s,&o,&ts,&v,&NO).unwrap().0;
    let t=j.import_f64(&[0.,1.],&NO).unwrap().0;let m=j.import_u64(&[0,1],&NO).unwrap().0;
    let before=c.snapshot().unwrap();assert!(j.bind_native_mna_driven_general_timed_event_roster_schedule_v1(&foreign,&t,&m,&NO).is_err());assert_eq!(before,c.snapshot().unwrap());
    let(sch,_)=j.bind_native_mna_driven_general_timed_event_roster_schedule_v1(&permit,&t,&m,&NO).unwrap();let extra=[row(1,&a)];let e=j.bind_native_mna_driven_general_timed_event_roster_v1(&permit,&sch,&s,&a,&extra,&NO).err().unwrap();assert_eq!(e.cause,NativeMnaDrivenTimedEventRosterCauseV1::Input{code:Code::ExtraRow});
    let rows=[];let(r,rr)=j.bind_native_mna_driven_general_timed_event_roster_v1(&permit,&sch,&s,&a,&rows,&NO).unwrap();assert_eq!((rr.descriptor.row_count,rr.descriptor.borrowed_row_bytes,rr.scan.authorized),(0,0,32));let x=j.import_f64(&[0.],&NO).unwrap().0;let lp=linear(1);
    let before=c.snapshot().unwrap();assert!(j.start_native_mna_driven_general_timed_event_roster_v1(&mut foreign,&r,&x,lp,policy(),&NO).is_err());assert_eq!(before,c.snapshot().unwrap());
    let(mut cur,ri)=j.start_native_mna_driven_general_timed_event_roster_v1(&mut permit,&r,&x,lp,policy(),&NO).unwrap();assert_eq!(ri.acceptance.previous_lineage_id,None);assert_eq!(cur.current_descriptor().state.lineage_id,1);let d=cur.current_descriptor();
    let before=c.snapshot().unwrap();assert!(j.pull_native_mna_driven_general_timed_event_roster_v1(&mut foreign,&mut cur,None,lp,policy(),&NO).is_err());assert_eq!(before,c.snapshot().unwrap());assert_eq!(cur.current_descriptor(),d);assert_eq!(cur.active_program(),a.descriptor());
    let step=Step{k:1,t:1.,tag:1,method:Method::BackwardEuler,h:Some(1.),nnz:1,fill:0,corrected:false,bracket:(0,1),row_info:None,program:a.descriptor(),physical:[0.;6]};check_step(&j,&mut permit,&mut cur,None,lp,step);
    let before=c.snapshot().unwrap();let p=j.pull_native_mna_driven_general_timed_event_roster_v1(&mut permit,&mut cur,None,lp,policy(),&NO).unwrap();assert!(p.selection.is_none());assert!(matches!(p.outcome,Pull::Finished{last_step_index:1}));assert_eq!(before,c.snapshot().unwrap());
}
