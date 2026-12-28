#!/usr/bin/env python3
# Mechanical Rust rendering of approved independent literal JSON fixture.
import json
import sys
from pathlib import Path
j=json.loads(Path(sys.argv[1] if len(sys.argv)>1 else Path(__file__).with_name('fixtures.json')).read_text())
files=['limits_a','status_a','mode_a','meminfo_a','meminfo_b','mode_b','status_b','limits_b']
def spec(x):
    if isinstance(x,str):return 'Input::Bytes(b'+json.dumps(x)+')'
    if 'read_error' in x:
        v={'Missing':'NotFound','PermissionDenied':'PermissionDenied','Io':'Other','Interrupted':'Interrupted'}[x['read_error']]
        return 'Input::ReadError(ErrorKind::'+v+')'
    return 'Input::Padded(b'+json.dumps(x['prefix'])+','+str(x['total_bytes'])+')'
def fact(x):
    if isinstance(x,str):return 'Fact::'+x
    return 'Fact::Known('+str(x['Known'])+')'
def hint(x):
    if isinstance(x,int) and x<=4294967295:return 'Fact::Known('+str(x)+')'
    return 'Fact::Unknown'
def expected(x):
    return ('LinuxObservationV1 { facts: EnvironmentFactsV1{observation_id:123,'+','.join(
        k+':'+fact(x[v]['fact']) for k,v in [
        ('address_remaining','address'),('process_group_remaining','process_group'),('commit_remaining','commit'),
        ('physical_available','physical'),('disk_available','disk'),('workers_available','workers')])+
        '}, evidence:LinuxProbeEvidenceV1{'+','.join(k+':Reason::'+x[k]['reason'] for k in
        ['address','process_group','commit','physical','disk','workers'])+
        ',std_worker_hint:'+fact(x['std_worker_hint'])+',cgroup_ancestors:0,full_hierarchy:false}}')
header=r'''//! Mechanical actual child adapter of independent literal JSON SHAa3dcb269... .
use super::*;
use std::io::{Cursor, Error, ErrorKind, Read};

#[derive(Clone,Copy)]
enum Input { Bytes(&'static [u8]), Padded(&'static [u8],usize), ReadError(ErrorKind) }
struct Case { name:&'static str, inputs:[Input;8], hint:Fact<u32>, expected:LinuxObservationV1 }
struct BadRead(ErrorKind, usize);
impl Read for BadRead {
    fn read(&mut self,_:&mut [u8])->std::io::Result<usize>{self.1+=1;Err(Error::from(self.0))}
}
struct Fixture { case:&'static Case, step:usize }
impl Source for Fixture {
    fn read<'a>(&mut self,file:ProcFile,buf:&'a mut[u8],cancel:&AtomicBool)->Result<&'a[u8],ReadFailure>{
        assert!(matches!((self.step,file),(0,ProcFile::Limits)|(1,ProcFile::Status)|(2,ProcFile::Mode)|(3,ProcFile::Meminfo)|(5,ProcFile::Meminfo)|(6,ProcFile::Mode)|(7,ProcFile::Status)|(8,ProcFile::Limits)), "read order {} step{}",self.case.name,self.step);
        let idx=if self.step<4 {self.step}else{self.step-1};
        self.step+=1;
        match self.case.inputs[idx] {
            Input::Bytes(b)=>read_bounded(&mut Cursor::new(b),buf,65536,cancel),
            Input::Padded(b,n)=>{
                let mut x=vec![b'X';n];x[..b.len()].copy_from_slice(b);
                read_bounded(&mut Cursor::new(x),buf,65536,cancel)
            }
            Input::ReadError(kind)=>{
                let mut reader=BadRead(kind,0);
                let result=read_bounded(&mut reader,buf,65536,cancel);
                assert_eq!(reader.1,1,"no retry {}",self.case.name);result
            }
        }
    }
    fn worker_hint(&mut self)->Fact<u32>{
        assert_eq!(self.step,4,"std hint order {}",self.case.name);self.step+=1;self.case.hint
    }
}
#[test]
fn independent_43_literal_proc_cases(){
    let mut workspace=vec![0xe1u8;1048576];
    let cancel=AtomicBool::new(false);
    assert_eq!(CASES.len(),43);
    for c in CASES{
        workspace.fill(0xe1);
        let mut source=Fixture{case:c,step:0};
        let report=sample_with(&mut source,123,&mut workspace,&cancel).unwrap_or_else(|x|panic!("{}: {x:?}",c.name));
        assert_eq!(source.step,9,"{} complete read sequence",c.name);
        assert_eq!(report,c.expected,"{} exact report",c.name);
        println!("FIXTURE_OK {}",c.name);
    }
}
const CASES:&[Case]=&[
'''
lines=[header]
for c in j['cases']:
    lines.append('Case{name:'+json.dumps(c['name'])+',inputs:['+','.join(spec(c['inputs'][f]) for f in files)+'],hint:'+hint(c['inputs']['std_hint'])+',expected:'+expected(c['expected'])+'},')
lines.append('];\n')
Path(sys.argv[2] if len(sys.argv)>2 else Path(__file__).with_name('child.raw.rs')).write_bytes('\n'.join(lines).encode('utf-8'))
