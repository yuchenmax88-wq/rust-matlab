# Checking a native feedback result against a separately supplied numerical reference

A completed simulation and a checked comparison answer different questions. A previously sealed v3 feedback result can now be tested against a pinned numerical reference using the existing engineering project reference checker. The reference need not be another RUAT run. A comparison is a separate file; it never edits the engineering project, its original output, audit fields or its unchecked execution status.

## Offline example

With the C20 evidence archive unpacked, run the following commands on the included linear case (set the executable path as needed). The result pin identifies the v3 result; it is **not** the digest of the reference. These sample pins were registered before running the comparator. In your own workflow, obtain both expected identifiers from an independently controlled source, not from the file being checked.

```sh
RUAT=ruat
R=5abe732e92906f819cc3e7f2b0e21e5680f59627a0c67257261f427372a82d26
F=d91ebb3fe12222c56264e1bf091eb3bf6aa8c008978f80d328df389cac785b91
"$RUAT" workbench physical-project-feedback-compare originals/linear.ruaf "$R" references/linear.ruaref "$F" new.ruac
"$RUAT" workbench physical-project-feedback-comparison-report new.ruac "$R" "$F"
"$RUAT" workbench physical-project-feedback-comparison-waves new.ruac "$R" "$F" linear-waves.csv
```

The report/wave commands reopen the engineering result, recompute from its original locked inputs, revalidate the reference and regenerate the numerical report. No input files alongside the comparison are needed. Wave export returns the **native** values even if they differed from the reference. Existing workspace and XY plots do not change. Output targets must be new files.

| Exit | Meaning |
|---|---|
| 0 | All compared samples satisfy their channel's supplied tolerance. |
| 1 | A valid numerical comparison failed. The creation command persists the complete failure result so the discrepancy can be reproduced. |
| 2 | There is no valid comparison (for example, wrong pin, wrong direction or unit, nonmatching time axis, missing input or underlying solver error). No new output is published. |
| 3 | Original feedback command's unchecked execution, not a numerical verdict. |

## Scope and evidence

The reference contains the original external numeric table, its SHA-256, an author-specified projection revision, a projected SI waveform, per-channel tolerances, source/version/conditions, the native result identifier, and a frozen selection. Selection includes ordered terminals, signal role, unit, and which side of a tick was measured. Time must match element for element; neither interpolation nor implicit unit conversion occurs. The comparator checks the projected values; it does not execute the author's projection or prove its correctness. Recompute that projection independently when adopting an unfamiliar reference. Byte identity does not authenticate who supplied the file or constitute a signature. Sources and evidence are embedded; share the portable file only with people authorized to see both.

The four supplied inputs cover synthetic linear, diode, scheduled and multi-rate feedback projects (binding v8–11). They use independently evaluated linear state-space or nonlinear high-precision references for the sampled backward-Euler calculation. The continuous solution is a distinct numerical question. On these fixtures the four absolute bounds are 2e-10 V, 3e-10 A, 4e-10 W and 3e-12 J, each with zero relative tolerance. No physical measurement, real-device validation, author authentication, external GUI or MATLAB run is claimed. The included failure fixture disagrees by 20 mV at a single capacitor sample and retains that discrepancy on reopen.
