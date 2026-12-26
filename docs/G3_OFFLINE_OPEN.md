# Open a numeric file without losing the active draft

When the offline page opens a local project, workspace or CSV, the chosen file is a candidate until the existing Rust/WASM entry accepts it. A cancelled or failed read, bad text, shape or project does not replace the active document, draft, variables, existing computed result or its export controls. Current errors are displayed separately; a stale read cannot overwrite a later message or selection. Explicit draft edits, selecting a tab, running/resetting, starting another picker and cancelling supersede older reads. Successful replacement of the native or CSV slot is still explicit; there is no automatic backup, write to the original file or multi-document recovery after closing the page.

No new data parser or solver is used. A native document is opened with an empty new script: saved history is inert. The existing locked model may simulate; a mismatch against its reference is a valid document with a numerical **fail**, not a parse error. A CSV still runs only the workbench's fixed numeric import expressions. Each accepted file is evaluated once, not a validation run followed by an identical rendering run. All operations remain offline.

The regression runs the emitted HTML handlers and the real embedded Rust/WASM through Node's File API. The DOM/canvas is a test harness, not proof of browser rendering or Windows UI behavior. It uses synthetic documents only, including corrupt .ruws/.ruat and ragged CSV, clean/dirty active drafts, a valid numerical mismatch, read failures, a later edit, competing same- and cross-type file picks, cancellation, and stale errors. No network calls or automatic downloads during these tests.

```sh
cargo run --locked --offline --example offline
node validation/check_offline_open_events.mjs target/RUAT.html projects/filter.ruat new
```
