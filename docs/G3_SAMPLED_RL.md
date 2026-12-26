# Native sampled current control of an RL circuit

The private [sampled graph/plant project](G3_SAMPLED_FEEDBACK.md) now has a second, explicit profile. The control graph reads signed current in a physical inductor (A); its output in volts is applied to an independent voltage source. This is the same graph session, storage-continuity event handling, backward Euler / zero-order hold scheduler, terminal stamps, and dense Newton solve as the RC pilot. No RL transfer function, duplicate equation solver or external observation stands in for the plant.

## Run

```sh
D=validation/fixtures/g3_sampled_rl
ruat workbench physical-project-pack-mixed "$D/plant.tsv" "$D/plant.physics" "$D/plant.lock" series.ruap
ruat workbench physical-project-feedback-pack series.ruap "$D/controller.graph" "$D/feedback.lock" coupled.ruaf
ruat workbench physical-project-feedback-run coupled.ruaf > trace.csv
```

Use new output paths. Packing returns **0**, successful simulation **3 (unchecked)**, refusal **2** with stderr and no partial CSV. The final file does not depend on the input files after packing. The ordinary underlying physical project stays runnable and unchanged.

## What is locked

The outer envelope and the old voltage profile are unchanged. The new `ruat-feedback-bindings 2` profile is `sampled-current-RL-P`. It locks two **directions**: inductor current goes from its first named terminal to its second, and positive commanded voltage is from the first to the second source terminal. Wiring, setpoint (A), sample period (s), current and source orientation, transfer gain (literal signed V/A), and source/revision/review/conditions are checked against the nested source assets and controller database. The graph uses its pre-existing dimensional `gain` operation, e.g. `block p gain V 2.625 V/A A`. A signed V/A transfer coefficient is not enrolled as a passive ohmic component. Both observation ingress and a sparse backend substitution remain rejected. The old reader refuses the new profile.

The initial source is used for the physical consistency solve, not held through the first interval. At a tick, measure the **actual inductor branch-current coordinate** before changing the drive; commit the graph's sample; hold its command; then recompute terminal voltages and all algebraic quantities at the same time with continuous inductor current. Between ticks retain the drive and use the original MNA step. Rows include pre/post current, pre/post source voltage, left/right inductor voltage, right magnetic energy from the native physical ledger, and the control tick. The last row is also a right-limit sample. Example: at t=0 the series fixture keeps −87.5 mA, the drive changes from −0.3125 V to +0.7875 V, and the inductor voltage changes from +0.015625 V to +1.115625 V.

## Accuracy and limits

A separate [80-digit oracle and frozen contract](../validation/fixtures/g3_sampled_rl/CONTRACT.md) use an exact interval exponential and an independent discrete BE recurrence. Four series/shunted/orientation and signed-control fixtures at three time-grid refinements give 5,388 rows, 108 control boundaries. Maximum measured errors on Linux:

| What was compared | Maximum |
|---|---:|
| Current vs **continuous** exact reference, finest grid | 0.121 mA |
| Current vs **discrete** BE recurrence, all grids | 1.89 × 10⁻¹⁵ A |
| Any reported port voltage vs discrete reference | 8.36 × 10⁻¹⁵ V |
| Stored magnetic energy vs discrete reference | 6.19 × 10⁻¹⁷ J |
| Current change caused by an instantaneous drive update | 0 A |
| Absolute per-step signed magnetic-energy BE identity defect | 1.41 × 10⁻¹⁸ J |

The energy check includes BE's positive numerical dissipation term; it is not a claim that backward Euler preserves magnetic energy. This evidence covers one inductor, a nonempty resistive network, one independent voltage source, one stateless proportional control graph, and commensurate bounded grids. It is not a validation of arbitrary electrical topology, mixed RC/RL states, PI/PID state, asynchronous events, GUI behavior, or hardware. The [RC profile](G3_SAMPLED_FEEDBACK.md) still produces its original eight columns. Its 12 sample traces plus nine preceding ordinary workflows matched the pre-RL candidate byte for byte.

```sh
python3 -B validation/check_sampled_rl.py NEW_RUAT C7_RUAT NEW_RL_EVIDENCE
python3 -B validation/check_sampled_feedback.py NEW_RUAT C7_RUAT NEW_RC_EVIDENCE
```
