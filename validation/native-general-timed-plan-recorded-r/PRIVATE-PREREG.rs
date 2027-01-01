//! Independent source-free resource tests; mount as child of schema8 general.rs.
use super::*;
use std::io::Read;
const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/validation/native-general-timed-plan-recorded-r/");
const CASES: &[&str] = &[
    "coupled-0-2-certified-pivots-none-exact-componentwise.ndjson",
    "event_fill-0-4.ndjson", "exact_solve_refusal-0-1.ndjson", "floating-0-1.ndjson",
    "exterior-0-1.ndjson", "uncertified-0-2.ndjson",
];
fn actual(name: &str) -> Vec<u8> { std::fs::read(format!("{BASE}{name}")).unwrap() }
fn kind(raw: &[u8]) -> &str {
    std::str::from_utf8(raw).unwrap().split_once("\"kind\":\"").unwrap().1.split('"').next().unwrap()
}
fn frames(bytes: &[u8]) -> impl Iterator<Item=&[u8]> { bytes.split_inclusive(|b| *b == b'\n') }
fn same_core(a: &FrameCore<General>, b: &FrameCore<General>) {
    assert_eq!(a.index,b.index); assert_eq!(a.header,b.header); assert_eq!(a.end,b.end);
    assert_eq!(a.progress,b.progress); assert_eq!(a.current,b.current); assert_eq!(a.older,b.older);
    assert_eq!(a.failure,b.failure); assert_eq!(a.output_work,b.output_work);
    assert_eq!(a.last_proof,b.last_proof); assert_eq!(a.extra,b.extra);
    assert_eq!(a.active.map(|v| (v.state,v.selected,v.proof)),b.active.map(|v| (v.state,v.selected,v.proof)));
}
#[test]
fn n6a7c_r_every_actual_frame_late_syntax_atomic_retry() {
    for name in CASES {
        let input=actual(name);
        let mut core=FrameCore::<General>::new(0);
        let mut control=FrameCore::<General>::new(0);
        for line in frames(&input) {
            assert_eq!(line[line.len()-2..], *b"}\n");
            let prior=core;
            for malformed in [
                [&line[..line.len()-2],b"\n"].concat(),
                [&line[..line.len()-1],b"0\n"].concat(),
            ] {
                let e=core.consume_frame(&malformed).err().expect("late bad closing/trailing token");
                assert_eq!(e.offset,prior.progress.frame_bytes);
                assert!(matches!(e.code,ErrorCode::Protocol|ErrorCode::FrameSyntax));
                same_core(&core,&prior);
            }
            core.consume_frame(line).unwrap();
            control.consume_frame(line).unwrap();
            same_core(&core,&control);
        }
        assert_eq!(core.finish(),control.finish());
        assert!(core.finish().is_ok());
    }
}
#[derive(Default)]
struct Collector<'a> {
    seen:u64, points:u64, stop:Option<u64>, cancel_at:Option<u64>, flag:Option<&'a AtomicBool>,
}
impl NativePhysicsGeneralTimedPlanRecordedConsumerV1 for Collector<'_> {
    fn consume(&mut self,e:NativePhysicsGeneralTimedPlanRecordedEventV1<'_>)->Result<(),ConsumerStop>{
        let i=self.seen; self.seen+=1;
        self.points+=u64::from(matches!(e,NativePhysicsGeneralTimedPlanRecordedEventV1::Point{..}));
        if self.cancel_at==Some(i) { self.flag.unwrap().store(true,Ordering::SeqCst); }
        if self.stop==Some(i) { Err(ConsumerStop) } else { Ok(()) }
    }
}
fn stream(cap:u64,index:u64)->StreamCore<General> {
    StreamCore::new(Options{index,input_bytes:cap}).unwrap()
}
#[test]
fn n6a7c_r_actual_fragmentation_cancel_and_consumer_prefixes() {
    let no=AtomicBool::new(false);
    for name in CASES {
        let input=actual(name);
        let mut core=FrameCore::<General>::new(0);
        let mut seq=Vec::new();
        for line in frames(&input) {
            let offset=core.progress.frame_bytes;
            if let Some(event)=core.consume_frame(line).unwrap() {
                seq.push((offset,core,General::is_point(&event)));
            }
        }
        let end=core.finish().unwrap();
        for size in [1,7,31,4096] {
            let mut d=stream(input.len() as u64,0);
            let mut c=Collector::default();
            for chunk in input.chunks(size) {
                d.feed(chunk,&mut c,&no).unwrap();
                assert!(d.len<=4096);
            }
            assert_eq!(d.finish(&no),Ok(end));
            same_core(&d.core,&core);
            assert_eq!(d.delivered,seq.len() as u64);
            assert_eq!(d.delivered_points,end.accepted_prefix);
        }
        for (i,(offset,decoded,_)) in seq.iter().enumerate() {
            for lane in 0..3 {
                let flag=AtomicBool::new(false);
                let mut d=stream(input.len() as u64,0);
                let mut c=Collector{stop:(lane!=1).then_some(i as u64),
                    cancel_at:(lane!=0).then_some(i as u64),flag:Some(&flag),..Collector::default()};
                let expected=if lane==1 {Error{code:ErrorCode::Cancelled,offset:decoded.progress.frame_bytes}}
                    else {Error{code:ErrorCode::Consumer,offset:*offset}};
                assert_eq!(d.feed(&input,&mut c,&flag),Err(expected));
                same_core(&d.core,decoded);
                assert_eq!(d.received,input.len() as u64);
                assert_eq!(d.len,0);
                assert_eq!(d.delivered,i as u64+u64::from(lane==1));
                assert_eq!(d.delivered_points,seq[..d.delivered as usize].iter().filter(|x|x.2).count() as u64);
                let prior=d.progress();
                flag.store(false,Ordering::SeqCst);
                assert_eq!(d.feed(&[],&mut c,&flag),Err(expected));
                assert_eq!(d.finish(&flag),Err(expected));
                assert_eq!(d.first_error(),Some(expected));
                assert_eq!(d.progress(),prior);
            }
        }
    }
}
#[test]
fn n6a7c_r_actual_sticky_malformed_input_cut_and_single_buffer() {
    let no=AtomicBool::new(false);
    for name in CASES {
        let input=actual(name);
        for (i,line) in frames(&input).enumerate().filter(|(_,l)| matches!(kind(l),"linear_proof"|"linear_failure_prefix"|"linear_failure_active")) {
            let prefix=frames(&input).take(i).map(<[u8]>::len).sum::<usize>();
            // The offered chunk is charged whole, but the failing line remains buffered.
            let malformed=[&line[..line.len()-1],b"0\n"].concat();
            let mut offered=malformed.clone(); offered.extend_from_slice(&input[prefix+line.len()..]);
            let mut d=stream((prefix+offered.len()) as u64,0);
            let mut c=Collector::default();
            d.feed(&input[..prefix],&mut c,&no).unwrap();
            let prior=d.core;
            let n=d.delivered;
            let e=d.feed(&offered,&mut c,&no).unwrap_err();
            assert_eq!(e.offset,prefix as u64);
            same_core(&d.core,&prior);
            assert_eq!(d.delivered,n);
            assert_eq!(d.len,malformed.len());
            assert_eq!(&d.frame[..d.len],malformed);
            assert_eq!(d.received,(prefix+offered.len()) as u64);
            assert_eq!(d.finish(&no),Err(e));
            assert_eq!(d.feed(line,&mut c,&no),Err(e));
            // Exact input cap one-short, both at initial admission and after real prefix.
            let mut d=stream((prefix+line.len()-1) as u64,0);
            let mut c=Collector::default();
            d.feed(&input[..prefix],&mut c,&no).unwrap();
            let prior=d.core;
            let e=Error{code:ErrorCode::InputLimit,offset:prefix as u64};
            assert_eq!(d.feed(line,&mut c,&no),Err(e));
            same_core(&d.core,&prior); assert_eq!(d.received,prefix as u64); assert_eq!(d.len,0);
            let mut d=stream((prefix+line.len()-1) as u64,0);
            let mut c=Collector::default();
            d.feed(&input[..prefix],&mut c,&no).unwrap();
            d.feed(&line[..line.len()-1],&mut c,&no).unwrap();
            same_core(&d.core,&prior);
            assert_eq!(d.feed(&line[line.len()-1..],&mut c,&no),Err(e));
            assert_eq!(d.len,line.len()-1);
            // A real prefix, partial line, and cancellation before further admission.
            let mut d=stream(input.len() as u64,0);
            let mut c=Collector::default();
            d.feed(&input[..prefix],&mut c,&no).unwrap();
            d.feed(&line[..line.len()-1],&mut c,&no).unwrap();
            let flag=AtomicBool::new(true);
            assert_eq!(d.feed(&line[line.len()-1..],&mut c,&flag),Err(Error{code:ErrorCode::Cancelled,offset:prefix as u64}));
            same_core(&d.core,&prior);
            assert_eq!(d.received,(prefix+line.len()-1) as u64);
            let mut d=stream(input.len() as u64,0);
            let mut c=Collector::default();
            d.feed(&input[..prefix],&mut c,&no).unwrap();
            d.feed(&line[..line.len()-1],&mut c,&no).unwrap();
            assert_eq!(d.finish(&no),Err(Error{code:ErrorCode::Incomplete,offset:prefix as u64}));
            same_core(&d.core,&prior);
        }
    }
    let mut d=stream(4097,0);
    let mut c=Collector::default();
    d.feed(&[b'x';4096],&mut c,&no).unwrap();
    assert_eq!(d.feed(b"x",&mut c,&no),Err(Error{code:ErrorCode::FrameExtent,offset:0}));
    assert_eq!(d.len,4096); assert_eq!(d.received,4097); assert_eq!(d.first_error(),Some(Error{code:ErrorCode::FrameExtent,offset:0}));
    let bytes=actual(CASES[0]);
    let mut d=stream(bytes.len() as u64-1,0);
    assert_eq!(d.feed(&bytes,&mut c,&no),Err(Error{code:ErrorCode::InputLimit,offset:0}));
    assert_eq!(d.received,0); assert_eq!(d.len,0);
    let mut d=stream(bytes.len() as u64+1,0);
    let mut c=Collector::default(); d.feed(&bytes,&mut c,&no).unwrap();
    assert_eq!(d.feed(b"x",&mut c,&no),Err(Error{code:ErrorCode::Protocol,offset:bytes.len() as u64}));
}
/// Actual published producer raw, streamed from external tar with no persistent duplicate.
/// Execute separately for each selected index: shell pipeline in README.
#[test]
#[ignore="requires published actual full 100k raw stream on stdin; use README pipeline"]
fn n6a7c_r_true_100k_stream_no_dom() {
    let i=std::env::var("NV_N6A7C_INDEX").unwrap().parse::<u64>().unwrap();
    let mut d=stream(34_278_242,i); // exact cap replaced below from source archive stat
    let no=AtomicBool::new(false);
    let mut c=Collector::default();
    let mut buf=[0u8;8191];
    let mut input=std::io::stdin().lock();
    loop { let n=input.read(&mut buf).unwrap(); if n==0{break;} d.feed(&buf[..n],&mut c,&no).unwrap(); assert!(d.len<=4096); }
    let end=d.finish(&no).unwrap();
    assert_eq!(end.accepted_prefix,4); assert_eq!(d.core.progress.frames,12514);
    assert_eq!(d.delivered_points,4); assert_eq!(c.points,4); assert_eq!(d.len,0);
}
#[test]
fn n6a7c_r_actual_detail_order_and_no_advisory_point() {
    let input=actual("event_fill-0-4.ndjson");
    let all: Vec<_>=frames(&input).collect();
    let mut core=FrameCore::<General>::new(0);
    for (i,line) in all.iter().enumerate() {
        let k=kind(line);
        if matches!(k,"linear_proof"|"linear_failure_prefix"|"linear_failure_active") {
            let before=core;
            // Skipping the authentic detail should refuse its next genuine frame.
            let e=core.consume_frame(all[i+1]).err().expect("missing detail");
            assert_eq!(e.offset,before.progress.frame_bytes); same_core(&core,&before);
            let event=core.consume_frame(line).unwrap().expect("detail event");
            assert!(!General::is_point(&event));
            let after=core;
            let e=core.consume_frame(line).err().expect("duplicate detail");
            assert_eq!(e.offset,after.progress.frame_bytes); same_core(&core,&after);
            assert_eq!(core.last_proof,before.last_proof);
            assert_eq!(core.progress.complete_prefix,before.progress.complete_prefix);
        } else { core.consume_frame(line).unwrap(); }
    }
    assert!(core.finish().is_ok());
}
