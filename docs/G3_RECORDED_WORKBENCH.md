# Recorded observation workspace (experimental, synthetic only)

This is a read-only Workbench adapter, not a new simulation input. It accepts only the two already-deployed links for the synthetic RC capacitor C (positive N2, negative G): Vc_V to cap_voltage.in0, and IC_A to cap_current.in0. There is no alias by unit or channel label. The compiled observation graph and its actual incoming wire, directed physical source, catalog, rows and time axis are checked by the existing recorded-observation module on every open. The saved capture's original target graph is **not** the observer graph.

## Use on a trusted offline installation

The root binary is still std-only. The adapter is opt-in: build the ordinary ruat binary and the companion from tools/recorded-observation/view (both cargo build --locked --offline; run cargo from each crate's directory, so the isolated vendor config is honored). Install the two executables together in a trusted application directory. Pair only binaries built from the same reviewed source; sibling binaries are not authenticated at runtime. Never install the application in an untrusted writable data directory. The workbench does not use PATH, the current directory, or an executable or command specified by project files. Without the companion the new commands refuse before producing output; old workbench commands do not need it.

From tools/recorded-observation, using your trusted installation of ruat:

    ruat workbench observation-show authority/catalog-v2.tsv studied/g305multi/rc view/tests/links/matched-rc.ruaw view/tests/links/voltage.link
    ruat workbench observation-migrate authority/catalog-v2.tsv studied/g305multi/rc view/tests/links/matched-rc.ruaw view/tests/links/voltage.link new-voltage.ruobs
    ruat workbench observation-text authority/catalog-v2.tsv studied/g305multi/rc view/tests/links/matched-rc.ruaw new-voltage.ruobs

Show emits a self-contained static HTML table (no scripts/network/external assets); text prints provenance and the original CSV bytes. Use current.link for current. Both commands read the full capture and validate before emitting a payload. Open the optional .ruobs companion explicitly; no filename is used to infer input recordings, and ordinary .ruaw reads and saves never follow a sidecar. The WinForms source adds a separately selected read-only text dialog when the operator has installed the companion; this candidate does **not** build or certify a Windows package. No Windows, display rendering or accessibility acceptance was performed.

## Migration and recovery

The input v1 RUAT-OBSERVATION-LINK declaration remains byte-for-byte intact. Explicit migration derives a new v2 observation workspace: a literal version line, four catalog-certified digest lines (record.json, raw/result.json, raw/audit.csv, raw/waveforms.csv), a delimiter, and the unmodified pinned v1 link. The link itself identifies graph/port, physical source, unit, axis, output rows, and original captured project. Neither the .ruaw model nor any integration state is re-encoded. V2 has no executable fields or path references. Reopen must reconstruct exactly the canonical v2 bytes from the independently admitted recording and graph. Unknown versions, stale pins, swapped graph or channel, unsupported review state, and existing destinations fail. A bounded validated migration is published to a *new name* via the existing staging / sync / hard-link path. No in-place replacement or silent fallback; a filesystem without hard links can refuse. This is a sidecar, **not** self-contained capture persistence in the .ruaw envelope.

Synthetic records only, 201 original scalar/time pairs per channel, pending/unchecked, no native signal injection or model execution, no numerical alignment, comparison, or review promotion. Closed-form tests of the separate trusted synthetic fixture are not evidence that an external record executed. No general data-import claim.

## Reproduce

Run bash check-workbench.sh from tools/recorded-observation to build both binaries and exercise the actual public Workbench commands in a fresh installation; optional argument: absolute path to an unmodified baseline ruat binary for byte-identical old-project inspection. Run bash check.sh independently for the pre-existing adapter, catalog and typed contracts. No internet or credentials required. Use a fresh temporary directory for artifacts. This test does not run Windows, MATLAB, or private records.
