# Simultaneous sampled control of several voltage sources

The [included circuit](../validation/fixtures/g3_multiport/plant.physics) has a capacitor-voltage sensor, an inductor-current sensor, and two independent voltage sources. On the first tick, both sources change (−0.3125 → 0.515625 V and 0.375 → −0.365625 V). Neither change advances the controller a second time or overwrites the old state before the other measurement is read.

## Author and run

Use a native linear plant from [the multi-storage contract](G3_COMPOSABLE_LINEAR_PLANTS.md) with **2–4 different C-voltage or L-current sensors and independently 2–4 different DC voltage drives**. All voltage sources in the plant must be bound. Counts need not match. The [v8 manifest](../validation/fixtures/g3_multiport/feedback.lock) points each signed physical sensor at a separate, ordinary SI zero-constant graph input (V or A). Each internal graph output must be a distinct voltage-valued pin connected to an oriented source. Scope outputs, CSV files and external observers cannot become commands. The formats of feedback v1–v7 remain unchanged.

```sh
f=validation/fixtures/g3_multiport
ruat workbench physical-project-pack-mixed "$f/plant.tsv" "$f/plant.physics" "$f/plant.lock" plant.ruap
ruat workbench physical-project-feedback-pack plant.ruap "$f/controller.graph" "$f/feedback.lock" closed.ruaf
ruat workbench physical-project-feedback-run closed.ruaf > trace.csv
```

Both pack operations return 0; a complete synthetic trajectory returns 3, not a validation certification. A rejected operation returns 2. Source order in the manifest is not an evaluation schedule. Pins are bound by physical label and ordered canonically to make traces comparable.

## What happens at a tick

1. Finish the incoming physical step, or at time zero initialize all physical storage from its locked record. Read the entire sensor bank from that one state.
2. Install all sensor values, advance the **same native graph session exactly once**, and collect all actuator outputs and optional graph-memory observations from that one successful calendar event.
3. Write the complete command bank to the circuit's actual source stamps and run **one native MNA event-consistency solve**. The currents and algebraic voltages may change; every physical capacitor voltage and inductor current stays continuous. Hold all commands across subsequent native BE steps until the next tick. There is no interval after the last tick.

Every actuator must depend structurally on some sensor; together their dependency cones must include every sensor and every active graph block. This is not a proof that every input affects every output or that a system is stable or controllable. The existing bounded block/units/clock/role and revision rules still apply. A cycle formed only by ideal voltage sources or a capacitor clamped by a chain of voltage sources is refused. Other inconsistent constraints can be discovered by the native solver at run time. No impulses, artificial shunts, new circuit-specific integration algorithms or different sparse solver are used.

CSV `input_<device>_<V/A>` is the actual **sample held by the graph**, not a fresh reading at each physical substep. `command_`, `applied_` and `before_` source columns follow the complete source bank. Every storage device exposes instantaneous state and its pre-update value, including unmeasured devices. Left/right power and total stored energy are native circuit readings; selected controller memory is read-only.

## Measured evidence

[Independent reference and circuits](../validation/fixtures/g3_multiport/CONTRACT.md): concurrent mixed V/A loops, including series-connected ideal voltage sources and coupled multi-branch three-port circuits with reversed directions. Four circuits × three grids gave 5,388 rows and 108 sample boundaries; **every source changed at all 108 boundaries**, and there were no jumps in 270 individual storage boundary pairs. Every package was rerun after input/output declarations were reversed and again after renaming all blocks and permuting the declarations and wires. Corresponding CSVs were byte-identical. Compared to an independently closed 80-digit BE reference, observed maximum state and command errors were respectively 5.13e−15 in the relevant unit and 6.28e−15 V. Finest errors against the independent continuous-plant matrix exponential were 0.0902 mV and 0.0460 mA. Power-balance residual ≤1.12e−16 W; BE work/energy residual ≤4.66e−18 J. Eighty-one negative configurations were refused, including a disconnected actuator, signed-unit mismatch, source cycle and excessive work.

[Independent rectangular and maximum-size cases](../validation/fixtures/g3_multiport/RECTANGULAR.md) additionally exercised **2→3, 3→2 and 4→4**. Each ran in original, reversed and renamed form, 257 rows per nominal case, with no storage jump and maximum discrete deviation ≤2.36e−16 SI for states and ≤3.34e−16 V for commands. A 2-input case still advances its third, unmeasured physical state. These supplemental circuits used one physical grid; they do not extend the main refinement claim.

Reproduce the suites separately with `python3 -B validation/check_multiports.py CURRENT_CLI PREVIOUS_V7_CLI NEW_OUTPUT_DIR` and `validation/check_multiport_arity.py` with the same argument pattern and a distinct output directory. The independent analytical solvers are **validation only**. This is synthetic Linux evidence for bounded, single-clock passive electrical networks: no nonlinear devices, asynchronous coupling, real equipment, MATLAB/Windows verification or large-system throughput claim.
