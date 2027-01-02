# General adaptive native SI file and CLI (N6b3)

The general sparse MNA/LU adaptive controller has a directly usable, offline file and command-line service. The service uses the same real controller, accepted-state history, linear policy, physical validation and paid observation path as the native host. It does not calculate a second trajectory for reporting. There is no dependency, network connection or new numerical solver.

## Run an editable engineering example

The [authored example](../validation/native-general-adaptive-file-v/fixtures/rl.txt) is an actual coupled RL system with a driven voltage rail. Text7 has six explicit counts in its header (`nodes devices parameter_words driven_count knot_count guess_words`), bare decimal node indices or `gnd`, and sections `[topology]`, `[parameters]`, `[driven]`, `[knots]`, `[amplitudes]`, `[guess]`, `[end]` followed by real EOF. SI parameter/guess units and actual canonical V3 drive validation apply. The file is not a scheduled list of solver steps: it holds the model, drive and initial guess; the controller chooses the next step under the caller's explicit policy.

From the repository root, on a Unix-like shell:

```sh
cargo build --release --locked --offline --bin ruat
DECK=validation/native-general-adaptive-file-v/fixtures/rl.txt
target/release/ruat native-physics-general-adaptive "$DECK" --observe-all \
  --initial-time 0 --end-time 0.5 --minimum-h 0.125 --initial-h 0.5 --maximum-h 0.5 \
  --absolute-v 1 --absolute-a 0.25 --relative 0 \
  --max-total-attempts 4 --max-consecutive-rejections 2 \
  --correction-profile ordinary-f64 --correction-scaling none --correction-fill-slots 25 \
  --solve-audit exact-componentwise --solve-relative-tolerance 0 \
  --terminal-scaling none --terminal-fill-slots 25 \
  --resident-bytes 134217728 --work-credits 1000000000 --payload-bytes 33554432 \
  --metadata-bytes 8000000 --owner-slots 512 --pin-slots 512 --reservation-slots 256 \
  --input-bytes "$(wc -c < "$DECK")" --response-bytes 4194304 > trajectory.ndjson
```

Use `--observe-range 3:2` instead of `--observe-all` to select the two branch currents. The selection changes output, not the actual solve. Explicit limits admit the work and output; insufficient limits are typed errors rather than hidden numerical changes. The dedicated service accepts Text7 only, not other native file versions or MATLAB files. The general linear policy is the same actual policy as timed-plan general MNA, with certified terminal pivot evidence. Exit `0` = genuine Finished trajectory, `3` = genuine deliberately stopped trajectory, `2` = ingress, authentication, lower solver or output failure. On failure a prior complete flushed prefix may survive; there is no invented footer. If cancellation occurs after actual footer flush, the actual footer remains, even if the command returns failure.

## Library contract and schema 9

`quote_native_physics_text_general_adaptive_file_context_v1` quotes the actual host/file metadata roles; `run_native_physics_text_general_adaptive_file_v1` streams to the supplied writer with caller cancellation. Options comprise the existing adaptive file policy and explicit `NativeMnaGeneralLinearPolicyV1`. Six actual input owners and EOF precede computation. Schema9 records header, state begin/initial proof/observations/state end, round begin, actual trial step and proof frames, round end, and end. Initial and trial terminal factor descriptors come from the actual proved solver result, including canonical source identity and rank evidence; a trial is never called a published state merely because it was computed. The accepted and emitted prefixes differ while actual output is pending. Each frame is bounded by the shared 4096-byte line buffer. Happy-path output is NDJSON; nested authentic typed failure diagnostics are emitted separately to stderr. The general file service is new, not a recorded decoder or browser viewer upgrade.

The independent verifier [source and fixtures](../validation/native-general-adaptive-file-v/) uses separately authored SI decks and exact Python Fraction references. Run it on the real executable (not a mock):

```sh
python -B validation/native-general-adaptive-file-v/score.py target/release/ruat target/proof-general-adaptive --scale
```

## 简体中文

本阶段将同一个通用稀疏 MNA/LU 自适应控制器接入真实可编辑工程文本和离线命令行，使用相同求解器、历史状态、线性策略和物理审计，不为输出重新计算轨迹。上方命令可直接使用实际耦合 RL 例子；`--observe-range 3:2` 只输出两个支路电流，不减少实际求解工作。Text7 的拓扑端子采用十进制节点号或 `gnd`；六段带 SI 单位的输入加 `[end]` 与真实 EOF。控制器根据初始步长、允许误差、节点与终止时刻自动控制步长，不需要用户逐步编写时间计划。用户显式提供内存、工作量、输入输出等资源预算。错误不会暗中降精度或伪造完成状态。

