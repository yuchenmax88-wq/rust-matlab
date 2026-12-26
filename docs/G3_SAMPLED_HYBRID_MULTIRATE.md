# Experimental native hybrid multirate feedback (binding format 12)

This explicitly versioned profile composes the existing native MNA/Backward-Euler model, Shockley junctions, sealed voltage source ports, prescheduled ideal switches, and phase-zero multi-rate graph holds. It is not an automatic upgrade of formats 1–11 and not a general Simscape or arbitrary hybrid-network claim.

Use the exact binding header:

```
ruat-feedback-bindings 12
profile sampled-native-hybrid-multirate
solver native-unified-dense-be-zoh-1
clock phase-zero-native-holds-merged-events
external-observation read-only
plant hybrid-timed-holds multiport
```

Both 1–8 native Shockley junctions and 1–8 native prescheduled ideal switches must be present. Existing R/C/L and sealed independent voltage drives, directed sensor/actuator bindings and graph hold constraints continue to apply. Old junction-only and scheduled/multirate-only binding profiles still refuse the other device category. No BJT, current source, asynchronous event, unknown topology, or foreign code execution is added. No matrix, Newton, calendar, event, work, audit, or port cap is increased. The same native stamps and one event right-side solve at the union of due actuators and switch changes are used; storage is continuous at the joint event.

The synthetic acceptance deck is in `validation/fixtures/g3_hybrid_multirate`. The independent Decimal80 validation script `validation/check_hybrid_multirate.py NEW_CLI BASELINE_CLI NEW_OUT` explicitly constructs a two-state backward-Euler residual, solves the monotone scalar equation by bisection, independently applies the two sensor/actuator clock rates and memory, and compares native left/right audit rows. It checks two diode orientations, three plant grids, three authoring orders/renames, exact clock masks and counts, state, source, switch and junction values, storage jump and power/energy identities; old crossed-mode refusal is checked on both actual executables. This is a discrete equation and event-contract oracle, not continuous convergence, real measured component data, or broad compatibility. No claim of speed advantage.

Initial Linux development candidate focused eight native tests and six synthetic oracle cases (18 packages, 2,712 unique reference rows) pass. A subsequent independent audit confirmed the discrete cases, and result seal/reopen/replay plus late ideal-clamp failure tests pass. Linux default full quality passed 627 tests, 0 failed, 2 ignored, with 49 independent acceptance checks and Node/WASM offline checks; debug information was disabled for build-space constraints, release optimization unchanged. Feature, broader negatives, Windows and continuous convergence remain separate gates before release.
