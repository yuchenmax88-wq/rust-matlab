# Typed calc-v1 default command: independent synthetic acceptance

Only synthetic public inputs. The Python-standard-library oracle generates literal
binary64 words from exact rational decimal conversion and performs separate
round-to-nearest products and sums. Sparse fixtures use independent stable
ordinal duplicate reduction, zero dropping and column-order SpMV. No source
from MATLAB, private datasets, network requests, external dependencies, or
legacy executable comparisons.

After building the current default binary, run both gates:

    python -I -B validation/new-calc/run-calc.py target/release/ruat
    python -I -B validation/new-calc/calc-cap-supplement.py target/release/ruat

Use the actual .exe path on Windows. Exit nonzero if an acceptance fails.
The first gate covers 53 actual command invocations; the second adds 3
logical numeric-backing cap controls. The runner checks exact selected or
complete binding sets, raw bits, shapes, structured refusal and no fallback;
the workbench stdin route is also tested. It does not prove arbitrary source
language compatibility, platform GUI rendering, numerical performance, or
general unbounded scale.

Regenerate the independent source/reference tables in this directory:

    python -B numeric-source-reference.py > numeric-source-reference.check.json
    python -B calc-cases.py > calc-cases.check.json

Compare the generated files byte-for-byte to corresponding committed JSON.
Generators explicitly emit LF. To avoid PowerShell's native-command
redirection encoding transformations, execute regeneration from Python
using subprocess stdout opened in binary mode, e.g. from this directory:

    python -c "import subprocess,sys; f=open('calc-cases.check.json','wb'); subprocess.run([sys.executable,'-B','calc-cases.py'],stdout=f,check=True); f.close()"

A compilation/host-only example is not counted as actual default CLI proof.
