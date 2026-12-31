# Recorded physical refinement in the offline native viewer (N2d5d)

One canonical Rust streaming decoder underlies the existing recorded
schema 2 and the new recorded schema 3 preview. The strict old decoder,
preview, and live Workbench selected-series API still accept only schema 2;
there is no hidden change to their solver or response contracts. The
new recorded-only preview accepts either schema, locks the format after its
first valid header, and rejects inconsistent structure rather than guessing.

## Open real recorded results

Build and open the standalone local viewer:

```sh
cargo run --locked --offline --example offline
# Open target/NativePhysicsViewer.html in a local browser.
```

Select a schema-2 or schema-3 NDJSON recording. The independently verified
synthetic RC example at
`validation/native-physics-viewer/refined-rc.ndjson` contains 18 accepted
states and one recorded correction at ordinal 8. Select index 0 (voltage)
or 1 (current); choose a point budget, input byte cap and viewport byte
cap. The program reads bounded chunks and retains exact selected points
or bounded extrema. Repair metadata is not a new point in the plotted series.

The schema-3 summary displays completed repair count, last complete ordinal,
time, device record index, branch row, raw signed residual/defect/scale/threshold
bits, recorded first and final candidate owner numbers, and eligibility work.
A repair frame by itself is not a completed accepted state: only a complete
transaction ending in a valid state-end updates the summary. A cut before
state-end therefore exposes only the preceding completed-prefix data.
A malformed frame, failure prefix, file extent, cancellation or budget
refusal never creates fictitious points or repair evidence. Schema 2 has no
recorded refinement declaration; it is not proof that no repair was necessary.

These are **recorded, untrusted data**. The viewer does not re-run a solver,
authenticate historical owner numbers, or certify the physical correctness
of arbitrary imported recordings. It validates canonical syntax, phase,
range, finite values, checked work/count arithmetic and structural constraints.
The actual numerical and physical reference evidence lives with the
[producer tests](NV-NATIVE-PHYSICS-REFINED-OBSERVATIONS.md).

## Bounded implementation

`NativePhysicsSeriesDecoderV2` shares the canonical parser and strict core
with `NativePhysicsSeriesDecoderV1`; one fixed-size extension keeps current
pending/last completed evidence and count. The new
`NativePhysicsRecordedPreviewV2` shares the old bounded preview core, one
frame assembler and one retained-point allocation. It does not retain a
second waveform, all repair frames, or a second parser in JavaScript.

Actual native debug and optimized independent verification: 266 direct decoder/preview
cases and six resource groups passed in each build; 798 common raw output/status files
were byte-identical. Actual standalone WASM passed 142 independent checks, and its
public 36-case subset also passed on the clean build. On the tested x86_64 build the new
decoder is 424 inline bytes, new preview 4,880 inline bytes, one repair
record 112 bytes, summary 128 bytes, point 40 bytes; the prior strict
decoder and preview layouts passed the exact regression checks. These are
inline type sizes, not whole process RSS or tool performance claims.

All clean local gates passed: 1,225 default and 1,263 expanded tests (zero failures, 40 explicitly ignored each), 49 acceptance checks, strict Clippy for default, no-default and expanded, optimized CLI, old strict raw streams, offline WASM and Node.

The cloud Chromium wrapper could not launch because the browser executable
was absent (exit127). A test-only import fallback was independently applied
and verified to reach the actual browser launch; no expectation or runtime
implementation was changed. The real offline Chromium gate is configured
in Linux GitHub Actions using the existing pinned Playwright environment.
In the first actual hosted Chromium run (52886582341, artifact 18297682330), the original strict viewer and the new refined viewer reached real screenshots using actual file inputs. The final same-file replay after an intentionally invalid option timed out. The independent test-only correction asserts the actual selected file name and extent and invokes the existing Load/replay button instead of re-selecting the same file; all original reset, clear, exact value/evidence and network assertions remain. The corrected complete browser gate passed on commit 288000c (workflow 52890074757, artifact 18299980239): actual Chrome 159.0.8154.58, zero network requests and zero page errors. Both screenshots are genuine outputs of the successful corrected run. Repair screenshot SHA256 f0f7d07bf5000e58937f8d6e1a61e35f1736673a20e385c557707a579966c403 and current/extrema SHA256 0b543e104cf061bc1252a7d8ef5faac29688f892e069cd768809c77ed8d5665b.

## 中文说明

离线查看器新增 schema 2/3 统一规范解码，支持真正的历史物理修正记录。
旧实时 Workbench 接口及旧严格解码器保持原契约，不新增求解器或第二
脚本解析器。构建离线 HTML 后，在本地打开并选择 NDJSON，指定电压
或电流索引和观测预算。实际修正摘要显示修正次数、最近完整状态、
时间、器件编号、支路、真实残差原始位和资源证据；只有完整
state-end 提交才计入已完成次数。中断、取消、错误或预算不足不会
凭空产生完整点及修正。全部是未认证的记录数据，查看器不重新求解，
也不把历史所有者数字冒充真实身份或物理正确性证明。

调试及优化版各266项独立解码/预览用例和6组资源验收均通过，798份实际输出/状态文件逐字节一致。实际WASM独立142项、公开子集36项、完整默认1225/扩展1263项（零失败，各40明确忽略）、49项验收、严格Clippy、旧严格记录及离线回归均通过。两种输入格式、完整/选择观测、修正前后截断、历史严格拒绝、真实大规模范围记录均已验收。云端本机缺少Chromium可执行文件（实际启动失败127）；真实离线页面与截图已配置GitHub Linux浏览器门禁，后续提交288000c的真实离线Chromium验收通过（零外部网络请求、零页面错误），已保留两张实际截图。不以WASM成果冒充浏览器结果。
