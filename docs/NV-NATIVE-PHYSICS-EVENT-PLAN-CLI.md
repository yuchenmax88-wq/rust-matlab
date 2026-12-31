# Native physics event plans: editable deck to bounded CLI output (N4d3b)

[English](#english) | [简体中文](#简体中文)

## English

### What this adds

The explicit `native-physics-event-plan` command runs an authored `NVMNATEXT3` electric-network event plan through the same native MNA acceptance, adaptive backward-Euler, discrete guard localizer, same-time Event and bounded roster service used by the Rust host API. It is not a second solver. It streams actual receipts and selected numerical values as newline-delimited JSON, schema 5. The working format and physics are unchanged from the [editable deck and scoped host service](NV-NATIVE-PHYSICS-TEXT-EVENT-PLAN.md).

A plan contains one initial segment and a finite ordered roster of declared transitions, using two independently bound drive-program generations L and R. The file supplies the exact topology, SI parameters, drive coordinates, knot times, amplitudes, initial and Event guesses, segment policies, guard coordinate/direction/threshold, localization width and attempt limits. The reusable Event guess is authored by the user, not a predicted hidden reset. Each action is one real bounded call to the existing roster cursor. The CLI executes those calls serially, stopping at the first failure, terminal state or exhausted roster. It does not retry a failed Event or Begin, infer an unlisted transition, or continue simulating the final segment past the last declared fresh Begin.

### Reproduce the two-transition synthetic example

From the repository root, build the feature-enabled executable:

```sh
cargo build --release --locked --offline --features runtime-scalable-value-experimental --bin ruat
```

Then run the independently specified synthetic deck:

```sh
target/release/ruat native-physics-event-plan validation/native-event-plan-observation-v/fixtures/two_events.txt \
  --observe-all \
  --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 67108864 --metadata-bytes 1000000 \
  --owner-slots 96 --pin-slots 128 --reservation-slots 48 \
  --input-bytes 1048576 --response-bytes 1048576 > event-plan.ndjson
```

On Windows use `target/release/ruat.exe` and the same argument sequence (one line, or the continuation convention of your shell). To select two coordinates beginning at index 2, replace `--observe-all` with `--observe-range 2:2`. These are absolute zero-based coordinates of the compiled source, as in the existing native observation interface: node voltages first (V), branch unknowns afterward (A). The six unknowns of this example are four node voltages and two capacitor branch currents. Observing a range changes only the selected output; it does not reduce the solved physical problem or change the authored guard. The start and count must fit the actual compiled unknown count, and count must be positive.

All nine resource flags are required explicitly. Resident bytes bound admitted numerical storage and real owned scratch; metadata bytes bound the admitted metadata shell; work credits are actual checked logical work, not wall-clock time; payload bytes bound authorized ingress/output payload; owner, pin and reservation slots limit actual ledger objects; input bytes bound the carrier extent; response bytes bound authorized output frames. Jobs=1, workers=1 and disk=0 are intentional for this command. The example values are tested resource ceilings, not measured memory, speed or the least possible budget. Response size is computed from actual encoded frame bytes, including newline; it is not estimated from the input size. No fixed arbitrary number of observations or roster entries is introduced by this writer.

No `--format` option, binary or old-text fallback, single-coordinate `--observe K`, alternate numerical policy flag, series flag or new policy override is accepted by this command. Older commands and schemas 1–4 are separate.

### Synthetic reference

The fixture has four grounded resistors, two coupling resistors, two capacitors between non-ground nodes, and four driven current sources. Both capacitor voltage differences are 1 V and the total stored electric energy is 1 J. The symmetric synthetic state makes the independently derived reference easy to check. The left and right programs have separate bound generations with 2 knots each. There are two declared transitions, L→R and R→L. The recorded interval of the test uses real accepted two-half-step trials and true same-time Event states:

| Wire ordinal | Role | Time (s) | Side | Node voltages (V) | Source-delivered power (W) |
|---:|---|---:|---|---|---:|
| 0 | initial, committed | 0 | L | 2, 1, 2, 1 | 10 |
| 1 | retained_midpoint, candidate | 1/16 | L | 2.5, 1.5, 2.5, 1.5 | 17 |
| 2 | retained_fine, candidate | 1/8 | L | 3, 2, 3, 2 | 26 |
| 3 | event, committed | 1/8 | R | 4, 3, 4, 3 | 50 |
| 4 | retained_midpoint, candidate | 3/16 | R | 4.5, 3.5, 4.5, 3.5 | 65 |
| 5 | retained_fine, candidate | 1/4 | R | 5, 4, 5, 4 | 82 |
| 6 | event, committed | 1/4 | L | 4, 3, 4, 3 | 50 |

Both capacitor branch currents are zero in this reference. The true old-side midpoint and fine endpoints are **retained candidate tokens**, not automatically committed trajectory states. The same-time right-program Event is a separate committed state with a genuine predecessor, new lineage and an instantaneous physical receipt. It preserves physical storage continuity; it is not a continuous-time root estimate, zero-length BE step, impulse, state reset or topology change. No discarded coarse solve or discarded first-leg state is published. A subsequent successful fresh Begin installs the same actual Event state; it is not an extra state.

The expected final stream has 4 Action frames, 3 committed groups (initial + two real Events), 4 retained groups, 7 fully emitted groups, two committed Events and two fresh Begins. `next_ordinal=2`, `status="complete"` and exit 0 mean the declared roster is exhausted and its final Begin committed. They do **not** mean the last new segment was simulated to its authored end time of 0.5 s.

### Schema 5: frames, evidence, prefixes

Every nonempty stdout line is one complete schema-5 JSON object terminated by a newline on a successful write. Stdout is data only; status/error diagnostics go to stderr. Do not feed schema 5 to earlier decoders/viewers. The subsequent [strict Rust schema5 reader](NV-NATIVE-PHYSICS-EVENT-PLAN-RECORDED.md) provides bounded recorded-data consumption; viewer integration remains separate. Keep the schema field and inspect `kind`.

| Kind | Meaning |
|---|---|
| `header` | Actual prepared source/structure/program owners, dimensions, device/diode count, knot counts, roster length, initial time bits and selected coordinate range; emitted only after successful complete file preparation and callback entry. |
| `action` | One actual returned roster step, with zero-based call ordinal, roster ordinal before/after, segment/transition/failure, actual status and stop reason, available controller outcome/crossing/bracket, true selection or active-selection receipt, explicit retained/Event/Begin fields, and failure category when present. |
| `state_begin` | Global wire ordinal, nullable Action ordinal, role, committed flag, exact side and method, raw time and optional step width, actual state lineage, predecessor and step index, numerical owner, selected range, sample and knot indices, nonlinear/physical acceptance evidence. |
| `observations` | Up to 32 selected consecutive actual values, each with absolute index, unit (V/A), exact binary64 bits and decimal value. |
| `state_end` | One successfully flushed group boundary and selection count. A group is emitted only when this frame has also successfully flushed. |
| `end` | Actual returned status, outcome, complete flag, ordinal, actual versus emitted prefixes, authorized/flushed byte counters before this frame, work/payload and peak resident receipt, and last actual committed time bits. |

Owner IDs have an explicit [slot,generation] form. Raw floating bits are 16 lowercase hexadecimal digits, and finite numeric values use round-trip decimal representation. Times or numerical step indices can repeat in this hybrid stream; the stable zero-based wire ordinal distinguishes each actual group. Initial and Event both have `h_bits=null` and interval `physical.energy=null`; Event is a same-time publication, not an elapsed interval. Actual accepted BE midpoint/fine groups carry the actual interval energy audit. Diode contributions, if present, are from the real physical receipt. No physical law is recomputed by the writer. `lte=false` and `verified_external=false` remain explicit; this stream is not an external MATLAB/SPICE comparison, a certified continuous-root location or a blanket solver-accuracy theorem.

A real committed trajectory pair uses roles `midpoint` and `fine` with `committed=true`. A genuinely retained pending endpoint pair uses `retained_midpoint` and `retained_fine` with `committed=false`. These roles never silently interchange.

The public host exposes `NativePhysicsTextEventPlanObservationProgressV1`:

- `accepted_prefix`: genuine committed trajectory states, not retained candidate tokens; `retained_prefix`: genuinely newly retained candidate tokens.
- `emitted_accepted_prefix` and `emitted_retained_prefix`: respective fully flushed groups. `emitted_prefix` totals both.
- `completed_actions`: actual returned step calls, including failed ones. `emitted_actions`: their fully flushed Action frames.
- `committed_event_prefix` and `committed_begin_prefix`: distinct real commits; initial Begin is excluded from the latter. `emitted_event_prefix` and `emitted_begin_prefix` are the commits represented by fully flushed Action frames, which can differ from fully emitted state groups.
- `next_ordinal`: actual next declared transition. It advances only on a successful fresh Begin after the Event.
- `response_bytes`: authorized output bytes, including an admitted frame whose write or flush subsequently fails. `flushed_bytes`: bytes in fully written and flushed frames only.
- `status`, `header_emitted`, `footer_emitted`, `active_action`, `active_ordinal`, `state_begin_emitted`, `observations_emitted`: real output progress, useful when the sink or budget stops a run.

The Action bracket is the actual discrete localization decision or committed Event bracket, not a historical bracket substituted for a missing current one. Event publication and fresh Begin are distinct receipt fields. Work objects report prepaid, authorized, unused, actions, refills and barriers, never fabricated timings.

### Failures, output budget and cancellation

Frame charges are explicit checked logical work: Header 256, Action 256, StateBegin 192 (256 with an authenticated diode contribution), Observations 128+8×actual count, StateEnd 128, End 192. The same real job admits work and actual encoded payload immediately before output. One bounded line is encoded, no arbitrary-sized array of output frames or copied observation vector exists. An incomplete write or failed flush is never credited as a fully emitted frame or group; its already authorized payload remains charged. Cancellation is checked around work, actual scalar reads and output. A cancellation observed after a complete successful flush leaves that frame counted. No later numerical step is issued after any output failure.

The file must pass its real ingress/binding/Initial/Begin boundary before any output. An invalid selected range can therefore return a real accepted Initial and no stream. If an actual Event publishes but its fresh Begin fails, the returned cursor phase is RestartPending. The actual committed Event is preserved in the counts and, when the sink and budget permit, in the Action and Event group followed by an honest error footer; Begin stays zero for that transition and the ordinal does not advance. There is no fake rollback and no hidden retry. A sink error while reporting that failure can coexist with the typed original file/step error, even if a footer cannot be emitted. A partial or missing footer must not be treated as a complete run.

Exit status:

- 0: actual Complete roster and all required output flushed.
- 3: genuine Stopped state and truthful incomplete stream. No undeclared transition is inferred.
- 2: invalid command/carrier/range, actual lower/resource/cancellation/output failure, or invariant refusal. A flushed error footer is possible but not guaranteed.

Rust embedding uses `quote_native_physics_text_event_plan_observation_context_v1(options)` and `run_native_physics_text_event_plan_observation_v1(path, options, writer, cancel)` under the feature above, with the exact options/limits and selection. The success receipt contains the actual file receipt and progress. The error has independently optional actual file error and compact output error plus genuine progress. Callers can supply their own bounded `std::io::Write` sink and `AtomicBool` cancellation; no second ledger or solver is instantiated.

### Validation status

**Verified cloud-local evidence (2027-01-01):** the exact independent V6, public R5 and private R2 passed on standard Debug and optimized builds, and both public suites passed direct 1 MiB optimized execution. Real CLI and host streams matched byte for byte; the independent 64-node, 96-unknown fixture emitted three actual observation chunks, including exact selected range verification. Genuine Event/Begin failure and partial-sink prefixes, exact output fees against the direct file-only host, one-short resource limits, seven actual cancellation cuts and true EOF cancellation were exercised. The previous N4d3a and N4d2 public/physical/resource/100,000-row regression gates passed Debug and optimized, including the 1 MiB public runs. Overall **1,458 default / 1,496 expanded tests passed, zero failures and 54 ignored**; 49 acceptance checks, three strict Clippy configurations, six offline Node checks and 162 historical CLI outputs with receipts/fees/status matched byte for byte. No solver or physical tolerance change, no increased test stack. Native release SHA-256: `297503515bc1bb26a7637471dba1e4ef7b34b2353e557a8c5f76130c4e8b726e`. Previous N4d3a remote [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53029132096) succeeded; [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53029132133) cancelled. New remote results are tracked separately.

The present carrier supports explicit finite roster transitions in the demonstrated native electrical domain. It is not a new graphical editor, arbitrary event inference, continuous root finder, impulse/reset mechanism, topology mutation, arbitrary MATLAB script runner, Simulink compatibility claim, external benchmark or general performance superiority assertion.

## 简体中文

### 新增的能力

`native-physics-event-plan` 把用户编写的 `NVMNATEXT3` 电气事件计划交给现有原生 MNA、后向欧拉自适应步进、离散保护条件定位、同一时刻 Event 和有限事件表运行器。每次调用都经过原有真实求解和验收路径，不新增第二套数值引擎。其输出为 schema 5 的 NDJSON，包含真实状态、物理验收和资源记录。文件语法见[可编辑工程文件与 Rust 服务](NV-NATIVE-PHYSICS-TEXT-EVENT-PLAN.md)。

事件计划明确声明初始段、两套独立驱动程序 L/R、有限有序转换行、初值与 Event 猜测、SI 参数、保护条件及每段步进策略。CLI 一次调用只执行一次真实下层动作，按实际阶段顺序运行；不重复失败的 Event，不偷偷重试 Begin，不推断用户未声明的转换。

### 运行合成示例

在仓库根目录构建启用了实验原生运行时的程序：

```sh
cargo build --release --locked --offline --features runtime-scalable-value-experimental --bin ruat
target/release/ruat native-physics-event-plan validation/native-event-plan-observation-v/fixtures/two_events.txt \
  --observe-all \
  --resident-bytes 134217728 --work-credits 1000000000 \
  --payload-bytes 67108864 --metadata-bytes 1000000 \
  --owner-slots 96 --pin-slots 128 --reservation-slots 48 \
  --input-bytes 1048576 --response-bytes 1048576 > event-plan.ndjson
```

Windows 使用 `target/release/ruat.exe`，参数可直接写成一行。仅观察第 2 个索引开始的两个未知量，可把 `--observe-all` 替换为 `--observe-range 2:2`。索引从 0 开始，先是节点电压 V，再是支路未知量 A。本例共 6 个未知量。选择范围仅改变输出，不改变真实求解规模或保护条件。

九项资源参数均须显式提供：内存准入、逻辑工作量、载荷、元数据、所有者槽、固定引用槽、预留槽、输入文件字节上限和输出授权字节上限。当前命令使用单任务单工作者，不使用磁盘预算。上面的数值是该示例的资源额度，不是实测 RSS 或运行速度，也不是任意大工程的推荐固定上限。实际输出每帧按真实编码字节（含换行）计量。

命令仅接受 `NVMNATEXT3`。不接受 `--format`、旧格式回退、`--observe K`、外部数值策略覆盖或序列模式选项。旧命令和 schema 1–4 不变。

### 怎么看懂两次 Event

上方英文表列出了独立推导的七组参考状态：初始 L 段在 0 s；旧侧候选中点 1/16 s、候选终点 1/8 s；真实 R Event 在同一时刻 1/8 s；再有 R 段两个候选状态 3/16 s 和 1/4 s；真实 L Event 在 1/4 s。两个非接地电容的电压差始终为 1 V，总储能 1 J，电容支路电流为零；源功率依次为 10、17、26、50、65、82、50 W。

其中四个保留的中点/终点是经过真实半步求解、定位验证后保留的候选状态，**不是已提交轨迹**。真正的 Event 是使用新侧真实驱动在同一物理时刻求解并提交的新状态，拥有独立谱系与物理验收。旧侧候选不因后续 Event 而被追溯标成已提交。后续真实 Begin 安装同一个 Event 状态，不会重复输出一组状态。

因此最终应有 4 次真实动作、3 组已提交状态、4 组候选状态，共 7 组完整输出；Event 和新段 Begin 各完成 2 次，下一转换序号为 2。这里 `complete=true` 仅表示有限转换表已经耗尽，最后一个新段确实开始，**绝不表示最终段已经仿真到 0.5 s**。

### 输出与失败边界

每行 JSON 有 `schema=5` 和 `kind`：

- `header`：实际已绑定的源、结构、L/R 驱动程序所有者、真实未知量、器件/二极管数、结点数、转换行数和观测范围。
- `action`：一次真实返回的运行器动作，含动作序号、转换序号前后值、真实阶段、失败分类、实际保护条件交越与括号（仅在确有记录时）、选择、Event 提交、新段 Begin 收据。
- `state_begin`：实际状态角色、是否提交、驱动侧、方法、原始时间位型、步长、谱系、前驱、数值所有者、样本和物理验收。
- `observations`：每帧最多 32 个连续实际坐标，含索引、V/A 单位、binary64 原始位型和数值。
- `state_end`：只有该尾帧也完成写入与刷新，输出组才算完整。
- `end`：真实阶段、结果、转换序号、提交与输出前缀、字节与资源收据、最后真实已提交状态的时间。

`accepted_prefix` 是实际已提交状态数，`retained_prefix` 是实际保留候选状态数；`emitted_accepted_prefix`、`emitted_retained_prefix` 是分别完整输出的组数，`emitted_prefix` 是两者之和。`completed_actions` 包括真实返回失败的动作，`emitted_actions` 则必须完成 Action 帧刷新。`committed_event_prefix` 和 `committed_begin_prefix` 记录两种不同的真正提交，后者不含初始 Begin；相应的 emitted 前缀依据 Action 帧完整刷新，而不等同于实际状态组已全部写出。

`response_bytes` 是已授权载荷，`flushed_bytes` 是完整写入并刷新成功的帧字节数。部分写入或刷新失败不能算完整输出；已经授权的载荷也不会被虚假退款。如果真实 Event 已提交但后续 Begin 失败，阶段为 RestartPending，Event 提交和已接受状态计数必须保留，转换序号与 Begin 不得提前推进。有条件时输出实际失败动作与 Event 组及错误尾帧；若资源、取消或写入失败阻止输出，则可能没有尾帧。不能凭部分输出宣称运行成功。

每帧的实际逻辑工作收费：Header 256、Action 256、StateBegin 192（有二极管贡献时 256）、观测帧 128+8×实际坐标数、StateEnd 128、End 192。使用同一个真实任务账本。编码、工作、载荷、取消和写入顺序保证不提前读取实际观察值，不因输出失败而继续执行后续数值动作。Initial/Event 的 `h_bits=null`，区间能量为 null，原因是它们都不是一个已耗时的积分区间；真实 BE 半步带原有物理区间能量。不得将离散括号理解为连续时间精确过零根。

退出码 0：实际转换表耗尽，真实最终 Begin 已提交且全部必要帧刷新成功；3：实际停止并输出诚实的未完成流；2：命令、文件、范围、数值下层、资源、取消或输出失败。Rust 嵌入接口 `quote_native_physics_text_event_plan_observation_context_v1` 与 `run_native_physics_text_event_plan_observation_v1` 使用真实文件准备和同一个资源上下文。返回结果保留真实文件收据或文件错误、独立输出错误和完整进度，不会合成成功。

### 验证状态

**实际云端本地验收（2027-01-01）：** 独立 V6、公有 R5、私有 R2 标准 Debug 与 O3 全部通过，两组公有测试优化构建直接 1MiB 测试栈通过。真实 CLI 与 Rust 服务输出逐字节一致，独立 64 节点、96 未知量实际三个观察分块及范围核验，真实 Event/Begin 失败、部分写入、实际输出费用与原文件服务精确差值、差一额度拒绝、七处真实取消和 EOF 取消。旧 N4d3a/N4d2（含真实十万计划行）Debug/O3、公有1MiB 回归通过。默认 **1,458**、扩展 **1,496** 项零失败，54 项忽略；49 项验收、三套严格 Clippy、六项离线 Node 检查、162 组旧 CLI 凭证/费用/状态及原始输出逐字节通过。未提升测试栈、未改变求解器和物理容差。原生发布 SHA-256：`297503515bc1bb26a7637471dba1e4ef7b34b2353e557a8c5f76130c4e8b726e`。上轮 N4d3a [标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53029132096)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53029132133)取消；新提交远端结果另行记录。

当前范围为所声明的有限原生电气事件计划和真实离散定位，不是任意连续根求解、冲击/状态重置、拓扑改变、图形化编辑器、MATLAB/Simulink 全兼容、外部对拍或速度领先结论。
