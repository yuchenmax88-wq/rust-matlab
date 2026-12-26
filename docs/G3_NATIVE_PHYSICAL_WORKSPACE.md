# Native physical workspace, format 1 (private Linux candidate)

This path is for a **native, runnable physical deck**, not a recording imported for display. The standalone `.ruap` file contains the unmodified bytes of three first-party assets: a model-only v1 Workbench envelope with a `ruat 2` locked equation, a native `ruat-physics 1` deck, and an explicit branch-to-record map. It does not include paths, command lines, logs, observations, reference trajectories or numerical approval. Opening, inspecting, migrating and exporting the old envelope do not simulate a model.

### Run the synthetic RC example

From the repository root, use a new output directory:

    mkdir output
    ruat workbench pack projects/rc-locked.ruat output/input.ruaw
    ruat workbench physical-project-migrate output/input.ruaw validation/fixtures/locked_native_rc/circuit.physics validation/fixtures/locked_native_rc/branches.lock output/rc.ruap
    ruat workbench physical-project-inspect output/rc.ruap
    ruat workbench physical-project-save-as output/rc.ruap output/rc-copy.ruap
    ruat workbench physical-project-unpack-lock output/rc-copy.ruap output/original.ruaw
    ruat workbench physical-project-run output/rc-copy.ruap output/results

Only the last operation runs the standard Physics solver, explicitly, using the native deck from the file. The standalone physics command and the project command use the **same** parser, solver and new-only result publisher. A successful computation without a numerical reference exits 3 (unchecked); this is not an error or automatic review. The three outputs are waveforms.csv, audit.csv and result.json. A 5 V step, 1 kΩ and 1 µF fixture is compared with the ideal closed form by the external test, not by changing the file's status. Generic v1 workbench commands do not open the new composite, and existing .ruaw files and their framing are unchanged.

### Bindings are checked against parsed components, not names alone

`ruat-branch-bindings 1` starts a bounded plain-text map. Each subsequent row consists of six space-separated fields: component, positive endpoint, negative endpoint, parameter kind, equation alias and exact catalog ID@revision. V/R/L/C primary values must be mapped for **every** component; every compiled, locked alias must occur. More than one component may share a locked alias. The direction, device class, dimensional unit and value converted to the core's SI representation must agree with the locked snapshot, without tolerance. The original catalog rows, evidence flags, provenance and conditions remain visible through the existing input inspector. Nothing confers approval on an authored record; the integrity check is not a signature or a new trust source.

The first format accepts version-1 native independent constant voltage, passive R/L/C statements and explicit topology/time only, within the existing Physics constraints. Time grid, integration method, wire topology and initial conditions remain properties of the deck, **not** catalog-locked parameters. Equal primary values do not prove that arbitrary old equations and physical models have equivalent trajectories. Both documents are retained; there is no automatic equation-to-network translation, execution of the old equation, inferred graph binding, external signal injection, comparison, or general physical-network promise. Native GUI and MATLAB execution are not part of this acceptance.

### Storage and replay

Header: `ruat-workbench-physics 1` and LF. In order: `locked-workbench`, `native-physics`, `branch-bindings`. Each asset is preceded by `role byte_count crc32\n` and followed by LF. Count is canonical positive decimal; CRC is eight lowercase hex digits, standard CRC-32/ISO-HDLC of the original UTF-8 payload bytes (accidental corruption detection only). End is literally `end\n`. Bounds: 256 KiB old envelope, 64 KiB native deck, 8 KiB map, 32 locked aliases, bounded outer overhead. A future version, unsupported role, partial/duplicate/trailing frame, inconsistent branch, missing revision, changed checked value or existing destination fails. Validly edited source plus recomputed CRC is still **local authored data**, not authenticated metadata. Use a trusted and stable local directory. The new-only save/export paths will not replace a file and require hard-link support.

    cargo test --locked --offline --test native_physics_workspace
    python3 -B validation/check_native_workspace.py target/debug/ruat /absolute/path/to/unmodified-baseline-ruat

The black-box test uses Python's independent CRC implementation, moves the project away from its inputs, places a deliberately invalid unrelated sidecar beside it, and runs from the new standalone file. It compares every voltage/current sample with a closed-form RC solution and the oriented component audit and byte-compares the whole result triple with the old standalone CLI. The non-run Workbench physical-project commands never invoke the physical solver.

### Not yet accepted

Next, extend typed locks to *version-2 mixed* devices and to every relevant initial state, timing/solver setting and parameter, with frozen end-to-end external reference **and** conservation/audit evidence. A separate change must define graph/physical signal semantics before either can drive the other. Release and Windows UI integration remain independently gated.
