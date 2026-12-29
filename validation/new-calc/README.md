# Historical bounded typed calc oracle and explicit sparse quarantine

Only synthetic public inputs. The Python-standard-library oracle generates literal
binary64 words from exact rational decimal conversion and performs separate
round-to-nearest products and sums. Sparse fixtures use independent stable
ordinal duplicate reduction, zero dropping and column-order SpMV. No source
from MATLAB, private datasets, network requests or external dependencies.

The original 53-case source/reference table records the former bounded dense
and sparse typed default route. The dense default route has been retired in
favor of the resource-backed native runtime. The 40 historical dense cases
remain reference mathematics; they are **not** a gate for the new default
source syntax. The 13 explicit NVCOO sparse cases remain a current independent
quarantine gate, with no automatic dense fallback.

After building the current default binary, run:

    python -I -B validation/new-calc/run-calc.py target/release/ruat --sparse-quarantine-only
    python -I -B validation/new-calc/calc-cap-supplement.py target/release/ruat
    python -I -B validation/native-constructors/public-smoke.py target/release/ruat

Use the actual .exe path on Windows. Exit nonzero if a gate fails. The first
runner explicitly reports 13 current sparse cases and 40 retired dense
default cases; the second checks the independent 0/7/8-byte native scalar
owner boundary with zero external payload. The third is a public native
source-constructor smoke, not an independent numerical qualification. The
current native V/R suites are additional gates. No gate proves arbitrary
MATLAB source compatibility, GUI rendering, numerical performance or
general unbounded scale.

Regenerate the historical independent source/reference tables in this directory:

    python -B numeric-source-reference.py > numeric-source-reference.check.json
    python -B calc-cases.py > calc-cases.check.json

Compare the generated files byte-for-byte to corresponding committed JSON.
Generators explicitly emit LF. To avoid PowerShell's native-command
redirection encoding transformations, execute regeneration from Python
using subprocess stdout opened in binary mode, e.g. from this directory:

    python -c "import subprocess,sys; f=open('calc-cases.check.json','wb'); subprocess.run([sys.executable,'-B','calc-cases.py'],stdout=f,check=True); f.close()"
