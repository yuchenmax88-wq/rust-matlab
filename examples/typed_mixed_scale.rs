//! C7c deterministic public API correctness, scale and isolated timing evidence.
#[path = "typed_mixed_scale/check.rs"]
mod check;
#[path = "typed_mixed_scale/support.rs"]
mod support;
#[path = "typed_mixed_scale/timing.rs"]
mod timing;
use std::path::PathBuf;
use support::{Evidence, Result};
fn directory(args: &mut impl Iterator<Item = String>) -> Result<Option<PathBuf>> {
    let dir = match args.next().as_deref() {
        None => None,
        Some("--evidence-dir") => Some(PathBuf::from(args.next().ok_or("missing evidence path")?)),
        _ => return Err("unknown argument".into()),
    };
    if args.next().is_some() {
        return Err("unexpected trailing argument".into());
    }
    Ok(dir)
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("check")=>{
            if args.next().as_deref()!=Some("--tier") {return Err("check requires --tier core|boundary".into());}
            let t=args.next().ok_or("missing --tier")?;
            if t!="core"&&t!="boundary" {return Err("invalid tier".into());}
            let dir=directory(&mut args)?;
            let mut e=Evidence::new(dir.as_deref())?;
            check::run(&t,&mut e)
        }
        Some("bench")=>{
            if args.next().as_deref()!=Some("--workload") {return Err("bench requires --workload m128|m16384".into());}
            let w=args.next().ok_or("missing --workload")?;
            if w!="m128"&&w!="m16384" {return Err("invalid workload".into());}
            let dir=directory(&mut args)?.ok_or("benchmark requires --evidence-dir NEW_DIR")?;
            let mut e=Evidence::new(Some(&dir))?;
            timing::bench(&w,&mut e)
        }
        Some("--rss-mode")=>{
            let mode=args.next().ok_or("missing RSS mode")?;
            if args.next().as_deref()!=Some("--m") {return Err("RSS requires --m 16384 --max 6".into());}
            let m=args.next().ok_or("missing --m")?.parse()?;
            if args.next().as_deref()!=Some("--max") {return Err("RSS requires --max 6".into());}
            let l=args.next().ok_or("missing --max")?.parse()?;
            if args.next().is_some() {return Err("unexpected RSS argument".into());}
            timing::rss(&mode,m,l)
        }
        _=>Err("usage: typed_mixed_scale check --tier core|boundary [--evidence-dir NEW_DIR] | bench --workload m128|m16384 --evidence-dir NEW_DIR | --rss-mode compile-hold|reuse-drop|retain-one --m 16384 --max 6".into()),
    }
}
