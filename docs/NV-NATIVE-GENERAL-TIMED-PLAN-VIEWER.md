# Native schema8 recorded general timed-plan preview and viewer (N6a7d)

The next-generation general MNA solver's **recorded** schema8 output can be processed by the same bounded incremental Rust decoder and sampled preview used for the earlier schemas. This does not rerun or recertify the physical solution. The native preview, WASM API and actual offline browser are now independently verified. The first core/WASM stage was verified locally; real Chromium verification completed on the exact published source in GitHub Actions.

## Reproduce from current source

Build the offline application with `cargo run --locked --offline --example offline`. The generated `target/NativePhysicsViewer.html` is a standalone offline file. The new explicit `general-timed-plan` lane reads schema8 recordings and is separate from strict schema6 and open schema7. To produce a genuine small engineering recording:

```sh
cargo build --locked --offline --release --bin ruat
bash validation/native-general-timed-plan-preview-v/produce_long.sh "$PWD/target/release/ruat" "$PWD/target/general-long"
```

The input is a synthetic engineering V/G circuit with 49 complete accepted states, 24 same-time Events, two actual independently driven V/G programs, and exact independently computed reference values. The actual recording is in `validation/native-general-timed-plan-preview-v/fixtures/general_long.ndjson`. The viewer selects one observation coordinate and keeps at most the admitted point budget. It never represents an unfinished group as an accepted point.

## One parser and one sample store

`NativePhysicsGeneralTimedPlanPreviewV1` extends the existing generic PreviewCore, bounded 4096-byte line assembler and one sampler Vec. The viewport pays actual Vec capacity times the actual GeneralPoint size; a denied allocation leaves no delivered point storage even if the decoder has already accepted its Header. Ordinary/Event classes keep first/last/min/max within each ordinal bin, earliest exact ties, and monotone in-place compaction. The Event-before proof comes from the actual immediately preceding delivered point, even when that point did not survive compaction. The before marker is not an extra accepted state. Timestamp is the exact recorded timestamp, including signed zero, and ordinal distinguishes same-time left/right states.

The single Rust parser now retains one compact typed diagnostic leaf after full frame validation. Optional values preserve presence separately from numeric zero; raw f64 bits, checked exact ratio tuples, u128 work, independent outer/nested sites, source code and stage are never reconstituted from guessed/floating conversions. Partial proof, failure prefix, active detail, base failure and footer are distinct states. Queries borrow existing accepted/pending records rather than retain another advisory copy; progress reads once. Old schema6/7 layouts, role sums, ABI and raw output remain exact. Current schema8 named role envelope includes actual Detail return families and borrowed query maximum (not stack/RSS). No unbounded DOM or new JavaScript JSON parser. The new explicit `nv_view_general_timed_*` WASM V1 exports map fixed typed fields, unknown fields return zero with separate presence flags.

## Verified evidence and limits

- Real optimized producer long stream SHA256 `94795e6156d15ca14d63df441d4ce530a0d50a636bd1e187cd587e8e3fcc0d34`; identical mathematical oracle at every completed prefix with budgets 8, 9, 16 and 49 for node voltage and source current.
- 45 independently derived actual WASM cases, including 400,000 observations on a genuine 34.28 MB stream; the three selected indices each retain four states, not 400,000 plotted points.
- Independent resource tests cover ABI 77 typed leaf fields, exact old/new roles, real early/late malformed frames, partial accepted versus delivered versus retained, cancellation, viewport/input one-short, and strict/open/general reset. The old duplicate schema8 phase formula was replaced by the strictly expanded independent exact phase formula; the earlier functional tests and old schema6/7 roles are retained.
- Real local Chromium execution was unavailable, so the checked-in `native-general-viewer` CI job completed actual producer and Chrome verification on published source. Actual 12 complete-file cases + 8 independent prefix/truncation/mutation cases, valid schema6→8→6 and schema7→8→7, deterministic second-slice cancel, zero external requests/page errors. [Run](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53219405817), [artifact evidence](../validation/native-general-timed-plan-preview-v/ACTUAL-BROWSER-EVIDENCE.md).
- No new numerical solver, physical model, MATLAB parity or performance superiority claim. Same source is still a development foundation, not a formal v1.0 release.

### Full local gates

