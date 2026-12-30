# Native physics viewer: public synthetic recorded fixtures
These are actual native schema2 outputs from independently authored synthetic circuits. Neither is a MATLAB comparison or proof of external numerical verification. Viewer imports recorded results; it does not run numerical simulations.
- rc.ndjson: exact previously published V2 output of R=C=1, current ramp, six scheduled states, independent nodal voltages [0,1,2,2.5,4,5.5] V and storage current 1 A. Producer proof from N2d4a O3 direct V2, published main6d37e445423a95490b63da11b7959118cc0287fa. Actual output SHA256 bbee22ed84429726790b482578f64e6203715baaeaf288f1fb0d207ed6539a55.
- resistor.ndjson: independently authored R=1 ohm driven I source, 18 actual Initial/BE states and exact voltage [0,2,-1,3,-2,3,-2,1,1,-4,4,-4,4,0,5,-5,2,0] V, source and resistor absorbed power x² W. Repeated maxima/minima exercise earliest-tie retention. Exact parent producer c156aca589e9cb8bb0607e958efb48f5303bf328 actually completed both carriers; binary source SHAabfbc277d019c88c95657e7b4f126a4823c18034195fa8b5b80babe6a1a0bbbc, output SHAa8c7041d81c312215c52c342f35b92fcd3c44385b2a5faf26d60dc64e986e276. This is separate from a dynamic capacitor RC synthetic test which genuinely refused at ordinal8; not a claim of complete dynamic simulation.
- smoke.mjs uses actual built dedicated Rust/WASM exports and these real local files, no duplicate schema/parser or network. Run node validation/native-physics-viewer/smoke.mjs target/native-physics-viewer.wasm after offline builder. The Rust integration test exercises the public pure preview on the same files.

## Reproduce the genuine source decks

The readable resistor.nvmna.txt deck is precisely the independently authored text carrier for the pure resistor series above; its SHA256 is 8bc42b0ef0af0bccf0ec36877694baa8ad615979bc55537a1ef552c70b2b9516. Run the native physics CLI with this text deck, --format text, --observe-all, and explicit V2 resource limits. The binary-carrier resistor.ndjson originally published here remains unchanged.

The storage-refusal.nvmna.txt deck is a different independently authored synthetic circuit with R=C=1, Initial/BE at integer times, prescribed nonmonotonic nodal voltages and current drive I(k)=2*x(k)-x(k-1). Its reference was frozen before execution (text source SHA256 baad7411fdb683c406ae01f1c80c238ec65c2400ed3aacfe45eb8ed5a7ce48b7). Actual parent c156aca589e9cb8bb0607e958efb48f5303bf328 refused the ninth target, ordinal8 at t=8 s, with native StorageLaw, accepted_prefix=8 and emitted_prefix=8, exit2 (both carriers). storage-refusal.ndjson is the exact actual text-carrier output, including only the eight genuine prior groups and no End frame. The viewer must label it incomplete; its independent first eight nodal/branch samples remain inspectable. This fixture deliberately preserves the real limitation; the viewer stage does not alter the solver or weaken its physical gate. No claim of complete dynamic RC execution or external verification.

The Linux quality job also runs the independent real Chromium browser-v.mjs
and browser-r.mjs gates against the generated standalone file. The CI-only
Playwright 1.62.1 package (Apache-2.0) is installed outside this project in
the runner temporary directory; no npm dependency ships with the viewer.
generate-scale.py is the unchanged independently authored native connected
ladder generator from N2d4a. Its 100,000-node native binary deck is 5,600,264
bytes with SHA256 2d5cb4732618783ebe022e497e3d917cda76eb5990acc017226cc6df3547d9de.
The runner verifies these bytes, runs the real native CLI once and feeds the
actual result to both browser checks. The expected selected endpoint voltages
1 V and 100,000 V, branch current 0 A and three complete equilibrium states
are independent of browser behavior. CI retains real logs even on a failure;
screenshots are taken only after the corresponding real browser assertions.
These are recorded playback/transport tests, not a nontrivial large
nonlinear solve or performance comparison.
