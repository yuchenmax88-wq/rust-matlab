# One typed graph-port interface, not one controller profile per algorithm

Version 6 of the sampled binding links an **authored, native discrete graph** to an RC, RL, or capacitor-voltage-sensed RLC plant. Choose a signed state measurement and an oriented independent voltage source, designate a graph input placeholder and one live internal V output. No block name, gain count, controller topology or derived control equation is hard-coded. The existing native graph evaluates the authored edges, units, memory and schedule; the existing unified MNA enforces storage consistency after the source step and advances with BE under zero-order hold. A successfully packed file is not an initial consistency or stability certificate.

| Manifest entry | Meaning |
|---|---|
| `plant RC capacitor-voltage`, `plant RL inductor-current`, `plant RLC capacitor-voltage` | Precise existing native plant scope and sampled quantity. |
| `sense BRANCH POS NEG -> INPUT` | Inject the signed native state before each graph sample into an ordinary scalar zero-constant placeholder of the correct unit. |
| `drive OUTPUT -> SOURCE POS NEG` | Use the committed, internal V output slot after graph evaluation. A scope cannot be the source. |
| `period id@revision` | Fixed common period in seconds, existing lattice/end/resource limits. |
| `parameter ID.FIELD id@revision` | One distinct DB scalar for every value, gain, memory IC and saturation bound. Record conditions begin `role=ID.FIELD; ` followed by applicability text; the clock uses `role=clock.period; ...`. A matching number/unit under an unrelated role is rejected. Record, source, conditions and review remain in the packed assets, not an authenticated measurement. |
| Optional `observe ALIAS MEMORY` | Up to 8 distinct, active native delay/integrator outputs. Read-only `mem_ALIAS_UNIT` columns, sorted by alias; held between ticks. No external observations can drive the plant. |

Complete [relocatable synthetic fixture](../validation/fixtures/g3_graph_ports/feedback.lock) and [authored graph](../validation/fixtures/g3_graph_ports/controller.graph).
```sh
f=validation/fixtures/g3_graph_ports
ruat workbench physical-project-pack-mixed "$f/plant.tsv" "$f/plant.physics" "$f/plant.lock" plant.ruap
ruat workbench physical-project-feedback-pack plant.ruap "$f/controller.graph" "$f/feedback.lock" closed.ruaf
ruat workbench physical-project-feedback-run closed.ruaf > trace.csv
```
Pack succeeds with 0. A successful synthetic run emits CSV and returns 3. Failure returns 2 with no partial trajectory. Physical columns retain the chosen plant's original schema; without optional observations, re-enrolled P and PI graphs produced the old physical columns byte-for-byte.

**What can compose.** Within 32 scalar blocks: constants, explicit signed gains, sums, unit delays, discrete integrators, saturation, scopes. Exact ordinary canonical signal units: V, A, V/s and 1; supported explicit gain-unit literals: 1, V/A, 1/s, V/A/s. Scalar gain shorthand means unitless. Each delay/integrator uses the sole control period and signed locked initial state. At a sample each memory publishes its previous queued value; all new memory inputs are calculated from that common snapshot, not evaluation order. At the terminal sample there is no future physical interval. The compiler uses the native typed graph and scheduling diagnostics; it additionally verifies the sensor placeholder, actuator port, reachable active subgraph, exclusive parameter roles and observer boundary. Algebraic loops are refused; loops through genuine memory are legal. The graph must have a structural dependency from measurement to drive, **not** guaranteed dynamic sensitivity: a synthetic all-zero-gain graph passes and correctly produces zero drive.

**What was demonstrated.** [Independent exact/BE plant and controller oracle](../validation/fixtures/g3_graph_ports/CONTRACT.md); [individual memory-slot prediction](../validation/fixtures/g3_graph_ports/MEMORY_CONTRACT.md); [actual CLI replay](../validation/check_graph_ports.py). RC/RL two-tap FIRs, clipped autoregressive controllers, and a two-memory error-plus-integral graph were each exercised at three resolutions: 15 trajectories, 6,735 rows and 135 sample boundaries. Renaming every block and reversing declaration/wiring order produced 15 different packages with byte-identical corresponding traces. At every tick and substep, optional real memory outputs matched independently reconstructed stored errors, clipped prior commands and integral contributions (max absolute SI deviation 4.11e−15). Discrete plant state errors ≤1.52e−15 in respective V/A; drive ≤6.72e−15 V; max observed storage jump zero. Finest continuous-state errors ≤0.0780 mV or 0.120 mA. Five preexisting native fixture graphs re-enrolled without changing their physical trace columns. Fifty-six refusal/mismatch cases include source-role substitution for two equal-valued gains, illegal combinational cycles, disconnected controllers, and invalid observation ports.

Not a guarantee for arbitrary block libraries, vector or asynchronous control, anti-windup, stability, controllability, arbitrary physical networks, real-device fidelity or MATLAB compatibility. Synthetic Linux only.
