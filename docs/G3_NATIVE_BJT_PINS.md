# Three-terminal NPN in a native locked engineering project

The production physics-v2 engine already evaluates a reciprocal Ebers–Moll NPN by joining its three terminal currents into the same network residual as the surrounding components. The project envelope now locks its input facts rather than introducing a transistor-specific circuit or solve. The v1 physical language has a separate restricted DC grammar; this change is only for a v2 deck using the native-oriented-scalars profile.

Keys start with component name, **collector, base, emitter**, in that order, then `npn`, then one role:

|Role|Meaning|
|---|---|
|saturation-current|Shared transport saturation current in A, not a gain or current-limit specification|
|thermal-voltage|Voltage scale in V for both junction exponents; no temperature field or temperature law is implied|
|alpha-forward / alpha-reverse|Separate dimensionless common-base coefficients; not beta, percentages or angular quantities|
|max-newton-iterations|Existing effective positive-integer limit; authored override or native default 64, explicitly pinned even when omitted from the deck|

The numerical law uses VBE = VB−VE and VBC = VB−VC. Positive IC, IB and IE **enter** their respective pins; the audit reports VCE and VBE and all three signed currents. A C/E swap is not a spelling variant. Numeric revisions must reproduce parsed binary64 SI exactly; e.g. the nearest double to decimal 0.026 V differs by one ULP from converting binary64 26 mV. Use the same parsed value rather than widening tolerance at the revision boundary. Tolerances are used for *engineering comparisons*, not for silently accepting a different input.

Pack and relocate with the ordinary entry points:
```sh
D=validation/fixtures/g3_bjt_sources
ruat workbench physical-project-pack-mixed "$D/bias.tsv" "$D/bias.physics" "$D/bias.lock" bias.ruap
ruat workbench physical-project-run bias.ruap fresh-directory
```

A valid pack is **not a promise to converge**: when an input database and deck agree on an inadequate iteration budget or a bias outside the usable envelope, the direct and packed executions both refuse without producing a result directory. No synthetic record is promoted. Existing old workbench readers reject a new NPN-bearing asset rather than dropping its pins.

The [frozen independent reference](../validation/fixtures/g3_bjt_sources/CONTRACT.md) uses 52- and 77-digit bisection on base-node current balance. It covers forward active, saturation, cutoff, active operation after reversing C/E, common-mode shift with the emitter above ground, two parallel NPNs with different coefficients, and one swept bias. In all 14 workbench runs (including row permutations), check every sample against the frozen values, relocate and compare all outputs byte-for-byte with the pre-change direct CLI. Largest observed absolute differences were 1.57e−14 V, 8.89e−16 A, 6.64e−16 W and 1.33e−19 J. The changing-load energy comparison uses the frozen powers at the finite output samples, not a continuous-time integration claim. The existing field sweep now covers 68 lock rows across six fixture families and produces 536 refusals. Reproduce with:
```sh
python3 -B validation/check_bjt_workspace.py NEW_RUAT PREVIOUS_SINE_RUAT
python3 -B validation/check_native_lock_field_coverage.py NEW_RUAT
```

This does not add BJT temperature dependence, capacitances, charge storage, PNP, parasitics, measurement validation or graph-to-physics coupling. The [current-meter profile](G3_NATIVE_CURRENT_METER.md) binds sensor-referenced controlled sources separately.
