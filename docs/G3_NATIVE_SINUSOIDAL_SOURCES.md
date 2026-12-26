# Native project locks for independent time-domain sinusoidal sources

The engine already implements both source laws in unified physics v2. A packed project now pins the four physical parameters of each oriented source. No source was converted to a table, sequence of constant sources or second solver.

|Native scalar role|Accepted record meaning|
|---|---|
|offset and peak|Signed DC offset and **positive peak** in the electrical unit, amperes or volts; the peak is not RMS or peak-to-peak|
|frequency|One revision in explicit Hz (SI prefixes allowed) or literal rad/s. The existing conversion must reproduce both cyclic Hz and the angular coefficient used by the solver. Bare 1/s is not a source-rate declaration.|
|phase|One revision in literal deg or rad, converted to the initial phase in radians; not an untyped dimensionless number.|

Keys include the name, two ordered terminals, law (`current-sine` or `voltage-sine`) and parameter. Positive current enters the FROM terminal; source voltage is FROM minus TO. Absolute output step and stop time are separately pinned. The existing rule rejects a phase increment over 0.05 rad per output step, even if both the requested larger step and its revision match. Inspecting or relocating the project does not run it. The preceding workbench reader refuses projects that require these new laws.

Two binary64 subtleties matter for interoperability between record units: 240 and its adjacent larger rad/s value round to the same Hz; 47 and its adjacent larger Hz value round to the same angular coefficient. Both mismatches are refused. Conversions need not be bit-exact inverses at every point; a caller can retain the original unit and value. The shape and SI/signed semantics of existing ordinary scalar locks are unchanged.

## Run a checked example

```sh
D=validation/fixtures/g3_sine_sources
ruat workbench physical-project-pack-mixed "$D/mixed.tsv" "$D/mixed.physics" "$D/mixed.lock" ac.ruap
ruat workbench physical-project-run ac.ruap fresh-results
```

The model includes a 47 Hz, 30° voltage excitation and a 240 rad/s, −0.75 rad current excitation, each with a nonzero offset, feeding a dissipative RC load. Explicit successful execution returns 3 (unchecked); this procedure does not approve a database record or an engineering result.

The [independent reference contract](../validation/fixtures/g3_sine_sources/CONTRACT.md) predates the candidate runs. A 55-decimal-digit complex exponential expansion solves the RC equation and integrates all source/loss cross terms and capacitor startup analytically. The four CSVs are stored as bounded gzip fixtures with frozen **uncompressed** hashes. Replay needs only the Python standard library; regenerating the independent reference uses mpmath outside the application.

Run `python3 -B validation/check_sine_workspace.py NEW_RUAT PREVIOUS_DC_RUAT`. Four circuit/connection cases × three grids plus fine-grid permutations give 16 relocated workspaces, each of which reproduces the previous standalone physics CLI's report, waveforms and audit exactly. In the 1025-point cases, worst absolute errors were 18.46 µV, 0.0776 µA and 2.77e−10 J net-energy residual. The family-specific activity adds 10 refusals (including aliasing guard for an overly large step and coincident rounded frequency coordinates). The combined field-coverage check now exercises 57 scalar rows across five fixture families with 448 refusals. These synthetic cases do not qualify arbitrary bandwidths, phasor/FFT analyses, imported sources, hardware, closed-loop graph coupling, Windows, or MATLAB.