Schema9 的初始状态、试算证明、真正提交的中间及最终状态分别记录，保留真实已接受与已输出前缀。试算被拒绝时不会成为已接受历史。退出码 0 为真正完成，3 为主动明确的停止，2 为输入、认证、求解或输出错误；后者只保留真实已输出内容。不承诺任意电路、连续误差证明、MATLAB 文件或语义兼容。本阶段不新增查看器支持。

## Actual verification and scale evidence (2027-01-02)

All 28 independent actual CLI cases passed (7 genuine Finished, 4 deliberate stopped, 17 typed failures). The connected scale deck contains **99,999 nodes, 299,997 device records, and 100,001 unknowns**. Three controller rounds performed nine real lower solves (reject, accept, accept). Five committed states, 500,005 observed coordinates and 15,667 actual frames were independently checked, including the proof and exact owner/lineage fields. The actual full output is 42,870,009 bytes, SHA256 `3f729dc250c196631d8fdb94be04b0505e7da14723b25c1e4b68017078fe73f9`; final optimized cloud Linux execution took 3.329884 s, with logical ledger peak 59,201,456 bytes (not physical RSS). This is one particular sparse synthetic benchmark, not a MATLAB speed comparison. The branch-range replay independently produced 10 observations and the same nine real lower proofs.

The shared error-transport path now uses compact private leaf errors with actual public diagnostic projection, and separates genuine identity/time phases. No stack limit, numerical tolerances, tariffs or acceptance tests were reduced. Earlier Windows GNU standard/opt-in N6b2 Debug failed on a genuine stack overflow in a private controller boundary fixture, although the dedicated optimized controller jobs on both platforms succeeded. The new candidate passes all 12 focused file/host checks and the previous 2 controller checks on the standard local Debug stack; all 12 file/host checks also pass O3 and direct optimized 1 MiB. Remote Windows validation of this candidate remains pending. Two previously timed-out opt-in Windows jobs have expanded CI time allowances, with every existing check retained.

Full cloud Linux gate: **1,898 default / 1,936 expanded tests, zero failures**, 88 explicitly ignored. All 49 acceptance checks and three strict Clippy configurations passed; 84 actual schema9 stdout/stderr/status files are byte-identical before and after the compact error corrections, as are 92 schema8/29 schema7 and 173 historical raw groups. Older actual scale regressions, long traces and offline WASM (45 actual schema8 projection cases) passed. Canonical release executable 8,902,720 bytes, below the 9 MiB cap; SHA256 `4b630e8752897fecf2858c4dcd7d8a1f6fd7d432a6a5b201c36fbbc1d2490b79`.

[Actual score](../validation/native-general-adaptive-file-v/actual/ACTUAL-CLI-SCORE.json) · [Full gate counts](../validation/native-general-adaptive-file-v/actual/ACTUAL-GATES.json) · [Real normal output](../validation/native-general-adaptive-file-v/actual/normal.ndjson) · [Real typed failure prefix](../validation/native-general-adaptive-file-v/actual/floating.ndjson) / [stderr](../validation/native-general-adaptive-file-v/actual/floating.stderr) · [Scale range output](../validation/native-general-adaptive-file-v/actual/scale-range.ndjson) · [Frozen specification](../validation/native-general-adaptive-file-v/actual/FROZEN-IMPLEMENTATION-CONTRACT.md).

### 实际规模与回归验收

28个独立真实 CLI 工况全部通过：7正常完成、4明确停止、17真实类型化失败。连通稀疏规模为99,999节点、299,997器件、100,001未知量，三轮（拒绝、接受、接受）、九次真实下层求解，五个提交状态、500,005个实测观测值及15,667帧全部独立核对。完整原始输出42,870,009字节；云Linux优化版实测3.329884秒，账本逻辑峰值59,201,456字节（非物理RSS）。仅为特定合成稀疏算例，不是与MATLAB同机同精度对比。支路范围独立再运行也验证全部真实求解证明。

共享底层错误传递改为紧凑私有原因与真实完整诊断映射，实际认证/时间阶段拆分；不扩大线程栈，不修改精度、收费或验收阈值。上一轮N6b2的Windows GNU Debug CI真实栈溢出，虽专用优化规模Linux/Windows均成功，本轮仍须远端Windows实际确认。当前本地标准调试栈12项新专项和2项旧控制器专项通过，12项新专项O3及直接优化1MiB均通过。默认1,898、扩展1,936项零失败，88项明确忽略；49项验收、三套严格Clippy、84份新输出逐字节、92/29份旧schema8/7和173组历史原始输出逐字节、旧规模及离线WASM全部通过。原生发布构建8,902,720字节。下一步转向主计算运行时中的原生CSC和稀疏求解复用，不在旧隔离解释器重复实现。
