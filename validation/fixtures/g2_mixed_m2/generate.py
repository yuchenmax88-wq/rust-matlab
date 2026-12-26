"""Optional: regenerate the frozen SYNTHETIC reference on stdout (no RUAT input).
Only developers refreshing evidence need Python/NumPy/SciPy, not cargo test.
"""
import csv
import json
from pathlib import Path
import sys

import numpy as np
from scipy.integrate import solve_ivp
from scipy.linalg import expm

contract = json.loads(Path(__file__).with_name("contract.json").read_text())
C, L, R, Rd = [contract["parameters_SI"][k] for k in ("C", "L", "Rbase", "Rd")]
e1, e2 = contract["events_s"]
end, h = contract["end_s"], contract["step_s"][-1]
# Known before running RUAT: use an exactly representable binary nominal grid
# and insert each authored event explicitly. Coarser grids are nested subsets.
times = sorted([k*h for k in range(round(end/h)+1)] + [e1, e2])
assert len(times) == len(set(times)) == 1283
stops = [0.0, e1, e2, end]
exacts, fits = [], []
x = np.array([1.0, 0.0])
y = np.array([1.0, 0.0, 0.0])
for seg, (ta, tb) in enumerate(zip(stops, stops[1:])):
    on = seg == 1
    g = 1/R + (1/Rd if on else 0.)
    A = np.array([[-g/C, -1/C], [1/L, 0.]])
    exacts.append((A, x))
    x = expm(A*(tb-ta))@x

    def rhs(t, state, on=on):
        v, i, _ = state
        return [-(i+v/R+(v/Rd if on else 0.))/C, v/L,
                v*v/R+(v*v/Rd if on else 0.)]

    sol = solve_ivp(rhs, (ta, tb), y, method="DOP853", atol=[2e-14,2e-15,2e-18],
                    rtol=5e-13, dense_output=True)
    if not sol.success:
        raise RuntimeError(sol.message)
    y = sol.y[:,-1]
    fits.append(sol.sol)

writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(["time_s","closed","expm_V","expm_A","DOP853_V","DOP853_A","DOP853_loss_J"])
for t in times:
    k = int(t >= e1) + int(t >= e2)
    A, x = exacts[k]
    v, i = expm(A*(t-stops[k]))@x
    v2, i2, loss = fits[k](t)
    assert max(abs(v-v2), 10*abs(i-i2)) <= contract["criteria"]["odes_agree_Veq"]
    assert abs(loss-(C/2-(C*v*v+L*i*i)/2)) <= 1e-13
    writer.writerow([t, int(k == 1), v, i, v2, i2, loss])
