# Native field audit and loaded VCVS check

The production change adds one descriptor to the existing native-oriented lock: a VCVS, already supported by the unified physical engine. Its key is `ID:OUT+:OUT-:sense:IN+:IN-:voltage-gain` with a signed, scalar, dimensionless ratio in **literal unit 1**. The adjacent VCCS law uses a different key and Siemens. The code matches the actual compiled control law, not a printed gain or four labels guessed from a file. It does not change physical assembly or solve, or add a circuit template. The previous M1-only reader and previous oriented reader reject this new law. M1, M2 and legacy native projects retain their existing byte formats.

## Field coverage

Source of truth: the parsed physical model. The declared database revisions are **pins within that snapshot**, not authenticated approvals from outside.

|Parsed type|Directed identity and mandatory fields|
|---|---|
|Project clock and reference|exact ground, canonical complete set of non-reference nodes, time step [s], horizon [s]|
|R|name, ordered terminals, resistance [ohm]|
|L|name, ordered terminals, inductance [H], initial branch current [A]|
|C|name, ordered terminals, capacitance [F], initial terminal voltage [V]|
|Shockley diode|name, anode and cathode, saturation current [A], thermal voltage [V], Newton iteration limit [1]|
|Independent sinusoidal voltage/current source|ordered terminals, signed offset and positive peak (V/A), explicit frequency (Hz or rad/s), phase (deg/rad)|
|Independent DC voltage/current source|name, ordered terminals, signed DC setpoint [V] or [A]|
|VCCS|name, ordered output and sensing pairs, signed transconductance [S]|
|VCVS|name, ordered output and sensing pairs, signed voltage gain [1]|
|Ideal fixed/scheduled switch|name, ordered terminals, initial closed flag [1], **each** transition's ordinal, time [s] and new closed flag [1]; all scheduled entries required|

In the original scalar-only dialect, neither conditional current references nor scalar-free meter ports are represented. The [native meter profile](G3_NATIVE_CURRENT_METER.md) adds explicit current probes and their consumers; voltage probes remain outside it. Omitting a type is an explicit pack refusal. Device count scales within the existing bounded envelope; this does not promise semantic validation for all circuits. For every scalar we reject absent, duplicate, wrong-revision, wrong-dimension, altered snapshot value and changed native value, as well as an omitted revision record. Two devices with equal numeric values do not share a unique record implicitly. Reversing sense and drive independently must be observed; schedule state mutations may be rejected by the underlying native parser before binding.

The original three-fixture CLI mutation audit covers 35 actual scalar rows in three synthetic fixtures, 19 output/sensing inversions, 6 topology-header mismatches and 6 output collisions. In total 276 refusals without an overwritten model or partial output. This is evidence across the current field vocabulary, **not** exhaustive testing of all numeric values or node permutations.

## New numerical reference

See [first-party synthetic project and frozen contract](../validation/fixtures/g3_vcvs_transient/CONTRACT.md). A discharging sensing RC drives a second RC through an ideal negative-gain VCVS. Three cases cover no output shunt, an additional 500 ohm shunt and reverse sensing on that loaded circuit. A 64-decimal-digit analytical solution supplies each oriented voltage/current and exact loss/source integrals. All 9 reference digests were frozen before executing a RUAT case. The old execution path is a separate file-output comparison, not the independent oracle.

Across 12 Linux CLI calls (three grids and a fine-grid declaration permutation in each case), moving and reopening the project reproduces the old standalone solver's three outputs byte for byte. The finest grids had 1025 samples each. Worst fine-grid branch errors were 125.98 µV and 0.749 µA; worst net energy defect 6.78e−11 J. Opening the new files with the previous oriented reader was refused all 12 times. These are synthetic model checks, not measured hardware parameters or authority to promote review state.

Reproduce from repo root with two Linux binaries:
```sh
python3 -B validation/check_vcvs_workspace.py /path/to/new/ruat /path/to/previous-oriented/ruat
python3 -B validation/check_native_lock_field_coverage.py /path/to/new/ruat
```

## What this does not solve: physics/graph coupling

A `graph::Port` currently carries dimension, quantity kind and width. The graph document names a port via node ID, input/output side and numerical index; a running graph session records named sampled channels. A physical control law instead consumes an **oriented potential difference** at two mapped physical nodes, possibly requiring simultaneous algebraic consistency. A voltage-valued graph output is not automatically this physical terminal pair or an ideal current/voltage boundary condition.

Before any executable connection, define versioned endpoint identities, potential vs flow and direction, unit/shape and rate-domain conversion, exact sample/hold initialization and same-time event precedence. Assign algebraic-loop ownership, rollback semantics and error/no-publish behavior when either engine rejects the step. Prove them on an externally checked small closed loop, not only by matching units or file names. No such coupling, ghost component, signal injection or automatic graph execution was added here.

The [independent DC source increment](G3_NATIVE_DC_SOURCES.md) expands that audit to four fixtures, 43 scalar rows and 341 refusal calls.

For separate angle/frequency quantity kinds, aliasing and the extended 448-call field audit see [time-domain sinusoidal sources](G3_NATIVE_SINUSOIDAL_SOURCES.md).

[Three-terminal reciprocal NPN](G3_NATIVE_BJT_PINS.md) extends the supported vocabulary; voltage-sensor observations remain outside this profile.
