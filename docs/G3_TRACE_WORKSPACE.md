# Carry one trace without losing its engineering origin

The ordinary numeric workspace does not store units, record revisions or numerical verdicts. A column of 1.25 Hz and a column of 1.25 rad/s have identical numeric bytes. So do two identical traces from distinct revisions of a sensor record. Use this optional path when another engineer needs to know *which* column they received.

## Create, verify, calculate

```text
ruat workbench trace-workspace source.ruaw reading Hz trace-bundle
ruat workbench trace-workspace-check trace-bundle RESULT_ID reading Hz
ruat workbench trace-workspace-check trace-bundle RESULT_ID reading Hz --values-only detached.ruws
ruat resume detached.ruws
```

Supply an authored trace name and its exact declared display unit; no unit is inferred from numbers and no implicit conversion is performed. The first command reruns the locked equation and writes the exact original `source.ruaw`, `receipt.json` and a normal `values-only.ruws` with columns `time_s` and `value`. The last command opens those numeric arrays without running a historical script. To calculate explicitly, supply a script to `resume`.

**Sharing:** the bundle contains the *entire* original project, not a redacted trace. Attached workspace, embedded references, conditions and other source fields may be visible to the recipient. The check covers only the three named members; never trust additional files merely because they are in this directory.

Retain the first command's `result_id` separately from the bundle. The check reruns the complete model once and verifies the receipt and workspace bytes, selected name, unit and retained ID. A self-consistent new bundle or self-supplied ID does not verify an author's identity, endorse a reviewer, authenticate a source or change the recorded numerical status. Swapping byte-identical values-only files is not detectable or meaningful; changing the source or identity is.

## What the receipt means

- `source_id`: exact input bytes, including any existing workspace, comments, attachments, approved metadata and original file framing. There is no change to the v1/v2 workbench or numeric workspace formats.
- `run_id`: separately domain-tagged content address of the source, fixed solver/encoding contract, original numeric/reference outcome and the full *ordered* set of native time and output vectors. Original f64 bits (including the sign of zero) are encoded big-endian; vectors are hashed one at a time. Model simulation does not re-execute stored scripts.
- `result_id`: a different domain, binding run ID to the chosen output, exact authored unit, inferred quantity signature and saved numeric workspace. Equal-valued outputs of one run have different result IDs when their names differ. The contract identifies the numerical algorithm, not the executable build or machine.
- `selection`: the compiler's dimensions in kg, m, s, A, K, mol, cd order, plus the angle/cycle exponent pair and whether the temperature is an absolute point, a linear quantity or a legacy ambiguous K. It doesn't invent a difference the existing compiler cannot express. An authored output is not a claim about a physical terminal's positive orientation.
- The original report includes the model's selected parameter bindings (revision, source, conditions, review status). They cover the whole model, **not** a per-trace dependency proof. V2 review coverage refers only to the indicated records. Reviewer identity is not established by content equality.
- A successful comparison is scope-limited. The original exit policy is retained: 0 supported checks passed; 1 numerical failure with a complete report and bundle; 3 no check made, but the run completed. Exit 2 means invalid input, malformed reference, failed pin/replay or publication error; a failed new-file publication does not intentionally leave partial results. No crash-atomic directory guarantee.

## Scope and reproduction

This path handles workbench envelopes with a locked native `ruat 2` equation (source at most 8 MiB), one declared output at a time, with at most 100,000 samples per vector. The native workspace limit is 6 MiB and the receipt limit is 4 MiB. The ordinary simulation can still run 100,001 points where permitted; that does not permit exporting an array over its existing limit. The WASM bridge accepts the same explicit operation within its existing input bound, executes the model, and emits the receipt only. No browser UI, graph/physics import, general typed script array, external reference authentication or global engineering review is added.

After building an offline page, run `python3 validation/check_trace_lineage.py target/debug/ruat target/RUAT.html NEW_OUTPUT`. It uses independent mathematical/f64/SHA-256 references, real model/CLI invocations and emitted WASM in Node. It covers equal numeric data across units and revisions, named channels, temperature categories, angular integration, unchanged review coverage, publication failure and transport tampering, including equivalent but byte-distinct input/array spellings.
