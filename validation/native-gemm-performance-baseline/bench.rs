#![forbid(unsafe_code)]
#![allow(dead_code)]
#[path="core.rs"] mod core;
use std::{hint::black_box,io::Write,time::Instant};
fn t(m:usize,k:usize,n:usize,r:usize,path:&str,mode:&str){
    let p=core::GemmCorePlanV1::new(m,k,n).unwrap();
    let a:Vec<f64>=(0..p.a).map(|i|(((i*17+13)%63) as i64-31) as f64/16.).collect();
    let b:Vec<f64>=(0..p.b).map(|i|(((i*29+7)%59) as i64-29) as f64/32.).collect();
    let mut out=Vec::with_capacity(p.c);
    let mut durations=Vec::new();
    for sample in 0..(r+2){
        out.clear();let mut meter=core::NoMonitor;
        // Whole in-memory ordinary kernel (scan, initialize, math, final),
        // exact core and preallocated capacity, no filesystem in timed interval.
        if mode=="math"{core::initialize(p,&mut out,&mut meter).unwrap_or_else(|_| panic!("ordinary kernel refused"));}
        let t=Instant::now();
        if mode=="full"{core::scan_inputs(p,black_box(&a),black_box(&b),&mut meter).unwrap_or_else(|_| panic!("ordinary kernel refused"));core::initialize(p,&mut out,&mut meter).unwrap_or_else(|_| panic!("ordinary kernel refused"));}
        core::multiply_into(p,black_box(&a),black_box(&b),black_box(&mut out),&mut meter).unwrap_or_else(|_| panic!("ordinary kernel refused"));
        if mode=="full"{core::finalize(p,&mut out,&mut meter).unwrap_or_else(|_| panic!("ordinary kernel refused"));}
        let elapsed=t.elapsed().as_secs_f64();black_box(&out);
        if sample>=2{durations.push(elapsed);}
    }
    // Independently derive exact signed integer dot products outside timing.
    // Grid products scale by 1/512 and max sum < 2^53 for every shape here.
    let mut checked=0;
    for i in (0..p.c).step_by(97){let row=i%m;let col=i/m;let x=(0..k).map(|j|(((j*m+row)*17+13)%63)as i128-31).zip((0..k).map(|j|(((col*k+j)*29+7)%59)as i128-29)).map(|(x,y)|x*y).sum::<i128>();assert_eq!(out[i].to_bits(),(x as f64/512.).to_bits());checked+=1;}
    let mut file=std::io::BufWriter::new(std::fs::File::create(path).unwrap());for word in out{file.write_all(&word.to_le_bytes()).unwrap();}file.flush().unwrap();
    print!("{{\"m\":{m},\"k\":{k},\"n\":{n},\"mode\":\"{mode}\",\"checked_exact\":{checked},\"times_s\":[");for (i,x)in durations.iter().enumerate(){if i!=0{print!(",");}print!("{x:.9}");}println!("]}}");
}
fn main(){let a:Vec<String>=std::env::args().collect();assert_eq!(a.len(),7);t(a[1].parse().unwrap(),a[2].parse().unwrap(),a[3].parse().unwrap(),a[4].parse().unwrap(),&a[5],&a[6]);}
