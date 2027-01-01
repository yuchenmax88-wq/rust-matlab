# Exact open conductance and mode-aware voltage gauge (N5b1b1)

[English](#english) | [简体中文](#简体中文)

## English

The shared native MNA diagnostics now accept a genuinely nonnegative conductance through the explicit `JobBudgetV1::bind_native_mna_source_v3` host API. The canonical tag 10 SI parameter admits raw +0.0 or -0.0 as a true open branch. The actual source pin retains its original bits; the authentic paid source descriptor records whether a zero conductance exists. Negative finite nonzero conductance receives its distinct typed refusal. Old V1/V2 source, carrier and drive admission remain unchanged.

The same compiled numeric residual/Jacobian stamp and physical law return exactly zero current/derivative/power/interval work for a zero branch, **before** evaluating an irrelevant terminal potential difference. No tiny replacement conductance or artificial grounding, no second solver, no guessed terminal voltage. In particular two finite opposite maximum-magnitude node values may yield the exact open law zero without impossible subtraction. The structural contacts remain defined; true numerical CSC can have zero actual entries.

`JobBudgetV1::diagnose_native_mna_voltage_gauge_v1(&actual_evaluation,&cancel)` is a standalone diagnostic on a real authenticated final or raw MNA evaluation, using actual source, structure, mode, history and effective device parameters. The shared disjoint-set implementation evaluates the *voltage dependencies of the actual equations*, not simply a drawn connection graph. Capacitors participate in all admitted modes; inductors reference voltage only in BE/BDF2, not fixed-current Initial/Event. An independent current source or CCCS does not anchor a voltage. A VCCS uses the genuinely nonzero-gain sense voltage only; VCVS uses its output and nonzero-gain sense, CCVS its output. A zero conductance adds no voltage dependency.

A first actual node in a component not electrically referenced to ground yields the deterministic typed Floating witness (common-mode voltage freedom). Referenced means all tested voltage-dependency components connect to the actual ground reference; it is **not** a complete Jacobian rank or DAE uniqueness proof. Gauge uses exactly two real scratch roles (parent U64, rank U8), requested 9(N+1) bytes, not a process RSS claim. Independent actual 100,000-node grounded chain: 25N+66 authorized work; floating chain with last zero bridge: 22N+64, actual first mismatch. No new numerical owner/pin, true paid traversal, cancellation/refusal and capacity cleanup.

**No accepted zero-conductance state is introduced in this round.** All existing accepted-state paths refuse an authenticated source containing G0 at the common real source/guess binder, even if the old V2 drive happens to override that branch with a positive value. The old positive path is still usable. The subsequent explicit OpenPermit acceptance must run gauge and [the actual converged CSC certificate](NV-NATIVE-CSC-RANK.md) then the existing strict physical audit before publication, regardless whether the guess was already adequate. No claim of arbitrary ideal switching, driven zero, file/CLI/GUI support, or general rank.

### Independent evidence

92 exact device/mode graph cases (50 referenced, 42 floating), ±0 raw source/old-domain refusal, extreme finite ±MAX irrelevant subtraction, genuine anchored electrical F/J and physical zero branch, actual RC/RL Initial/BE/BDF2/Event raw history and physical checks, existing direct/driven open-source acceptance refusal with genuine positive lineage1 afterward. Actual two 100,000-node V scenarios (referenced and floating) plus independently constructed R 100,000-node anchored and floating chains, exact cap and one-short, actual metadata/descriptor identity / foreign context and cancellation/allocation/drop probes. Frozen V/R fixtures under `validation/native-mna-voltage-gauge-v/` and `validation/native-mna-voltage-gauge-r/`.

Actual local gates: 1,615 default and 1,653 expanded tests, zero failures, 66 explicitly ignored (the two new real 100,000-node V cases separately executed). Fifteen new focused public/private tests passed Debug/O3 and direct optimized 1 MiB stack, and both new 100,000-node real V tests passed direct optimized 1 MiB. All three strict Clippy configurations, 49 acceptance checks, existing Node/WASM including actual schema6 V36 and R, four byte-identical offline artifacts, 80+82+11 actual historical raw output/fee/status groups, actual schema5 24-transition and schema6 49-state/24-event records and four actual schema6 CLI cases passed. Native release ELF SHA-256 `0d9b51cf2a6033dce798f4c1e5ca580dbf4ca1ea8896127ead8bf1faf623723e`. New remote CI independently verifies this revision.

## 简体中文

现有统一原生MNA通过明确的V3宿主源绑定支持真实非负电导G10；+0/-0均表示数学上真正开路，原始浮点位保留，真实已计费源扫描标记是否存在G0。负的非零有限电导明确拒绝，原有V1/V2接口、文件和驱动的语义不变。

同一数值残差/雅可比及物理定律在无关端口压差计算之前精确返回零电流、零导数、零功率和零区间功，不补极小导纳、不增加假地、不增加备用求解器。数学上没有必要作压差运算时不会因此引入浮点溢出。

新`diagnose_native_mna_voltage_gauge_v1`诊断真正已认证的MNA求值，按**实际方程的电压依赖**而非画图连线：电容所有允许模式引用电压，电感仅BE/BDF2引用，独立电流源和CCCS不提供电压参考，VCVS/CCVS输出及非零增益相关电压输入按实际方程处理，G0不增加电压依赖。返回实际参考组件或首个浮动节点见证。已参考并不意味着完整雅可比满秩。本轮真实两份工作区Parent U64和Rank U8，请求9(N+1)字节，十万节点锚定链实际工作25N+66、浮动链22N+64，按实际资源计费、取消、释放。

**本轮只提供真实零电导诊断，不发布零电导接受状态。** 旧直接/驱动共用接受入口对含G0的真实源仍明确拒绝，即使旧驱动给其正值；下一轮才会对真正收敛的共享求值依次进行参考诊断、实际CSC秩证明和原有严格物理审计，再发表状态，而不是伪造接受结果。

92组独立设备/模式依赖参考（50有参考、42浮动），极限有限电压正负零开路、真实RC/RL四模式原始物理审计、旧直接与驱动接受拒绝、随后真实正常正电导谱系1。真实十万节点V两种规模和独立R锚定/浮动链、精确资源边界、真实取消和回收均实测。

本轮实际默认1615、扩展1653项零失败，66项明确忽略（新增两项真实十万节点V已单独实跑）。15项独立新公开/私有测试通过Debug/O3/直接优化版1MiB栈，两项真实十万节点V通过直接优化版1MiB栈。三套严格Clippy、49项验收、实际旧Node/WASM与schema6 V36/R、四个离线产物逐字节一致、80+82+11组旧真实原始输出/费用/状态、schema5真实24事件长记录及schema6真实49状态24事件长记录和四个实际schema6 CLI结果均通过。原生release ELF SHA-256 `0d9b51cf2a6033dce798f4c1e5ca580dbf4ca1ea8896127ead8bf1faf623723e`，新远端CI独立验证。
