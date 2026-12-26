# Native mixed physical workspace: original M1-only binding dialect

For the newer binding dialect derived from oriented components, see [Native oriented workspaces](G3_ORIENTED_WORKSPACE.md). Existing M1 files keep this original contract.

The private Linux CLI introduces a second **.ruap** envelope. It packs a database snapshot, a first-party native physics-v2 deck and twelve typed parameter bindings. It reuses the normal physics-v2 solver: there is no model generator, second solver, command from a project file or execution of external observations.

## Try it

From the repository root, using a built `ruat` in PATH and unused output names:

```sh
D=validation/fixtures/native_m1_workspace
S=validation/fixtures/g2_mixed_m1
ruat workbench physical-project-pack-mixed "$D/locked.tsv" "$S/case.physics" "$D/parameters.lock" experiment.ruap
ruat workbench physical-project-inspect experiment.ruap
ruat workbench physical-project-save-as experiment.ruap moved.ruap
ruat workbench physical-project-unpack-data moved.ruap copied.tsv
ruat workbench physical-project-run moved.ruap results
```

A successful run of this synthetic project returns **3** (unchecked engineering result), not 0. It writes the ordinary audit CSV, waveforms CSV and result JSON. Pack, inspect, save-as and unpack do not run the model. There is no need for neighboring files once the project is saved; unrelated sidecars are not used. New outputs cannot replace an existing destination. Earlier native passive projects still open as v1. V2 does not invent a missing legacy equation or silently convert one: `unpack-lock` for v2 is rejected; `unpack-data` returns the v2 database bytes unchanged.

## Admission and provenance

This profile tests a particular six-branch topology. R is connected X→Y. Rs and L are X→G, C and the Shockley diode D are Y→G. The VCCS F drives X→G with sense voltage Y−G. The actual parsed native component type and polarity must match, regardless of declaration order. Missing, additional, renamed or reversed devices or sense terminals are not admitted. There is no claim of general support for all equivalent node names, circuits, solver modes or topology transformations.

The oriented role map pins twelve distinct snapshot records by exact ID and revision: step and end time; inductance and initial current; shunt resistance; capacitance and initial voltage; diode saturation current, thermal voltage and iteration budget; series resistance; and controlled-source transconductance. Each must be scalar with an ordinary, compatible physical dimension and the same value in SI as the parsed native model. The iteration budget requires the literal dimensionless unit 1. Database source, conditions and review state stay as supplied. An exact revision in this self-contained snapshot is not proof of external approval or authenticity. The native solver is selected explicitly in the map; no alternate execution command is stored or accepted.

The text envelope starts with `ruat-workbench-physics 2` then has three length-delimited and CRC32-checked assets in order: `locked-database`, `native-physics`, `mixed-bindings`, followed by `end`. Checksum failure, unsupported version, missing or unused bindings, incorrect role, direction, units or values are failures, not conversions. CRC32 detects transport damage; it does not authenticate intentional changes. New parameter values can be represented with corresponding records, but numerical accuracy has only been checked for the frozen example and grids below.

## Reproduce the evidence

Run `python3 validation/check_mixed_workspace.py /absolute/path/to/new-ruat /absolute/path/to/baseline-ruat`. The two binaries let the test compare the reopened package with the baseline's standalone `physics` output. A separate oracle uses the frozen [M1 contract](../validation/fixtures/g2_mixed_m1/CONTRACT.md) and independent SciPy Radau/DOP853 trajectory. It is not a hardware measurement.

The 500-, 1000- and 2000-step grids were checked in both declaration orders, including the initial sample. All six relocated projects reproduced the corresponding three direct output files byte for byte. Across the 2001-point fine grid, largest absolute differences were 15.13 µV and 3.611 µA, maximum node balance residual 1.95e−15 A, and maximum energy defect 6.88e−11 J. The runner checks all branch channels, conserved quantities, refinement and explicit refusal paths. It does not qualify the Windows GUI, MATLAB interchange, general graph/physics connections, other nonlinear topologies, field measurements or a formal release.
