# Native workbench: lock device parameters, not a list of circuits

`physical-project-pack-mixed` accepts an additional binding dialect within the unchanged private `.ruap 2` envelope. A native element's kind, name, ordered terminals, sensing terminals and attribute names define its keys. The engine derives them from the actual compiled physical components. It does not choose a netlist template by filename, number of components or device names. Computing a solution is still the job of the production native unified solver.

## One reproducible application

```sh
D=validation/fixtures/native_oriented_workspace
M=validation/fixtures/g2_mixed_m2
ruat workbench physical-project-pack-mixed "$D/m2.tsv" "$M/g2.physics" "$D/m2.lock" circuit.ruap
ruat workbench physical-project-save-as circuit.ruap copy.ruap
ruat workbench physical-project-inspect copy.ruap
ruat workbench physical-project-run copy.ruap new-results
```

Pack, inspect and save do not execute the model; only explicit run does. Numerical output remains unchecked (success exit 3). Sources can be removed after packing. A separately supplied observation is not an input. Existing project and result paths are never intentionally replaced.

The manifest begins with `ruat-mixed-bindings 2`, `profile native-oriented-scalars` and `solver native-unified-default`. The next two lines pin the exact ground and **sorted**, space-separated list of non-reference node labels. The remaining lines bind each compiled key to one distinct scalar record at one exact revision. See the [actual M2 map](../validation/fixtures/native_oriented_workspace/m2.lock). Each bound record must have a compatible non-affine unit and identical physical value in SI. Dimensionless discrete settings require literal unit 1; switch closed/open is 1/0. The exact authored database with provenance and review state is preserved; packaging does not authenticate an author or approve a record.

| Supported element | Fields (in addition to the directed terminal pair) |
|---|---|
| R | resistance |
| L, C | inductance and initial current; capacitance and initial voltage |
| Shockley diode | saturation current, thermal voltage, iteration limit |
| Independent sinusoidal current or voltage | offset and positive peak (electrical units), frequency (Hz or rad/s), phase (deg or rad) |
| Independent DC current or voltage | signed setpoint with units [A] or [V] |
| VCCS; VCVS | directed pair of sense nodes and transconductance [S]; or signed voltage gain [1] |
| Fixed or scheduled ideal switch | initial closed state; time and resulting closed state for **every** indexed transition |

Clock step and horizon are mandatory. The native parser must itself admit the circuit, and the existing envelope size and solver resource limits still apply. Any uncovered type, e.g. an unbound voltage probe, is refused instead of being skipped. Changing an electrical connection, reference node, control polarity, clock or scheduled event must agree with the stored mapping and records. Two consistent user-authored edits are *not* independently authenticated. The original M1-only dialect retains its exact admission, inspection and saved bytes. An older binary refuses the new dialect instead of silently opening it as M1.

## Linux evidence

Run `python3 validation/check_oriented_workspace.py NEW_RUAT BASELINE_RUAT` and `cargo test --locked --offline --test native_oriented_workspace --test v10_mixed_external_m2`. The baseline is the preceding M1-only candidate.

The switched M2 network has 13 distinct locks on a complete transient. Six independent CLI invocations use three grids (323/643/1283 times), reversed declaration order and two left-limit stops. All three reopened result files match the previous direct physics CLI byte for byte in each case. The checker compares all five oriented branches on every grid point with the [frozen independent M2 reference](../validation/fixtures/g2_mixed_m2/CONTRACT.md). The fine-grid state error is 4.226e−5 V-equivalent (max of voltage error and 10 ohm times current error), energy defect 1.801e−10 J. The contacts change current by 89.45 mA at closing and 50.81 mA at reopening. An additional shunt on the nonlinear M1 circuit is a composition smoke test, **not** independent numeric qualification for that third circuit.

This is an offline Linux file/CLI contract for a bounded device vocabulary. It is not validation of all networks, external measurements, physical/signal-graph coupling, arbitrary zero crossings, Windows, or MATLAB parity.

See the [field-coverage matrix and VCVS oracle](G3_NATIVE_FIELD_AUDIT.md) for the additional oriented voltage-source law and explicit graph-coupling boundary.

[Three-terminal reciprocal NPN locking](G3_NATIVE_BJT_PINS.md) adds the ordered C/B/E roles without changing Physics execution.
