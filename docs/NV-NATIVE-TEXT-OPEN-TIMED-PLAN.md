# Native open timed text files and schema7 CLI (N5b2f)

`native-physics-open-timed-plan` explicitly accepts `NVMNATEXT5`, actual v3 nonnegative conductance source and drive programs, immutable roster, and the shared native MNA trajectory including true same-time Event and BE restart. It does not infer a different format, silently use the old strict input, duplicate a parser or solver, or weaken physical/rank checks. Output schema7 is incremental NDJSON: actual acceptance state and original CSC/gauge/rank proof, contiguous observation chunks, typed genuine refusal prefix and honest separate accepted/emitted prefix. Existing `native-physics-timed-plan` retains NVMNATEXT4/schema6 and older paths retain their exact raw behavioral contract.

## Run an actual small text deck (Linux shell)

```sh
cargo build --locked --offline --release
deck=validation/native-text-open-timed-plan-v/fixtures/fixed_two_v.txt
target/release/ruat native-physics-open-timed-plan "$deck" --observe-all \
  --resident-bytes 268435456 --work-credits 1000000000000 \
  --payload-bytes 268435456 --metadata-bytes 1000000 \
  --owner-slots 512 --pin-slots 512 --reservation-slots 512 \
  --input-bytes "$(wc -c < "$deck")" --response-bytes 134217728 > schema7.ndjson
```

The fixed-voltage example has real right-program opening and closing. The independent actual release CLI scorer checks six small success/refusal decks plus three observation ranges on a genuine 100,000-node / 200,000-device file (8,255,830 bytes). Full range produces 4 actual states, one Event, 400,000 observation values and 12,500 chunks; 34,275,386 output bytes. Recording scopes preserve exact source, physical and proof receipts. [Actual independent scored results](../validation/native-text-open-timed-plan-observation-v/ACTUAL-CLI-SCORE.jsonl) and [actual raw hashes](../validation/native-text-open-timed-plan-observation-v/ACTUAL-RAW-SHA256SUMS) are saved. The new executable output is directly usable for data analysis; the canonical Rust schema7 decoder and offline waveform viewer are the next milestone, not claimed completed here.

## Verification and offline artifact requalification

Default 1,711 and expanded 1,749 tests, zero failures; 73 explicitly ignored (new genuine 100,000-node Text5 file test separately passed with optimized 1 MiB stack). Twenty-seven focused public/private tests passed Debug/O3/direct optimized 1 MiB; actual R100k file and streamed output, three strict Clippy configurations, 49 acceptance checks, old Node/WASM, 173 historical raw output/fee/status groups, and long schema5/6 traces passed. Full real CLI scorer includes actual Floating, SingularWitness, Unproven and old schema6 byte-for-byte replay. Native release ELF SHA-256 `8a92f2d6d3c5611fc539e2d537565d423ea95f201db42f4d184833d094979e39` independently reproduced; actual full scale output SHA-256 `2d8e6ef111146dd3b5a4d21f01ea3cc1ff707e55b8d12e3f56612263342f106f`.

The shared Rust file/observation refactor changes linked WASM code/data bytes despite unchanged UI templates and decoder source. Exact parent and candidate rebuilds, then a third candidate rebuild reproduced their respective artifact hashes; all WASM type/function/table/memory/global/export/element/import sections were byte-identical, both binary lengths unchanged, HTML exact excluding embedded module. Old direct Node/WASM and native byte regressions passed on the newly qualified artifact. Local actual Chromium is unavailable in this execution environment (wrapper missing its executable; download blocked); unchanged actual browser workflow remains required in remote CI. This is a development commit, not a formal release or claim of MATLAB parity/performance advantage.

## 简体中文

`native-physics-open-timed-plan` 显式读取NVMNATEXT5真实v3非负电导源与驱动程序、自动事件程序表及统一MNA真实同刻Event、BE重启。schema7以有界NDJSON流输出实际状态、原始CSC、参考约束、秩证明、真实失败前缀与独立接受/输出计数；不推断或虚构证明，不另建求解器。旧NVMNATEXT4/schema6及其他路径原始记录回归保持不变。真实8,255,830字节十万节点、20万元件文件的全量CLI输出4个状态、1个Event、40万个观测值、12,500块、34,275,386字节，范围及失败独立验证通过。schema7 Rust解码/离线波形查看将在下一阶段接入。

默认1,711、扩展1,749项测试零失败；73项明确忽略，其中新增真实十万节点Text5单独优化版1MiB栈实跑通过。27项独立公开/私有测试通过Debug/O3/直接优化版1MiB，真实十万R文件和流式输出、三套严格Clippy、49验收、旧Node/WASM/173组原始输出费用状态及长schema5/6通过。 共享Rust代码重构引起WASM代码/数据区字节重排；三次实际构建复现各自新旧哈希，导入、类型、函数、导出、表、内存、全局与元素区完全一致，HTML除内嵌模块外逐字节一致，新产物通过旧Node/WASM和原始记录回归。本地Chromium可执行文件不可用、下载受阻，远端CI继续承担实际浏览器验证。当前为研发提交，不称正式版或全面MATLAB兼容/性能胜出。
