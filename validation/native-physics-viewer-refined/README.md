# Refined recorded native physics viewer: public independent regression

**Provenance:** actual optimized parent `6413deebfcf36b0577985c309da873bd5639e629` (tree `ba071838857058efc17f2dfd008ec043df12ab22`) native CLI, independently validated by the synthetic Fraction/reference and actual-output checks in `validation/native-physics-refined` (`verify_cli.py`, `reference.json`, `fixtures`, `generate_scale.py`). No real customer or MATLAB data. Recorded evidence is not authenticated physical correctness; neither viewer solves nor verifies the model.

The six small distinct schema3 source recordings here contain both actual RC18 carriers, a ramp, a real ratio refusal and exterior refusal, and a genuine connected 100,000-node model observed only in the two-index range 99999..100000 (5 accepted states, 10 reported values). The actual all-observation 86MB recording is deliberately not committed. Old schema2 RC/resistor/storage-refusal recordings reside in the sibling public viewer directory unchanged. SHA256, exact selected samples/units/time/value bits and summary fields are frozen in cases.json. The dynamic RC repair is ordinal8, first owner [15,9], final owner [18,10], signed/defect bits 3cb0000000000000, scale bits 3cc8000000000000, threshold bits 39e8000000000000, eligibility64. The genuine cut before/after evidence and after StateEnd checks counts commit with the actual completed state, not when the evidence frame merely appears. The deliberate defect mismatch is an invalid mutation of that actual raw input, not a claimed genuine solver result. Its expected typed refusal is frozen.

**Fixture layout:** the shared RC text record lives at validation/native-physics-viewer/refined-rc.ndjson (also used by the Rust resource test). The exact existing sibling V2 files are not duplicated. All script paths are relative to the supplied cases.json. No private paths or network runtime dependencies.

Run after offline viewer build:

```sh
node validation/native-physics-viewer-refined/verify_wasm.mjs target/native-physics-viewer.wasm validation/native-physics-viewer-refined/cases.json
node validation/native-physics-viewer-refined/verify_browser.mjs target/NativePhysicsViewer.html validation/native-physics-viewer-refined/cases.json target/viewer-browser-proof/refined-v
```

Browser script uses CI-only pinned Playwright 1.62.1 via PLAYWRIGHT_MODULE and CHROMIUM_PATH already selected by the existing browser gate. Real Chromium context is offline, real standalone file chooser and actual canvas, exact recorded V/A bits, incomplete and rejected states, delayed File.slice stale-generation test, invalid/clear reset. Screenshots follow actual assertions; browser-result.json is produced only after all checks complete. No fake screenshots. Node WASM tests all 15 cases at 7 and 65536 byte partitions, 5 actual cuts and 1 deliberate mutation, exact raw SHA and summaries, sticky terminal and input/viewport cap reset.

Minimal CI add both commands to the existing Linux actual Chromium block after the original V/R browser invocations (use the existing failed flag and proof directory). Existing native producer validation already executes the independent scale-range generator/CLI, and frozen scale-range here is actual parent evidence; no second giant all-observation generation needed for this new dual-schema smoke. Continue independent existing V2 regression unchanged.
