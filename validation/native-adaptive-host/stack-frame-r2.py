#!/usr/bin/env python3
"""Inspect actual x86-64 Debug ELF stack allocation prologues.

Reports fixed software stack allocations from sub rsp and Rust stack-probe
loop span sub r11 (not added again for loop's 4096-byte sub rsp).
Does not include pushes, return address, dynamic calls, or OS/runtime stack.
Not a total call-chain peak or RSS measurement.
"""
import re
import subprocess
import sys
from pathlib import Path

binary=Path(sys.argv[1])
symbols={}
for line in subprocess.check_output(["nm","-C","--defined-only",str(binary)],text=True).splitlines():
    if re.match(r"^[0-9a-f]+ [tT] ",line):
        addr,_,name=line.split(" ",2)
        symbols[int(addr,16)]=name
proc=subprocess.Popen(["objdump","-d",str(binary)],stdout=subprocess.PIPE,text=True)
frames=[];addr=None;amount=probe=0;lines=[]
def finish():
    if addr is None:
        return
    name=symbols.get(addr,"?")
    selected=re.search(r"::(?:advance_native_mna_adaptive_be_controller_v1|advance_adaptive_inner|trial_native_mna_adaptive_be_v1|advance_and_emit|run_native_physics_adaptive_observation_v1|initial_and_begin|decide|validate_start|run_inner_adaptive|emit_state|lower_step)$",name)
    paid="controller::paid::<" in name and "::{closure#" not in name.split("controller::paid::<",1)[1].rsplit(">",1)[-1]
    if selected or (paid and amount+probe>1000):
        frames.append((amount+probe,addr,name,lines.copy()))
for line in proc.stdout:
    label=re.match(r"^([0-9a-f]+) <.*>:$",line)
    if label:
        finish()
        addr=int(label[1],16);amount=probe=0;lines=[]
        continue
    if addr is None or len(lines)>=40:continue
    lines.append(line.rstrip())
    if "sub" in line and "%r11" in line:
        m=re.search(r"\$0x([0-9a-f]+),%r11",line)
        if m:probe=int(m[1],16)
    if "sub" in line and "%rsp" in line:
        m=re.search(r"\$0x([0-9a-f]+),%rsp",line)
        if m:
            width=int(m[1],16)
            if not(probe and width==4096):amount+=width
finish()
assert proc.wait()==0
for size,address,name,lines in sorted(frames,reverse=True):
    print(f"{size:7} bytes {size/1024:8.1f} KiB 0x{address:x} {name}")
    # Print actual initial prologue, not unrelated code.
    for line in lines[:16]:print(line)