Default 1,860 and expanded 1,898 tests passed, zero failures; 86 explicitly ignored. Eight new focused tests (six public, two private exact role checks) passed Debug, optimized O3 and direct optimized 1 MiB; both explicitly supervised long tests passed optimized 1 MiB. Existing 400k observation decoder and earlier true sparse LU, MNA, driven, Event, timed Event, roster and Text6 scale gates passed. All 49 acceptance checks and three strict Clippy modes passed. Actual schema8 92 raw files and schema7 29 raw files were freshly generated byte-for-byte; 173 historical raw groups and long standard schema5/6 recordings passed. Canonical native executable 8,902,408 bytes, below 9 MiB; generated offline viewer and module SHA256 5f1901cdaf203bcff98da1f217d8a9251fb53a059fc2173bff086e817a0ecc38 and e5c57b919222d70623cd53ff6bbbf66d086a623351c1324d97466aa9561a5e8e. Previous N6a7c standard CI passed; the Windows scalable opt-in job cancelled after approximately 30 minutes twice. That job has a new 65-minute limit with no tests removed; other platform and opt-in jobs were still running when this browser evidence was published.

## Actual browser screenshots

![native-general-viewer-long-ordinal](assets/native-general-viewer-long-ordinal.png)

![native-general-viewer-coupled-time](assets/native-general-viewer-coupled-time.png)

![native-general-viewer-fill-limit](assets/native-general-viewer-fill-limit.png)

![native-general-viewer-exact-residual](assets/native-general-viewer-exact-residual.png)

![native-general-viewer-partial-proof](assets/native-general-viewer-partial-proof.png)

![native-general-viewer-active-failure](assets/native-general-viewer-active-failure.png)

All six are unmodified actual Chrome images. Artifact and SHA256 details in [browser evidence](../validation/native-general-timed-plan-preview-v/ACTUAL-BROWSER-EVIDENCE.md).

## 简体中文

本阶段为通用 MNA 求解器 schema8 **已记录结果**提供统一的 Rust 增量预览、WASM 接口与真实离线浏览器界面，不重新求解或认证物理结果。云端本机浏览器缺失，已由 GitHub Actions 在实际发布源码上完成 Chrome 界面验收和截图。

使用 `cargo run --locked --offline --example offline` 生成单文件 `target/NativePhysicsViewer.html`，主动选择 schema8 的 `general-timed-plan` 通道。`validation/native-general-timed-plan-preview-v/produce_long.sh` 使用实际 CLI 生成工程记录，49 个真实接受状态、24 次同刻 Event、两个实际独立驱动 V/G 的程序和独立数学参考值；不是手工伪造输出。

预览仅使用已有的单一 4096 字节增量解析器和一个采样 Vec，按照实际容量与硬件预算准入；按 ordinal 分桶独立保留普通和 Event 的首末极值、相等时取最早、原地单调压缩。事件前证明来自真实前一已交付点，即使该点已被压缩；不额外计入接受状态。未完成的证明、诊断前缀、活动原因、基础失败和最终记录分别表示。诊断一次解析、原子保留、借用查询；完整的 77 字段 ABI 不将空值与零值混淆，也不丢失原始浮点位、精确比例和 u128 工作量。旧 6/7 接口和记录保持原样。

实际 Node/WASM 已完成 45 项真实记录对照，包括真实 40 万观测流的三个选定索引，每个仅保留四个接受状态。独立资源测试包括真实错误帧、取消、容量差一字节、旧通道布局和新通道确切角色。旧 schema8 的重复尺寸公式由严格扩展的独立新角色公式替代，旧功能与 6/7 布局测试不删。远端真实 Chrome 的 12 项完整文件场景、8 项异常前缀场景、旧新格式切换和真实分块取消均已通过；无外部请求和页面错误。

默认 1,860、扩展 1,898 项测试零失败，86 项明确忽略。新增 6 项公开与 2 项精确角色专项通过 Debug/O3/直接优化版 1 MiB，两项监督运行的真实长程测试通过优化 1 MiB。既有 40 万观测解码、稀疏 LU、通用 MNA、动态驱动、Event、定时 Event、名单和 Text6 十万规模重复通过。49 项验收、三套严格 Clippy、重新生成 schema8 92 份与 schema7 29 份原始文件逐字节一致、173 组历史原始输出及长 schema5/6 均通过。原生构建产物 8,902,408 字节，低于 9 MiB。上轮标准 CI 成功，扩展 Windows 大规模任务两次约 30 分钟取消，本轮将同一任务限时延长至 65 分钟，不删测试；其他平台与扩展 CI 在本次浏览器证据发布时仍运行。

本阶段不是正式 v1.0，不证明完整 MATLAB 兼容或性能优势。N6a7d2 已补齐真实 Chromium 验收与截图。
