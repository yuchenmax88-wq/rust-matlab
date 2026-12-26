# First native sampled control / circuit feedback (private Linux candidate)

This pilot runs one closed loop, not two completed simulations joined on time. A stateless native proportional graph reads a capacitor voltage from the actual assembled circuit; its **typed internal gain output** commands the oriented independent voltage source of that same circuit. The recorded scope, report, CSV, reference and any external observations are never inputs. No new numerical solver, SPICE, MATLAB or network process is used.

## Reproduce

Use new destination names. Exit 0 means packed; a successful simulation exits **3 (unchecked)** and writes CSV. Exit 2 produces a diagnostic on stderr and no CSV. The reference checker is a separate decision about correctness.

```sh
D=validation/fixtures/g3_sampled_feedback
ruat workbench physical-project-pack-mixed "$D/plant.tsv" "$D/plant.physics" "$D/plant.lock" rc.ruap
ruat workbench physical-project-feedback-pack rc.ruap "$D/controller.graph" "$D/feedback.lock" sample.ruaf
ruat workbench physical-project-feedback-run sample.ruaf > trace.csv
```

The outer length-framed `ruat-sampled-feedback 1` saves all three assets with checksums: the existing versioned native physical project, the graph, and the directed bridge contract including a locked controller scalar database. Each original physical parameter, topology, clock and startup value remains locked by the nested project. Setpoint (V), period (s), and proportional gain (1) bind to three distinct exact revisions; their source, review and conditions are retained. The graph must match values, wiring, signs, clock and units. These private namespaces do not merge revision IDs. Loading compiles and checks the contract but does not advance either model. The old nested `native-unified-default` solver remains unchanged when run alone. **Only the new outer command** selects `native-unified-dense-be-zoh-1` for the joint run; no backend fallback.

## What happens at one tick

1. At startup, initialize the v2 MNA circuit using its authored independent source and capacitor voltage. On subsequent steps, advance the same MNA state with backward Euler, using the old held source through the end of the interval.
2. At a controller tick, read the pre-update oriented voltage across the marked capacitor. Supply it only to the validated graph input; advance the real graph by one published calendar boundary. Read the command from the committed internal port vector, before display conversions; no replay or formula bypasses graph execution.
3. Replace the drive branch's held voltage and solve the original MNA equations at that same instant using the existing storage-continuity event solve. The capacitor's oriented voltage is continuous; algebraic node potentials and capacitor/source current may jump. The right-hand reading is recorded, **including the terminal tick**. Between ticks the source does not change.
4. CSV reports time, tick, capacitor voltage, graph command, actual voltmeter difference at the source terminals, actual oriented capacitor branch current, and the pre-update capacitor/source voltages. On the basic fixture, the source changes from −0.5 V to 2.25 V at t=0, the capacitor stays at −0.25 V, and the right-hand capacitor current is 9.765625 mA.

## Scope and evidence

One finite ordinary real voltage signal in each direction; scalar P law; one measured capacitor, one independent voltage source, and a nonempty resistive network accepted by native v2. A hard source clamp directly across the sensor/other singular arrangements are not solvable as an independent state; the direct case has a named refusal. Graph algebraic loops, wrong orientation/unit, missing revision, unsupported solver/policy and external drive records are refused. Integer-aligned clocks only (exactly equal represented boundaries); up to 8,192 physical intervals, 2,048 control intervals, subject to existing work limits. No switched/discontinuous physical devices, arbitrary graphs, multi-controller interactions, PID history, RL, asynchronous clocks, GUI integration or general Simulink/Simscape co-simulation is claimed.

[Independent analytic contract](../validation/fixtures/g3_sampled_feedback/CONTRACT.md): four synthetic configurations × three clock refinements, 5,388 samples, including capacitor/source polarity and a second parallel resistor. On this Linux comparison, the maximum voltage discrepancy from the independently evaluated *discrete BE* solution was 6.67×10⁻¹⁶ V; the finest grid's maximum capacitor error against the *continuous* exact held-input solution was 0.660 mV. The first figure measures implementation agreement, not continuous-time accuracy. All 108 controller tick measurements had equal pre/post capacitor voltages. Nine ordinary graph / physics / locked project runs retained identical old output bytes. Windows and real hardware are not part of this evidence.

```sh
python3 -B validation/check_sampled_feedback.py NEW_RUAT C6_BASE_RUAT NEW_EVIDENCE_DIR
```

The [separate RL current-control profile](G3_SAMPLED_RL.md) adds a typed A→V transresistance controller and magnetic-energy checks. Neither profile supports stateful or asynchronous controllers.
