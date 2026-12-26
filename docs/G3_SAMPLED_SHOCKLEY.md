# A native Shockley junction inside a sampled multiport circuit

The [example circuit](../validation/fixtures/g3_diode_bank/plant.physics) places a diode across a capacitor. A more revealing test places one diode between a storage node and a controlled source: at a command change, **diode current can change immediately while capacitor voltages and inductor currents cannot**. The run measures both sides of this transition.

## Run

```sh
f=validation/fixtures/g3_diode_bank
ruat workbench physical-project-pack-mixed "$f/plant.tsv" "$f/plant.physics" "$f/plant.lock" plant.ruap
ruat workbench physical-project-feedback-pack plant.ruap "$f/controller.graph" "$f/feedback.lock" closed.ruaf
ruat workbench physical-project-feedback-run closed.ruaf > trace.csv
```

Successful packs return 0. A complete synthetic run returns 3 and a CSV. A refused run returns 2 without a partial trajectory. Successful packaging does not guarantee a consistent initial state or eventual convergence.

## Domain and meaning

Version 9 of the sampled binding uses `profile sampled-shockley-multiport` and `plant shockley multiport`. It extends [the v8 simultaneous bank](G3_SIMULTANEOUS_MULTIPORT.md) with **1–8 native two-terminal, fixed-temperature Shockley junctions**. Each junction's anode and cathode are locked in order, with its own saturation current (A), thermal-voltage parameter (V), and Newton iteration budget. The existing guarded model evaluates I=Is·expm1(Vd/NVt). No series resistance, dynamic junction capacitance, charge storage, avalanche, BJT or switch model is implied. V8 remains strictly linear.

The native graph reads the same left state for all its V/A inputs, advances once, and updates all voltage drives together. The very same unified MNA handles consistent ICs, nonlinear event solves preserving every storage state, and positive-time backward Euler steps. There is no replacement diode formula or topology-specific nonlinear solve in the execution bridge. Convergence, device envelopes, damping, matrix rank and work limits remain the native solver's responsibility.

Each junction contributes signed anode–cathode voltage, forward current and absorbed power on each side of the step. Aggregate junction power is separate from ohmic loss and energy storage. Source delivery balances resistor, diode, capacitor and inductor power. The trace also reports cumulative native Newton iteration, evaluation and line-search backtrack counts. A zero backtrack count does not imply an extra solver, or that all future systems converge.

## Independent checks

[Pre-registered cases and gates](../validation/fixtures/g3_diode_bank/CONTRACT.md) cover forward/reverse operation in a shunt, driven-rail paths, and opposing orientations of a bridged C/C/L network. The independent state-coordinate BE solver iterates to residual ≤1e−35; it does not call native stamps or read native trajectories. The continuous plant is approximated, not called exact: 54-digit RK4 at 512 and 1,024 substeps per control sample closed two separate loops, with a maximum difference of 4.21e−17 SI for states and commands on the comparison grid.

Four circuits × three native grids, plus reordered and graph-renamed packages, produced 5,388 nominal rows and 108 sampling boundaries. All 270 storage boundary pairs remained continuous. The finest native step differed from the continuous reference by at most 0.0946 mV and 0.0478 mA. Maximum BE differences were 1.31e−15 in the respective physical state units; native per-junction V/I/power differences were ≤2.00e−15 V / 4.03e−16 A / 1.54e−16 W. Network power balance residual was ≤1.27e−14 W; the BE dissipative energy-identity residual was ≤4.93e−17 J. These are synthetic checks, not accuracy specifications for measured equipment.

Separate source-clamped probes ran at initial normalized biases +39.9 and −199.5 and compared branch current to the independent isothermal law. Another case enrolled eight junctions. These measurements at particular admitted biases are not proof for arbitrary bias, device conditions or domain boundaries. Fifty-three refusal cases include an exhausted iteration cap, physically inconsistent capacitor ICs, excess work, illegal card/port revisions, extra devices, and out-of-envelope targets. A delayed two-input circuit finished its first 33 rows with source commands 0.264063 and 0.247561 V. When extended to the following tick, its independently predicted 0.608696 V exceeded the junction's 0.4 V limit; the whole run returned no CSV. Its native diagnostic was failure to find a residual-decreasing Newton step, not a fabricated certified out-of-range classification. The inconsistent capacitor IC case likewise produced a native singular-matrix diagnostic.

To regenerate the references: `python3 -B validation/generate_diode_reference.py NEW_REFERENCE_DIR`. To exercise the CLI: `python3 -B validation/check_diode_ports.py CURRENT_CLI PREVIOUS_V8_CLI REFERENCE_DIR NEW_OUTPUT_DIR`. Linux synthetic evidence only; no sparse-backend qualification, measured diode fidelity, Windows/MATLAB comparison or throughput claim.
