use ruat_recorded_scalar_probe::{Current, MAX_BYTES, Quantity, Series, Voltage};
use std::io::{self, Read, Write};
fn emit<Q: Quantity>(data:&[u8], rows:bool)->Result<(),String>{
    let s=Series::<Q>::parse(data).map_err(|e|format!("invalid {e:?}"))?;
    let mut out=io::BufWriter::new(io::stdout().lock());
    if rows {
        writeln!(out,"{}",Q::HEADER).map_err(|e|e.to_string())?;
        for p in s.samples() {
            writeln!(out,"{},{}",p.time().text(),p.value().text()).map_err(|e|e.to_string())?;
        }
    } else {
        writeln!(out,"explicit-observed-seconds {} {} {} structure-only unchecked",Q::KIND,Q::UNIT,s.samples().len()).map_err(|e|e.to_string())?;
    }
    out.flush().map_err(|e|e.to_string())
}
fn run()->Result<(),String>{
    let mut args=std::env::args_os().skip(1);
    let mode=args.next(); let kind=args.next();
    if args.next().is_some(){return Err("unexpected arguments".into());}
    let rows=match mode.as_deref().and_then(|x|x.to_str()){Some("tokens")=>true,Some("inspect")=>false,_=>return Err("expected tokens or inspect".into())};
    let mut data=Vec::new();
    io::stdin().lock().take((MAX_BYTES+1) as u64).read_to_end(&mut data).map_err(|e|e.to_string())?;
    match kind.as_deref().and_then(|x|x.to_str()){Some("voltage")=>emit::<Voltage>(&data,rows),Some("current")=>emit::<Current>(&data,rows),_=>Err("expected voltage or current".into())}
}
fn main(){if let Err(e)=run(){eprintln!("refused: {e}");std::process::exit(2);}}
