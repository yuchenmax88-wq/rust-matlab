# Explicit projected-defect native physical observations

This verifier derives from the independently frozen N2d6b CLI verification adapter. The only N2d6c comparator change selects --original-defect explicitly.
It reuses the authored R/V/I/VCCS/C decks, binary and text carriers, and
independent rational physical oracle in
[../native-vccs-physical](../native-vccs-physical/).
In particular the unequal-step and signed-absorption trajectories must
complete all three states in the new explicit policy; the explicit original comparator must retain its genuine Defect refusal after two states
with the original exact raw-stream hashes.

From the repository root, with the native physics feature enabled in the
actual executable (use the same feature configuration as the VCCS
verification), run:

```sh
python -B validation/native-projected-defect/verify_projected_cli.py \
  target/release/ruat \
  --validation validation/native-vccs-physical \
  --logs /tmp/native-projected-defect --scale range
```

Use a fresh log directory. The script checks the original independent
full-demand numerical cases on both carriers, actual schema 2 and schema
3 outputs, unchanged old refusals, strict energy/physical audits,
explicit policy markers, option conflicts, and (with `--scale range`)
a genuine 100,000-node equilibrium using bounded observation output.
`--scale all` requests all observations; `--scale none` omits that
scale case. The existing physical oracle's relative numerical comparison
is unchanged; zero reference values must remain zero. No new tolerance,
future-state guess, hidden fallback, MATLAB parity or universal solver
convergence claim is introduced. The projected flag remains an all/range alias for the default projected-direction policy; this historical verifier checks that alias and the original comparator. Unified default and live-series behavior are additionally verified by their current gates.

N2d9 direct-only extension: canonical diode physical evaluation is separately admitted in the native API; wire hosts explicitly refuse tag6 at Source/WireUnsupportedKind before output. No-diode comparisons remain frozen. This does not claim diode file transport.

N2d10: diode-aware truthful raw/selected output is now explicitly admitted. Historical direct-only wire refusal is no longer a current requirement; original no-diode exact checks remain, and the actual diode count/physical fields and acceptance now have their own independent checks.
