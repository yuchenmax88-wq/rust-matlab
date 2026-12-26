# Close a native discrete controller around a multi-storage electrical network

A voltage measured across one capacitor can drive a source while every *other* capacitor voltage and inductor current remains a live state. Version 7 enrolls a linear plant by its device classes and signed ports, not by recognizing a ladder, bridge or number of storage elements. It uses the [same graph compiler and controller runtime as v6](G3_COMPOSABLE_GRAPH_PORTS.md) and the original dense native MNA, Newton event consistency and backward Euler stamps. No second circuit solver is used in the run path.

## Build and run the two-capacitor example

From a source checkout with a built `ruat` on PATH:

```sh
f=validation/fixtures/g3_linear_port
ruat workbench physical-project-pack-mixed "$f/plant.tsv" "$f/plant.physics" "$f/plant.lock" plant.ruap
ruat workbench physical-project-feedback-pack plant.ruap "$f/controller.graph" "$f/feedback.lock" closed.ruaf
ruat workbench physical-project-feedback-run closed.ruaf > trace.csv
```

The packs return 0; a complete synthetic run returns 3 and writes CSV, not a production-validation certificate. A refused run returns 2 and writes no partial CSV. The packed file is relocatable. Its internal, revision-locked description identifies the plant/graph, directed sensor and actuator, electrical and controller scalar records, period, applicability and source. No file from an external observer supplies the control input.

## What is accepted and when

* `ruat-feedback-bindings 7`, `profile sampled-linear-graph-ports`. Select `plant linear capacitor-voltage` (V) or `plant linear inductor-current` (A), exactly one such branch and its two terminals, and one voltage-valued graph output bound to the sole independent DC voltage source. A passive linear plant needs at least one resistor and the nominated type of storage. Multiple unmeasured C/L branches and arbitrary interconnections within the native limits are permitted, not guaranteed solvable. Do not enroll a directly voltage-clamped capacitor, including a non-sensed one.
* Existing controller unit and cycle checks, scalar role locks, optional read-only graph memories, and integral common grid still apply. Nonlinear devices, fixed or event-driven switches, current sources, multiple inputs/outputs and asynchronous time bases are outside v7.
* On arrival the nominated signed physical state is read. On a common tick the native graph reads its previously committed memory and returns one voltage; this is applied to the native source. The native event solve recomputes algebraic quantities while holding **every** capacitor voltage and inductor current. The voltage is then held through the next BE step. The final tick has no following interval. There is no impulse/hidden shunt or tolerance relaxation for inconsistent ideal constraints.
* CSV includes signed measurement, commanded/actual source, both sides of each state update in lexically ordered device-label columns, total capacitor/inductor energies (J) and two branch-power ledgers (W). An unmeasured state is visible for audit, not a second feedback signal.
* A successfully packed file can still fail the native initial/event solve. The native bounded dense solve-work, time/step and report-size checks remain in effect; this is not an unbounded or sparse-scale performance claim.

## Independent evidence

[Four authored cases and equations](../validation/fixtures/g3_linear_port/CONTRACT.md) use three circuit topologies: a two-capacitor resistor ladder; two inductor branches sharing a source-side resistor; and a branched two-C/two-L bridge exercised with different signed sensor, source polarity, parameters and initial conditions. Each case used three physical grids. Native solutions for both original and declaration-reversed files were tested independently against an 80-decimal augmented matrix exponential and a separate BE recurrence; each reference closed its own sampled controller loop. Energy and source/ohmic power did not use runtime outputs as reference inputs.

Across the 12 original runs: 5,388 waveform rows, 108 ticks, 324 individual storage-state boundary comparisons; the 12 reordered runs repeated the checks. Maximum difference from the signed BE state reference was 5.13e−15 in the respective SI unit. No state jump was observed anywhere. Finest-grid maximum error versus the continuous plant was 0.182 mV or 0.117 mA. Power balance residual was at most 2.23e−16 W; the maximum BE work-minus-storage-minus-numerical-dissipation residual was 5.03e−18 J. These numbers describe these synthetic cases, not all networks.

[Replay](../validation/check_linear_ports.py) with current CLI, immediately prior v6-only CLI and a new output directory. Fifty refusals include a clamp on a non-sensed capacitor; contradictory capacitor ICs and an isolated nonzero inductor current (native rank error **at run**, not packing); extra sources and exceeded native work budget. The six preceding feedback interfaces retain their own format/CSV. No Windows, MATLAB, measured device data or performance comparison was used.
