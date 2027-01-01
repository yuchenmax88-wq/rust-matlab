"""Generate a real connected Text4 scale input, independently of the Rust producer."""
import sys
from pathlib import Path
N=100000
with Path(sys.argv[1]).open("w") as f:
 def emit(s): f.write(s+"\n")
 emit(f"NVMNATEXT4 {N} {3*N} {3*N} 2 4 1 {N} 0\n[topology]")
 for k in range(N): emit(f"G {k} gnd")
 for k in range(N): emit(f"I gnd {k}")
 for k in range(N): emit(f"G {k} {(k+1)%N}")
 emit("[parameters]")
 for k in range(N): emit(f"{k} 1 S")
 for k in range(N): emit(f"{N+k} {0 if k%2==0 else 3} A")
 for k in range(N): emit(f"{2*N+k} 0.5 S")
 emit(f"[programs]\n0 {N} 2\n[driven]")
 for k in range(N,2*N): emit(str(k))
 emit("[knots]\n0 s 2 s\n[amplitudes]")
 for _ in range(2):
  for k in range(N): emit(f"{0 if k%2==0 else 3} A")
 emit(f"1 {2*N} 2\n[driven]")
 for k in range(2*N): emit(str(k))
 emit("[knots]\n0 s 2 s\n[amplitudes]")
 for _ in range(2):
  for k in range(N): emit("0.5 S")
  for k in range(N): emit(f"{'-0.5' if k%2==0 else '2'} A")
 emit("[targets]\n0 s 1 s 1 s 2 s\n[methods]\nInitial BE Event BE\n[transitions]\n2 1\n[guess]")
 for k in range(N): emit(f"{1 if k%2==0 else 2} V")
 emit("[end]")
