# Offline receipt inspection for scientific and engineering projects

The scientific project envelope preserves two different assets: selected scientific data and, optionally, an engineering model. Their numerical results are **not** independent references for each other. A review covering the filter in a circuit does not cover the scientific temperature measurements kept beside it.

## What the receiver does

Build the ordinary standalone page with `cargo run --locked --offline --example offline`. Open `target/RUAT.html#review` from the local filesystem for review-only startup, or choose **核对工程审核** inside the ordinary workbench. Select a local `.ruaw` or `.rusp` (up to 6 MiB) and, if available, your separately kept original C24 JSON receipt (up to 1 MiB). Then select **只读核对**.

- “审核覆盖 1 / 2 条锁定记录” refers only to database records carried by the engineering model. Without a separately supplied receipt, only internal consistency has been checked.
- “已匹配独立回执” means the embedded review was replayed by the same Rust core used by the CLI, and matched the separately supplied receipt. It does not authenticate a person or certify uncovered inputs, measured data or simulation results.
- A mismatch is not an invitation to regenerate the receipt from the arrived file. Verify what was actually sent. Changing the project clears the old receipt and old result. Use **清除选择** to remove both.
- The review panel has a distinct WASM operation. It neither evaluates scripts nor runs the engineering solver or writes files. Only the format, evidence status and coverage are returned to the page. The ordinary `.ruat`/workspace numeric editor is unchanged. Larger models use the native CLI within its own published limits; the browser cap is intentionally lower.

## File compatibility

| Outer science file | Valid engineering attachment |
|---|---|
| `ruat-science-project 1` | No attachment, or exactly one plain `ruat-workbench 1`. Already saved bytes do not change. |
| `ruat-science-project 2` | Exactly one `ruat-workbench 2` with its valid, content-bound decision/receipt pair. |
| Wrong version pairing, corrupt inner archive, nested science file | Refuse before producing an archive or preview. |

Use the existing `workbench science-project-stage … --include-original-selection --engineering PATH.ruaw`, `science-project-save`, and `science-project-open` paths. The outer version follows the **explicitly selected and validated** attachment; reading or saving a legacy file does not upgrade it. The fixed source selection and full engineering file bytes are retained, not re-created. The scientific preview still shows the original selected readings regardless of the circuit's audit coverage.

## What was actually tested

Linux native stage/save/open/preview was run on capture-only, plain-model and three reviewed-model projects. The two old archives and all original previews are byte-identical to the frozen outputs. Five positive chains and nine invalid wrappers are exercised by `validation/check_science_review_route.py`.

Node instantiated the real WASM module embedded in the generated HTML. A separate test executes the generated page's actual file-selection and button handlers with Node File objects and a **simulated DOM**. This is not a display, screenshot or native browser test. In the test environment the Chromium launcher exists but its executable is absent. `validation/check_offline_review_browser.py` is provided for a workstation with a functioning Chromium/Playwright installation; no successful visual run is claimed. At C26 the classic Windows client accepted v1 only. [C27 replaces the hard-coded version check with authoritative native-worker metadata](G3_DESKTOP_REVIEW_TRANSPORT.md); the Windows runtime remains unverified.
