# Authored switch events and a sampled control graph (C16, private Linux candidate)

A switch event between two controller ticks changes the physical trajectory, **not** the control graph's memory. At a coincident clock tick, the graph reads the physical arrival state; the next topology and the entire voltage-source vector become visible together. The test at 0.03125 s switches two contacts while both source voltages change. The same rule is used at the final timestamp.

## Accepted inputs and clock

Bindings v10 explicitly select `sampled-scheduled-multiport`, `native-unified-dense-be-zoh-1`, `merged-calendar-read-left-commit-right`, read-only external observations, and `plant scheduled-switches multiport`. The sealed oriented native plant admits only resistors, capacitors, inductors, the 2–4 bound independent voltage sources, and 1–8 ideal switches with authored schedules. At least one resistor and the selected storage branches must exist. There must be 2–4 distinct registered capacitor-voltage / inductor-current sensors. The manifest locks each switch's ordered terminals, initial state and every transition's time and new state against the install-independent database snapshot; external drawings and graph outputs cannot drive switch states.

1. Compute the original dense MNA consistent initial state. At times after zero, advance native backward Euler once from the previous right state to this time's physical **left** limit, under the previously held drives. The integration interval is shortened at off-grid events, without shifting the declared controller clock.
2. At original graph ticks, read **all** inputs from this single left state, advance the native graph **once**, then collect all outputs. At other times the graph is not called. Held samples, commands and reported graph memory remain unchanged.
3. At ticks or switch transitions, solve **once** with the existing native `Method::Event`, retaining every capacitor voltage and inductor current while computing algebraic variables under **all** new topology states and voltage drives. Never run an intermediate topology. Read the reported switch states, oriented branch voltages/currents and powers separately on the left and right sides. On ordinary grid-only points there is no Event solve.

Times coincide iff they are equal as parsed SI binary64 values. Off-grid time points are not snapped or epsilon-coalesced. Limit: at most 8193 distinct merged knots; adjacent times separated by less than declared plant step / 1024 are refused, rather than taking ill-conditioned, nearly zero-duration BE steps. Older bindings keep their old fixed-grid iterator, bounds and output schema. The native matrix work limit and trace-byte guard can reject smaller runs. A rejected candidate returns no partial CSV. The clock and bounds are local to this new contract. No event detection, switch control port, impulse dynamics, arbitrary multirate operation, nonlinear mixed switching, or real-device validation is claimed.

## Evidence

The standalone synthetic reference in [fixtures](../validation/fixtures/g3_scheduled_bank/CONTRACT.md) uses the two schematic state equations, not RUAT stamps. Decimal(80) computes a matrix exponential for continuous intervals and a separate backward-Euler recurrence. Both systems close their own sampled control loop; one does not consume the other's sampled commands.

Two different source networks (independent rails; stacked/reversed ports), three grids, 18 independently repacked graph/netlist/binding-order variants, 2,712 non-duplicated output rows. Of 42 actual switch instants, 18 share a tick and 24 do not; all 18 coincident instants include **two** simultaneous switch transitions and **two** changed voltage commands. Six terminal rows perform the final commands and switching. The 54 actual controller advances and 78 event solves match the independently merged calendars; 156 pre/post stored-variable pairs change by at most 5.56e-17 in their SI units. Maximum error vs discrete reference: 4.88e-15 V and 9.77e-15 A (storage); switch-branch discrepancy 2.33e-14 V and 5.81e-15 A. Finest state's maximum error vs continuous reference: 0.07941 mV and 0.04068 mA. Worst BE energy identity discrepancy: 7.28e-18 J.

A separate transfer contact selects between two unequal sources: the two schedules and both drive changes coincide; exchanging contact declaration order preserves the entire output. Actually overlapping the source contacts is refused. An independently switched fault on tick 3 would clamp an already-charged capacitor: a 34-row prefix succeeds, and a 67-row counterfactual with the last offending closure omitted ends at −0.15708 V. The failing candidate returns native `P_SOLVE_RANK` and emits no waveform. These show why sequential contact changes or zeroing storage state are incorrect. The 8-contact case admits eight changes at one instant; 41 rejections cover wrong profile/role, inconsistent constraints, non-increasing/after-end/too-close times, bounds, and unsupported devices. The oversized 129-event synthetic input first hits the packet or native line-size budget; this is not an observation of the parser's later transition-count diagnostic.

## Reproduce without remote services

From a release build of this candidate (set `B` to its absolute CLI path) and an empty output directory:

```sh
F=validation/fixtures/g3_scheduled_bank
"$B" workbench physical-project-pack-mixed "$F/plant.tsv" "$F/plant.physics" "$F/plant.lock" new-plant.ruap
"$B" workbench physical-project-feedback-pack new-plant.ruap "$F/controller.graph" "$F/feedback.lock" new-control.ruaf
"$B" workbench physical-project-feedback-run new-control.ruaf > new-trace.csv
# Exit 3 is the ordinary unchecked-simulation exit. Check the trace independently:
python3 -B validation/generate_scheduled_reference.py new-oracles
python3 -B validation/check_scheduled_ports.py "$B" "$PREVIOUS_V9_CLI" new-oracles new-evidence
```

This candidate is not a Windows/MATLAB comparison, a performance result, a release, or a change to any published backend or solver tolerance.
