# Explicit projected-defect native physical observations

This verifier is the independently frozen N2d6b CLI verification adapter.
It reuses the authored R/V/I/VCCS/C decks, binary and text carriers, and
independent rational physical oracle in
[../native-vccs-physical](../native-vccs-physical/).
In particular the unequal-step and signed-absorption trajectories must
complete all three states in the new explicit policy; the unchanged
default policy must retain its genuine Defect refusal after two states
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
convergence claim is introduced. The projected policy is opt-in;
default and workbench-series behavior are not migrated by this test.
