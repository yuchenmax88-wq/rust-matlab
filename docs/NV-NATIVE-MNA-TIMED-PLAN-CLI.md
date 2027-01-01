# Run editable Text4 plans with the native CLI (N5a3b2b)

[English](#english) | [简体中文](#简体中文)

## English

The actual native command now connects the independent [editable Text4 plan](NV-NATIVE-MNA-TEXT-TIMED-PLAN.md) to its shared MNA/BE/BDF2/Event solver and bounded committed-state output. Build the native command and run the real example (Linux shell):

```sh
cargo build --release --locked --offline
target/release/ruat native-physics-timed-plan \
  validation/native-text-timed-plan-v/fixtures/four_programs.txt \
  --observe-all --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 33554432 --metadata-bytes 8000000 \
  --owner-slots 128 --pin-slots 256 --reservation-slots 64 \
  --input-bytes 65536 --response-bytes 16777216 > result.ndjson
```

On Windows use `target\release\ruat.exe` with equivalent arguments. Use `--observe-range START:COUNT` instead of all to select a zero-based absolute unknown range. Output is genuine UTF-8 LF-delimited JSON schema6 recording each actually committed Initial, BE, BDF2 or Event separately. A true same-time Event has a distinct state ordinal and raw identical time, authentic accepted owner and program generation, and actual paid sparse lookup. The existing solver preserves capacitor differential voltages and inductor currents. No synthetic root, duplicate integration, second physical calculation or guessed author program index.

The header carries actual structure, schedule and bounded selected range. Each state begins with actual time/h/lineage, actual program and schedule-selection receipt, actual sparse selection only on Event, and the shared physical-audit result. All selected observations are read from the actual committed state in at most 32 values per frame, with exact raw F64 bits and explicit V/A unit. A StateEnd is emitted only once that group's output has actually flushed. The terminal End is complete only after a genuine Finished pull. Actual accepted and emitted prefixes are independent of partial writes, failed/cancelled output or response limits. A real lower refusal has typed failure evidence and an error footer only when genuinely emitted. Exit 0 means the complete terminal footer was delivered; exit 2 means actual failure/refusal. No continued simulation is fabricated. Old schemas and commands remain unchanged.

The real four-program connected RC file executes eight committed states and three genuine Event actions. Independent Fraction reference plus separate actual native host checks raw time, owners, state/power, observation ordering, historical and sparse selection receipts; true CLI result bytes match the host. Actual incompatible V||C event refuses after prior committed states. Actual cap, partial sink, failed flush, cancellation and out-of-range sample retain real evidence, including nested typed Drive Lookup/OutOfRange. A real connected 100,000-node / 300,000-device ring with alternating node voltages 1/2 V and a true finite conductance change produces 400,000 individually verified observations across four actual commits, 300 kW→175 kW physical power balance, and a separately real 33-value selected range. This is a specific numerical and output-scale witness, not a speed comparison with MATLAB.

The schema6 incremental Rust decoder and the offline viewer integration are subsequent development steps. The current native command is usable directly; the old offline viewer is not yet a reader for schema6.

### Verified local gates

1,564 default and 1,602 expanded tests passed, zero failures and 60 explicitly ignored. The actual 100,000 connected nodes, 300,000 devices and all 400,000 values plus the actual 33-value range were separately scored. Ten public V/R tests passed Debug, O3 and direct O3 1 MiB stack; eleven actual private cancellation cutting points passed Debug/O3. Four actual release CLI recordings (full, range, initial-only and real failure) passed the separate Python oracle. 49 acceptance checks, three Clippy configurations, 32 real viewer WASM ABI cases, prior Node gates, raw 80+82+11 replay and the true 24-transition trace passed. Four offline files byte-identical to prior verified browser. Native release ELF SHA-256 `2ec4e238e85f3192899faa685d61856101bae7e306c553e07a003347286799c8`. Prior N5a3b2a Windows/Linux standard CI separately passed. New CI separately verified. [Actual sample results](../validation/native-text-timed-plan-observation-v/actual/).

## 简体中文

真实原生命令已连接 [可编辑Text4工程](NV-NATIVE-MNA-TEXT-TIMED-PLAN.md) 与同一MNA/BE/BDF2/Event求解器，并提供有界真实提交状态结果。按上方命令构建运行；也可用 `--observe-range START:COUNT` 选择从0开始的实际未知量绝对索引范围。Windows 使用相应的 `target\release\ruat.exe`。

输出是真实UTF-8逐行JSON schema6。Initial、BE、BDF2、Event逐真实已提交状态记录；真实同刻Event具有独立序号、相同时间位型、实际状态与驱动程序代次及真实查询回执。电容压差、电感电流连续性由同一真实求解器处理，不另建求解器、不人工推断根或作者程序编号。

头部包含实际结构、计划、观察范围；每组包含真实时间/步长/谱系、程序、真实选择回执及物理审计，仅Event有真实稀疏右程序查找回执。每帧最多32个实际观测值，携带原始F64位型和明确V/A单位，只有真正完全刷新才记录该组StateEnd。真实完成必须通过实际Finished。真实接受与输出前缀分开计数，部分写入、取消、刷新失败、输出预算不足和实际下层失败均保留证据，不伪造未来状态。退出0表示实际完整终止，退出2表示失败。旧命令与旧协议保持一致。

真实四程序连通RC工程产生八个实际已提交状态、三次真实事件。独立分数参考、另行直接宿主逐位实测、实际CLI相同输出；真实并联电压源和电容不相容事件拒绝。资源测试覆盖逐帧容量、部分写入及刷新失败、取消和越界采样的实际嵌套Drive Lookup/OutOfRange。真实十万连通节点、三十万器件环网交替节点电压1/2 V，有限电导切换后源功率由300kW到175kW，四个实际提交共四十万个逐值验证的观测量，另验证真实33点范围。此为具体数值和输出规模证据，不声称对MATLAB速度胜出。

下一阶段才接入schema6原生Rust流式解码与现有离线查看器；当前新CLI可以直接运行，旧离线查看器尚不能读取schema6。

默认1,564、扩展1,602项零失败，60项明确忽略。单独实际验证十万连通节点、三十万器件、四十万个观测值及真实33点范围。10项公开独立V/R通过Debug/O3/直接1MiB栈，11个实际私有取消切点通过Debug/O3。四份真实release CLI结果（全量、范围、仅初始、真实物理失败）通过独立Python评分；49项验收、三套Clippy、32项实际查看器WASM ABI、旧Node、历史80+82+11原始回放和24事件长记录全部通过。四个离线产物与既有真实浏览器证据完全一致。原生CLI SHA-256 `2ec4e238e85f3192899faa685d61856101bae7e306c553e07a003347286799c8`。上轮N5a3b2a Windows/Linux标准CI单独通过，新远端CI独立验证。[实际示例输出](../validation/native-text-timed-plan-observation-v/actual/)。
