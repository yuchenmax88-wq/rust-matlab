# G2 M2: switched passive RLC transient (synthetic, private trial)

**Decision:** An offline Rust integration test is the release-gate *candidate*
for this one authored network. Six valid CLI runs return 3 (unchecked); the
gate, not the CLI, decides whether they agree with the external reference. A
seventh circuit asks for two conflicting switch states at one instant and must
return 2, report P_SWITCH_SCHEDULE and create no destination. This is not a
release approval, a measured device, an unrestricted switch model or a claim of
MATLAB equivalence.

## Evidence and reproduction

Run `cargo test --locked --offline --test v10_mixed_external_m2`.
No Python, external solver, network, or test-time reference generation is
used. The reference is synthetic SI data, not telemetry. Its columns identify
units. The source, case and thresholds were frozen before running the engine:
`contract.json` SHA-256
`863e7d9a328af45de7db48c67e17cbeab602fcdcd569224e9e02c80e6e42e329`.
The seven decks match the digests in that document. The original synthetic
evidence archive was
`203c992887f3f6015373ff2b868a040fb0e83d302aa02316f1c8b8c089c89d18`.
Gate ownership: engineering regression only; not reviewed real-world data.

The frozen `reference.csv` can be regenerated *independently* with
`python3 generate.py > /tmp/m2-reference.csv`, then compared with `cmp`.
The generator does not load RUAT, call the CLI, parse engine times, or read
engine results. Reference provenance: Python 3.12.16, NumPy 2.3.5,
SciPy 1.17.0; last column is the independently integrated resistor heat.
For each constant switch position, one solver exponentiates the two-state
linear system with state (capacitor voltage, inductor current). A second solver
integrates Kirchhoff's equations and Joule heat using DOP853. The independent
solvers agree to the frozen 1e-10 V-equivalent bound. After LF normalization
all fields of this reference also match the original frozen M2 evidence.
See SHA256SUMS for retained input and generator integrity.

## What the gate requires

- Independently construct regular power-of-two grids and explicitly insert the
  73.37 µs closing and 243.61 µs reopening. All 323, 643 and 1,283 time rows
  are checked. The two coarser grids are subsets of the fine grid. An endpoint
  agreed by the solvers cannot hide a missing event or a bad intermediate row.
- Check every node and oriented branch (C, L, Rbase, Rd, S), including mixed
  sign currents, instantaneous KCL, power and energy. Heat integration is
  split at each event using the conductance on the preceding interval.
  The state norm must improve by at least 1.5× on each grid halving.
- Compare the exact event rows to two separately simulated left-limit stops.
  Stored states and accumulated heat must agree while actual switch current
  must change by at least 25 mA. Reversing declaration order must preserve
  the sampled branch state.
- Deliberately corrupt inductor current, the post-event switch current and
  cumulative resistor heat. The checker must reject each for the intended
  reason, not just because the file fails to parse.

Limitations: one passive network, one finite schedule with two authored
time events. No arbitrary topology, zero-crossing detection, hardware,
performance guarantee, native Windows run or MATLAB comparison is inferred.
Production solver, standard-library dependency policy and license are unchanged.
