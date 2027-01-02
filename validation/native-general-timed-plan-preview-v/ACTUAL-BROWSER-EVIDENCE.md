# Actual Chromium offline viewer acceptance (N6a7d2)

Exact tested commit `b19b34c8086be338a7632bb9ca52a16a7206a8ef`, [GitHub Actions run 53219405817](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53219405817), successful `native-general-viewer` job `164806211605` and artifact `18433332472`. Google Chrome 159.0.8154.112. Actual artifact ZIP 5,161,685 bytes, SHA256 `a65f90f6c68d3331c300aabec7b1b209be399aa44143863cc7ac77807a3deb73`. Actual 12 full file-input browser cases, 8 independent prefix/truncation/mutation cases, verified valid schema6→8→6 and schema7→8→7 reset, deterministic cancellation during actual second input slice and stale-generation guard; zero external HTTP requests and page errors. Both actual WASM V45 and typed-leaf/resource R passed in the same job. Earlier schema7 browser gate also passed on exact same commit. The standard Windows/Linux and opt-in jobs are separate; no claim of their completion at the time of evidence publication.

These screenshots are the unmodified bytes of the downloaded artifact, not mockups. Source uses real synthetic engineering input and actual solver recordings; no private MATLAB data.

| Raw artifact path | Published image | SHA256 |
|---|---|---|
| `browser/general_long-0-ordinal.png` | [image](../../docs/assets/native-general-viewer-long-ordinal.png) | `bfa1c69482779ca48d9bb1eddcee13ef0af2521a1d01401053685fdd970ba6eb` |
| `browser/coupled-0-2-certified-pivots-none-exact-componentwise-0-time.png` | [image](../../docs/assets/native-general-viewer-coupled-time.png) | `a68272b2d71e6a0a2ff64354d657419f5dfed900084fd1ad257632f75a1b9ac5` |
| `browser/event_fill-0-4-0-time.png` | [image](../../docs/assets/native-general-viewer-fill-limit.png) | `11798cd4fa551da58b0830ab02f29773709c34ba597c7a828c5ad95f7bf2b0f2` |
| `browser/exact_solve_refusal-0-1-0-time.png` | [image](../../docs/assets/native-general-viewer-exact-residual.png) | `1087f2f52d8107b262dd08bceb61a81abf817b15a9bba32747c66c1c9bd46d46` |
| `browser-prefix/partial-proof.png` | [image](../../docs/assets/native-general-viewer-partial-proof.png) | `b4a34350dab7eeae20f59e437de35ea66f82e2f91be061d1fd7993e5b94b419a` |
| `browser-prefix/failure-active.png` | [image](../../docs/assets/native-general-viewer-active-failure.png) | `5383874d217f096b1dbaaae6eb2a41f7fe3af00c51910c67ca30f179bc24b7c0` |
