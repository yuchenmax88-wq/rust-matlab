# Native multi-rate ports in one feedback project (C17, private Linux candidate)

A physical-port clock need not be the controller's base clock. In the supplied switched example, a capacitor-voltage input samples every two base ticks; the inductor-current input every three. The first voltage source takes a new command every three ticks, the second every two. At 6T both inputs, both sources and both authored switches are due: the graph sees one physical left state, and there is only **one** physical right-side solve. At 5T no source or switch is due: the graph reaches a base observation boundary without re-solving or changing either source.

## Which clock and state are authoritative?

The **original native graph engine** already builds its own calendar and executes local holds, delays and discrete integrators on each block's period. Earlier feedback bindings required a common period for all registered state and refreshed all sources each graph tick. Version 11 opts into native multi-rate semantics without changing the old contracts, the public graph port types, or any MNA backend.

- Specify `profile sampled-native-multirate`, `clock phase-zero-native-holds-merged-events`, `plant timed-holds multiport`. Keep the private dense BE–ZOH solver lock and read-only external observation policy.
- Bind two to four oriented C-voltage/L-current sensors and two to four independent voltage sources. A sensor's zero placeholder must have **exactly one** graph consumer: its typed native hold. Each actuator must be bound to an actual voltage hold. Intermediate calculations may compose existing bounded scalar operations. Read-only memory probes remain internal, not physical inputs.
- Every hold, delay and discrete integrator requires its own database role `block.period` in seconds. Require a positive exact integer multiple 1..64 of the base period, zero phase, and at least two different **physical port** periods. End time is an integer number of base periods, not necessarily a multiple of each local period. Up to 2,048 base intervals. Enrollment verifies the original graph calendar and due predicate against this exact lattice, rather than snapping incompatible declarations to fit. The plant and authored-switch resource bounds still apply; zero to eight scheduled ideal switches. No measured trigger, asynchronous offset, continuous graph state, diode/switch mixture, user-defined rate transition, or arbitrary importer equivalence is implied.
- At a graph tick gather the left physical state once. Offer all raw values, but only an input's actual native hold may expose a new sample. Evaluate exactly one graph boundary. Read outputs, held observations and due flags **from that completed internal graph transaction**. Sources that are not due must retain their previous value. Commit all due voltage sources and time-authored switch transitions together; only their union invokes the native algebraic event solve. No graph transaction at a switch-only time. Capacitor voltage and inductor current remain continuous. A base tick may advance a local memory even if no voltage source is due. No second block scheduler, impulse model, or physics solver is used.
- Audit columns `sample_<branch>`, `update_<source>`, and `update_mem_<alias>_<unit>` are actual native local tick flags, not comparisons of whether a value changed. `input_<branch>_<unit>` is the held value downstream of the native sampler; the current physical state is separately available as `state_<branch>_<unit>`.

## What passed

Six primary cases, two circuit/control configurations × three grid sizes; 18 separately packed declaration-order and renamed-graph variants. Independent Decimal(80) references use schematic state equations, segmented matrix exponentials and a separately closed BE recurrence, not native trajectory inputs. The 2,703 distinct rows span 54 graph base ticks: zero sources due on 18, one on 24, both on 12. All 3 tested 6T double-source / double-switch coincidences were atomic. At the end of each case one source was due and the other retained its last command. Largest native–BE state difference: 4.61e−15 V / 5.20e−15 A. Finest grid vs independent continuous-interval reference: 0.07132 mV / 0.02967 mA; largest state jump ≤8.33e−17 SI, largest BE energy-identity discrepancy ≤5.66e−18 J.

Two extra boundary checks: a 64T source and delay updated once at t=0 during an eight-base-period horizon; a two-state controller combined a 2T integrator and 3T delay (5 and 3 actual local updates). Each local recurrence and its contribution to the real command were replayed from the actual sampled inputs; this latter check is conditional on those inputs, separate from the six independent closed-system references. The 37 refusals include nonzero phases, near-but-not-exact and >64× ratios, wrong/missing/duplicated role or unit, sensing/output that bypasses a hold, algebraic loop, resource exhaustion, incompatible initial conditions and late source/contact clashes. Nothing is published from a failed run.

## Run it

From a build of this candidate with its executable path in `B`:

```sh
F=validation/fixtures/g3_multirate
"$B" workbench physical-project-pack-mixed "$F/plant.tsv" "$F/plant.physics" "$F/plant.lock" new-plant.ruap
"$B" workbench physical-project-feedback-pack new-plant.ruap "$F/controller.graph" "$F/feedback.lock" new-controller.ruaf
"$B" workbench physical-project-feedback-run new-controller.ruaf > new-trace.csv
# The CLI returns 3 (unchecked simulation); numerical acceptance is separate:
python3 -B validation/generate_multirate_reference.py new-reference
python3 -B validation/check_multirate_ports.py "$B" "$PREVIOUS_V10_CLI" new-reference new-evidence
```

Candidate only; no Windows, MATLAB, speed or physical-device accuracy claim. Previous bindings do not silently acquire the new clock policy.
