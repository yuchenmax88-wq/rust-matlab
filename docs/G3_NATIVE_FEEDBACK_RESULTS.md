# Portable native feedback result (candidate, Linux CLI)

A `.ruaf` source contains the physical deck and version-locked database, the controller graph, and the directed feedback lock. Version 2 of the **container** adds an explicitly produced simulation result; it does not change the equations, controller binding version, or the v1 source format. A single result file can be moved without its original directory.

## Try it

From the repository, using a built `ruat` and a fresh output directory:

```sh
f=validation/fixtures/g3_result_workspace
ruat workbench physical-project-feedback-capture "$f/switched.ruaf" "$f/switched.view" switched-result.ruaf
ruat workbench physical-project-feedback-report switched-result.ruaf
ruat workbench physical-project-feedback-workspace switched-result.ruaf result.ruws
ruat workbench physical-project-feedback-waves switched-result.ruaf waves.csv
printf 'stored = capEnergy + coilEnergy;\n' > energy.m
ruat resume result.ruws energy.m
ruat scatter "$(pwd)/waves.csv" comma header 1 2 s V
```

The four `physical-project-feedback-…` result operations return **3** on a successful unchecked simulation and **2** on input/solver/I/O failure. Exit 3 is not a failed write and not a pass certificate. `ruat resume` and `ruat scatter` return 0 for a successful computation. The native engineering JSON report contains up to 241 actual preview samples; full workspace vectors and the exported waveform contain every selected value and explicit timestamp. Scatter is the actual native plot **point** preparation API (no GUI or rendered-image claim).

## Contract and boundaries

* Supply one to twelve channels in `ruat-wave-selection 1`, followed by `ALIAS before|after ROLE BRANCH FROM TO SI_UNIT` lines and a final LF. `time_s` is reserved. Terminal pairs must match the exact locked branch direction; voltage is V(FROM) − V(TO), current is positive from→to, branch power is absorbed at those terminals. Physical voltage/current/power can be selected on either side of an event.
* `sampled-input` and `command` are actual held native graph values at the **after** side; they are not blindly resampled on non-control knots. `source-delivered`, `capacitor-energy`, and `inductor-energy` use `- - -` for the aggregate. Their units come from the role and must match exactly. Branches are selected from real native slots; calculated points are not inferred from displayed CSV.
* Supports the native bank of bindings v8–11; here the full end-to-end independent numerical evidence is for **v9 and v11**. Other feedback source formats keep their old operations. Existing physical/time/audit/solver limits are unchanged. Selection is 8 KiB maximum, native total workspace scalars ≤200,000, ≤100,000 per vector and ≤6 MiB per snapshot; stricter physical limits can reject first.
* The nested source, selection, run metadata and ordinary numeric Workspace are independently framed. Metadata includes exact source and selector byte CRCs, original graph and binding text, solver identifier, inspection of the locked physical parameter rows (unit/value/source/revision/conditions/review), directed channel role/unit/side and original unchecked status. Physical lock inspection is non-executing; the outer result was computed. No external files, network, signed-in service or execution of stored scripts are needed to reopen. The complete sealed database is embedded; **sharing the file also shares the original inputs and provenance**.
* Opening validates frame lengths and CRCs without evaluation. Explicit report/export reruns the original source and verifies canonical metadata and saved numeric workspace bytes before deriving a standard `Computation` from the saved workspace. A different valid implementation/platform can produce a last-bit difference and be refused: no claim of universal bitwise portability. CRC and same-engine replay are not signatures, an independent oracle, or tamper-proof identity. Self-consistently authored new projects are allowed. An independent physics reference is used only by the acceptance suite.
* Free-standing `.ruws` is the standard unitless numerical working copy; exporting it alone is **not** a transfer of the unit/port contract. The portable engineering result is the `.ruaf`. Waveform SI symbols can be displayed by other RUAT tools; do not infer continuous curves or integrate across an instantaneous jump from an interpolated preview.
* A failed capture leaves no half-file; existing destinations are not replaced. Failure is returned as a diagnostic, never a successful-looking result. Before and after denote positions on the native shared event calendar, not two independent simulation runs.

## Independent reproducible evidence

`validation/check_feedback_workspace.py` consumes the unchanged, high-precision `shunt-32.csv` from `generate_diode_reference.py` and `switched-2x3_32.csv` from `generate_multirate_reference.py`. Their exact hashes are pinned. The nonlinear case and the piecewise-linear switched multi-rate case exercise different physical equations. Tests verify 517 knots (three extra irregular switch instants), 10 selected channels each, units and port orientation, saved/reopened scalar vectors, a native workspace calculation of total stored energy, all 517 native XY points, and rejection of mismatched results or a solver failure after an otherwise valid prefix. No hardware measurement, MATLAB run, or native GUI validation is claimed.
