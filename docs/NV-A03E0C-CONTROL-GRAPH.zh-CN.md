# Numveris / RUAT · E0c 类型化控制图与调度器

> **2026-12-27 C6b/C6c：** [实际同一调度器测试专用验证](NV-A03E0C-C6B-MIXED-EXECUTION.md#中文说明) 已按原 VM 双探针修正历史预算，并 [完成冻结受限范围的全取消及恢复验证](NV-A03E0C-C6C-EXHAUSTIVE-CANCEL.md#中文说明)。生产路径不变，C7 公共混合入口仍关闭，后续见 [公开宿主门禁设计](NV-A03E0C-C7-PUBLIC-MIXED-DESIGN.md#中文规划)。

> **2026-12-27 门禁进展：** [C6a 混合控制静态资格验证](NV-A03E0C-C6A-STATIC-MIXED.md#中文说明) 已通过受限静态测试与独立抽象资源校核。未改变 C5 生产调度器，不代表 C6b 真实混合执行、实际轨迹或 C6c 取消回滚已验证，C7 仍关闭。

**独立架构审计 · 2026 年 12 月 27 日 UTC · 拟议工程设计 · 未实施，未作发布决定**

[English primary edition](NV-A03E0C-CONTROL-GRAPH.md) · 简体中文全文

**建议先批准静态投影和兼容基线。** 先证明借用现有计划形成的类型化描述能逐一还原原计划。再把三条控制路径逐条迁到同一个串行调度器。保留现有准入边界、记账策略及对外投影。三种控制形式的旧生产调度循环全部退出后才开放混合程序。任何旧可观察行为改变都阻断切换。

| 决策点 | 范围 | 放行证据 |
|---|---|---|
| 先做 C0–C1 | 仅测试契约和结构投影 | 独立构建冻结样例，逐字段与负例比对，无新增生产路径 |
| 有条件开展 C2–C5 | 共用一个执行器，依次迁移分支、循环、调用 | 每入口每平台单独判定，演练回退，不新增公开方言 |
| 暂缓 C6–C7 | 首次结构化组合与后续宿主实验入口 | 独立数值、轨迹和所有权证据，控制成本有界，旧入口无变化 |
| 另案评审 | 持久 IR、通用循环、N 维执行、并行、代码生成、设备或时间调度 | 每项重新定义契约并独立验收 |

**实施基线（C0，12 月 27 日已核对）。** 下文原始源码审计固定在 `abbf20b`，实际实施基线为 [`47d1990`](https://github.com/yuchenmax88-wq/rust-matlab/commit/47d1990756e4919d747dbd2aa7ae373022d0b526)。[E0b2b2 可信源码对照](NV-A03E0B2B2-TRUSTED-SOURCE.md#中文说明)仅用于测试，不增加生产控制路径。[默认](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52084442738)与[可选功能](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52084442762)共八项作业均通过；Linux 默认 733、运行时功能 769 项，Windows 默认 732、运行时功能 768 项，均零失败、两项忽略，双平台 49/49 理想数值验收。旧的发行构建产物与前一提交逐字节一致。本文件是规划稿，发布文档不代表 C1–C7 已实现或发行。

## 1. 证据与范围

**审计基准**为 [`abbf20bbd69a0d57de69865eb3d9cd1b8be31123`](https://github.com/yuchenmax88-wq/rust-matlab/commit/abbf20bbd69a0d57de69865eb3d9cd1b8be31123)。按[交接页](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/PROGRESS.md#L1-L35)，该版本处于 E0b2b1。[原架构文档](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NUMVERIS-ARCHITECTURE-AND-GATES.md#L1-L10)起初以 fa0c0aa 为基准。本次用其中的[值与编译器](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NUMVERIS-ARCHITECTURE-AND-GATES.md#L114-L137)、[验收](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NUMVERIS-ARCHITECTURE-AND-GATES.md#L216-L223)、[测量](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NUMVERIS-ARCHITECTURE-AND-GATES.md#L249-L283)及[监管](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NUMVERIS-ARCHITECTURE-AND-GATES.md#L596-L623)规则审查新代码。依委托说明，后续 E0b2b2 只在测试构建逐字段对照可信请求，作为前置门禁。它的确切提交、差异和通过日志不在本次固定版本内，执行前需复核。

已阅读公开文件并核对[默认作业](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52081702554)（2/2）和[可选作业](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52081702666)（6/6）。[Linux GNU](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52081702666/job/161039801947) 与 [Windows GNU](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52081702666/job/161039801610) 运行时日志均含固定提交、7 个成功的 E0b2b1 测试、16 次 v7 计算、36 次拒绝、16 个破坏记录对照、4 个旧版标准输出摘要及三个宿主示例各 24/30/95 个破坏记录对照。这些仅是历史结果。此次独立复算了第 8 节算例。未构建 Rust、运行产品、触发新 CI、测速、测试设备或修改仓库。

**边界。** 保持 Rust、现有标准库依赖范围、离线运行、默认特性及 RC 不变。`runtime-foundation-experimental` 继续显式启用。范围限于有界原生程序控制。调度验证不支持声称 MATLAB 语言等价、已实现 Simulink 时间语义或 Simscape 物理语义、真实设备有效、加速或可发布。

## 2. 决定架构的源码发现

| 固定版本证据 | 机械推广的失效方式 | 设计决定 |
|---|---|---|
| [区域降低](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/control.rs#L134-L176)为整个环境发出输入寄存器并有序写入。[E0a](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/region_execution.rs#L24-L95)安装约束，调用一次 VM，绑定前观察，一次绑定后运行后置钩子。 | 另写求值器、合流重放绑定、跳过空区段都会改变探针顺序、别名或前缀计数。后置钩子可能在修改后失败。 | 保留该边界。只有事务拥有暂存帧。零内核也计入实际区域入口。 |
| [分支](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/native_branch.rs#L414-L478)使用谓词寄存器，只走一臂并核验合流。[单阶段宿主](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L647-L745)会申请保留寄存器，最后再清空。 | 每条边一律释放会破坏谓词并漏算双阶段中间背板。保留所有循环代次则破坏滑动存活集。 | 按区域用途与外层事务标注寿命。v6 生产者继续作为不透明阶段。 |
| [循环](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/repeat.rs#L104-L153)闭合携带变量的容量。[调用](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L430-L506)按出现位置展开守卫。[函数提交](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L1450-L1467)要求静态次数与最大深度完全相等。 | 同形视图可持有不同父背板。跳过调用或零次循环使无条件等式失效。仅比较上限又会漏掉少执行的步骤。 | 分开定义、静态出现位置、动态访问及选中路径证明。旧调用仍要求精确相等。 |
| [循环语法](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/control.rs#L956-L1004)及[函数语法](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/control.rs#L1202-L1255)限制组合。[循环验证](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/control.rs#L1056-L1104)和[帧验证](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L241-L330)检查源码元数据。 | 放宽旧解析器会改变原拒绝行为。调度器另行解析可能与编译器不一致。 | 保留旧解析和验证。后续混合前端经公共类型化构建接口降低。正常重放不额外降低。 |
| [原始凭据](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation.rs#L583-L625)及[交换区域示例](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03E0B2B1-CONTROL-WITNESS.md#L5-L54)保护已有外层计划。 | 可独立修改的后继表能把真实区域导向错误位置，同时保持全部旧摘要。 | 初期只允许临时、已核对的计划投影。不接受外供执行表，不新增公开哈希。 |

## 3. 统一的类型化控制表示

### 3.1 所有权与有效期

初期以现有不可变计划及其验证器为唯一存储表示。从已验证字段和现有预算结果借用形成控制图视图。块 ID 可以是带角色标记的旧计划索引，后继由角色和获准结构决定。按需计算转移，避免每次重放再建一份拥有数据的图。沿用共享原始源码、字节范围、有序指令、区域凭据及守卫对象。跟踪用途不得克隆载荷或额外持有值的强引用。见[源码所有权](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03E0B1-SOURCE-OWNERSHIP.md)与[重放观察器](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation.rs#L636-L659)。

调度器只接受私有、单次任务有效的准入对象，借用已验证计划、有效限额、守卫上下文、实际绑定、保留模式和探针策略。只有相应入口通过所有检查才能构造，构造阶段排除计划与预算错配。更换输入或阶段必须重新准入。失败后不能自动改走旧路径重跑。仅将来的混合计划可经同一接口读取编译器一次生成且验证过的不可变块表。

### 3.2 记录和边

| 记录 | 最少字段及不变量 |
|---|---|
| 程序、定义 | 源码所有者、摘要、语言与数值配置、根定义、有序形参槽、返回槽或顶层输出、入口块、词法作用域、类型化区域引用。ID 私有，一次编译内依源码顺序稳定。 |
| 块 | 所属定义、块 ID、源码范围、类型化输入槽及版本、可选数值区域、有序输出绑定、唯一终结指令、守卫索引、效果与寿命描述。区分没有区域与已有空区域。 |
| 槽 | 作用域内符号 ID、值版本、种类、形状、值约束、布局和背板上界。静态描述、可接受存储和实际视图身份分开。沿用现有 `Desc` 和守卫，禁隐式转换。 |
| 边 | 来源、角色及序号、唯一目的、有序实参到目的块参数的映射、允许的作用域变化、已核对容量传递、释放点及源码范围。边传不可变句柄，不含可执行脚本文本。 |
| 静态出现位置与动态访问 | 静态调用路径、调用点、区域步骤和闭合容量上下文选择守卫。动态访问再加调用流水号与循环迭代向量。同一函数可以有一个函数体、多个上下文。旧 ID 严格沿用旧展开顺序。 |

采用带显式块参数的基本块。合流是有多条有序入边映射的目标块，无需数值 phi 内核。`Jump` 仅有一个后继。`Lt` 消费两个已检查的有限标量，真、假后继有序。`LoopHead` 根据只读次数槽和迭代游标选择循环体或出口。只有 `Latch` 能推进对应循环并回到其头部。`Call` 指明已验证定义、实参槽、单一目标和续点。`Return` 只能恢复匹配的帧。`Finish` 只允许在没有未完成控制的根帧。失败和取消边携原始位置进入事务唯一的中止出口。禁止隐式落入、任意跳转、从图调用宿主回调或隐式重试。

### 3.3 验证器与合流

1. 遍历前先查长度、索引、源码归属和范围。要求单入口、目标存在、每块一个终结指令、各定义结构可达、所有正常路径都返回或结束。常量谓词也验两臂。拒绝跳入分支、跨帧跳转或跳进循环体。去掉声明的回边后每个定义必须无环。对应循环头须支配回边，每个结构只有一个入口和正常出口。拒绝递归及无界栈增长。
2. 验证每个读取在每条前驱上已定义，类型及数值配置一致，形参数目和实参次序相符，所有返回路径都定义所声明结果。出边使用前驱末端的槽版本。替换目标前读完所有来源，交换也遵守此规则。区域内按源码顺序重绑定。旧适配器核对已绑定映射，不再次插入值。
3. 依照 [joined](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/control.rs#L186-L203) 和[合流容量](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/native_branch.rs#L291-L307)，名称集合、种类、形状相同。适用时保留 `nnz` 取最大值规则。每个目的槽在布局合法前提下取入边完整背板容量的最大值。保留所选偏移、父背板及符号位。先用所选边自己的较紧上限，再验合流上限。父背板大小不同本身无需复制。
4. 循环具有类型化入口、回边及零次出口映射。只能携带已有名称，每次赋值描述不变，次数只读。以 `C₀ = entry caps` 起步，逐分量求 `Cᵢ₊₁ = max(Cᵢ, transfer(body,Cᵢ))`。先验语义再传容量，MAX 为零也一样。按闭合上界重新估算循环体及后段，证明每条回边都满足。旧分析迭代上限不变。新受限图只允许选择输入容量、常量或最大值。用有限工作队列在该有限集合上证明收敛，拒绝不支持的增长或分析超限。
5. 图合法仍可能执行错误程序。依独立预期源码结构核对角色、顺序、谓词索引、分支方向、回边目标、返回目标、范围、寿命和守卫选择。旧适配器在测试门禁核对这一对应关系。所有运行时后继均由已验证的不可变字段导出。不能因结构合法就接受可修改的旁路表。

## 4. 调度、帧与事务

### 4.1 一套转移顺序

任务拥有私有根会话、活动会话、帧元数据、循环栈、程序计数器、当前守卫、标量计数、固定根、待提交保留区、暂存收据及取消适配器。初期沿用现有会话映射。槽号只用于分析，同时替换存储会使所有权回归难以定位。执行使用有界显式栈。迁移期间可保留验证器现有的有界递归。

1. 只取当前块。索引前核对访问和守卫。混合配置消费一个预准入的调度单位。只触发入口契约规定的探针。不得在旧路径每条边额外轮询公开取消标志。
2. 有区域时，向 `execute_numeric_region` 传最后一个私有会话及活动祖先，配准确估算、寄存器上界、前缀、寿命及钩子。沿用 E0a 一次 VM、一次绑定、后置检查的顺序。禁运行未选臂、推测、融合、重排或为测量重复运行 VM。
3. 执行一个终结指令。`Lt` 严格小于，相等含 ±0 走假臂。旧谓词操作数明确来自前段寄存器。混合图可读绑定后的已核对帧槽。循环在规定位置只读取一次合法次数，冻结该值，循环体从 1 编号，仅在成功回边后推进。零次仍经过前后段。旧次数须为单独声明、位于 [0,MAX] 的有限整数，MAX 为规范十进制且 ≤64。见[循环契约](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03C-REPEAT.md#L11-L29)。
4. 调用时将父帧暂停在续点。保存调用者身份、目标槽、预期描述与容量、调用范围、内核前缀、循环栈基址和静态出现位置。任何名称被遮蔽前核验有序实参。压入仅含形参的新会话，允许重复句柄。禁止向父帧查找局部变量。旧[限制](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03D-FUNCTIONS.md#L5-L24)仍为至多两个可达定义、深度二、展开调用 64 次。
5. 返回时核对帧及循环深度。保住唯一返回句柄，趁子帧仍在核验类型与容量，再弹子帧、绑定父帧目标、释放临时句柄、核对调用者边界并观察存活集。先记完成，再触发返回后探针。仅一次恢复所存续点。见[返回顺序](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L1298-L1374)。
6. 根结束时按原顺序查精确路径义务、帧和循环闭合、保留顺序、最终守卫、固定引用、收据一致性及剩余提交探针。只在最外层发布一次。任何拒绝均丢弃全部私有帧、待发输出、状态增量、推测计数和未完成编码。只返回契约允许的诊断前缀。调用者输入、固定引用、已有结果句柄及可复用计划均须不变。

### 4.2 适配器及其职责上限

| 适配器 | 图形与策略 | 禁止的捷径 |
|---|---|---|
| 分支 | 前段 + Lt → 真臂或假臂 → 合流后段 → 结束。后段前检查合流。固定四个区域计数，未选为零。 | 从重绑定名称重算谓词，过早丢弃前段寄存器，谓词计为内核。 |
| 循环 | 前段 → 循环头 → 循环体及回边 → 循环头或后段 → 结束。每次使用同一闭合容量。 | 展开源码，只按实跑次数估算，区域检查成功前增加完成数。 |
| 函数 | 按旧步骤顺序投影。区域进入下一步，直接调用进入定义，子帧末步返回。迭代调度。 | 把整个子结果映射复制给父帧，按含子调用的返回计数累加全局内核。 |
| 双阶段 | 现有双案例、稀疏生产者、交接、分支消费者、逐案例账本和编码器留在迁移的内层控制之外。 | 把生产者完成、案例一完成或单个字段编码成功当成发布。 |

适配器可提供不可变描述、生命周期钩子及收据投影。只有调度器选择下一块、压弹控制栈和推进进度。若适配器接收“运行子树”回调，或某个图指令直接调用整个旧运行器，则拒收。除结果外还需查调用点。新混合前端必须组合已有终结指令，不能增加第四条调度循环。

## 5. 所有权、存活性与准入

### 5.1 可观察寿命

**旧分支。** 三个实际执行的数值区段均保持 `RegisterLifetime::Retain`。前段寄存器跨过谓词前后两个探针。有保留目标时，按指令顺序将前段、所选臂、后段全部寄存器含重复项依次存入私有待提交向量。仅在 BeforeCommit 成功后预留空间并追加到调用者目标。无保留目标时维持原局部寿命，包括谓词消费后释放前段。普通 CLI 不承诺持有整条轨迹。单阶段宿主返回前清空临时向量。双阶段在任务账本计入中间寄存器及绑定。消费者账本增量仍须等于新生成稠密字节。见[分支提交](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/native_branch.rs#L444-L479)、[账本](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L805-L838)与[双阶段提交](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L1270-L1320)。

**循环与函数。** 保持 `RegisterLifetime::Drop`。绑定前按实际分配去重，统计固定根、全部活动会话和整个寄存器向量的并集。只做一次有序绑定。先释放寄存器再核对边界，测量固定根加活动根。调用进入和弹帧后返回分别观测。转移时临时返回句柄必须存活。禁止为指标保留旧代。即使另外测内部峰值，也保持旧收据的采样口径。见[循环测量](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/repeat.rs#L481-L542)和[帧测量](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L1313-L1362)。

**混合配置。** 初期采用滑动释放。谓词槽、边实参、暂停父帧、临时返回值、不可变输入、固定引用、字面量和请求输出均保留到最后使用。不能因循环体含分支就跨轮保留整组寄存器。若后续谓词用临时寄存器，明确借用到判定完成，两条出边均在下一区域前释放。旧分支另保留原策略。静态存活分析把后继活参数沿各边实参映射反推，对可能后继取并集，在槽版本上迭代 `in = uses ∪ (out − defs)` 到不动点。计入取消与提交义务。首次迁移只将此分析用作核对器，禁止删除旧可见绑定或提早到旧观测点之前释放。

**别名测试。** 分别记录句柄、底层分配和含偏移可见范围的等价类。另行对比位值。短视图占用整个父背板。公开证据不含指针值。现有 [COW 编辑](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime.rs#L297-L337)复制规范可见元素，检查精确分配及接管，再记录分离和字节。即使引用看似唯一也维持此语义。不得从引用计数、描述相同或数值重复推断独占。条件允许时分别用弱引用检查对象和背板。

### 5.2 保留原预算口径

B 为准入数值背板字节，W 为抽象工作量，P 为逻辑载荷字节，R 为响应预留。G 为可能生成的背板，L 为数值区域旧载荷，H 为既有绑定或边界成本。F 是相应输入、固定引用和计划字面量按真实分配去重后的背板并集。每步加乘均先检查溢出再分配。下式用于核对现有代码，不授权替换其检查顺序或错误映射。

| 入口 | 准入不变量 |
|---|---|
| [原生分支](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/native_branch.rs#L233-L339) | 计入前段、**双臂**及后段。B 含保留输入、去重字面量和可能输出背板。W 为旧工作、视图工作及 4 个比较单位之和。P = ΣL + B + R。保留指令、赋值及字面量总限制。 |
| [循环](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/repeat.rs#L311-L380) | B = F + Gpre + MAX·Gbody + Gpost。W = Hhost + Hpin + 4 + Wpre + Hpre + MAX·(4 + Wbody + Hbody) + Wpost + Hpost。P = B + Lpre + MAX·Lbody + Lpost。不透明结果 R = 0。 |
| [调用](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L804-L890) | B = F + 按展开位置求和的 ΣG。W 包括宿主、固定引用、区域工作及边界、进入与返回各 4、形参绑定、返回绑定、调用者边界。P = B + ΣL + 形参及返回载荷。R = 0。 |
| [双阶段](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L1106-L1138) | B = F + 2·new6 + 2·out7。W = W6 + 2·W7 + binder。P = B + response6 + 2·L7 + R。保留稀疏专用估算和证据预留，维持现有倍数。 |

### 5.3 新组合另需控制预算

首个混合配置对 G、W 和载荷按顺序相加、双臂相加、循环体乘最大次数、调用按出现位置展开，并检查溢出。公共前段、合流和后段只在所属范围计一次。冷路径字面量也固定计一次。显式计入选择、次数读取、含最后退出在内的循环头测试、回边、全部边界验证、参数与返回核验、跟踪与编码。动态访问上界按顺序相加、互斥分支取最大、循环体乘 MAX 再加控制步骤递推。即使访问界取较大值，两臂都要验证。入口、出口和零内核块仍耗预算。路径可能未启动内核就用完获准步数。

新配置可执行前，须限制源码与 AST 深度、块、边、边参数总数、定义、调用深度、展开数、嵌套、调度次数、容量分析更新次数、活动句柄、保留引用、跟踪记录及字节数、验证器内存和取消延迟。分别计固定计划、单任务临时空间、数值背板、编码响应与进程 RSS。账本每插入一次都线性扫描，整次普查可能达到平方成本。要核算比较次数或证明替代方法有界。溢出或分析超限须在数值工作前拒绝。不得暗中降低旧准入容量来支付新元数据开销。旧入口开销若无法限制在获批范围内，则暂停切换。

## 6. 错误优先级、取消及回滚

### 6.1 按入口冻结

下表每行从左到右。N 表示原数值凭据核对，O 表示原外层凭据核对。保留各验证器内部检查次序。以最先失败者为准，包括 ROOT 与源码位置的差别。禁止按节点编号或严重程度排序错误。

| 入口 | 数值执行前的必需顺序 |
|---|---|
| [分支结果](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime.rs#L793-L826)及[内层分支](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/native_branch.rs#L414-L429) | 公开取消 → 驻留参数 → 结果合法名 → 编译 → 查结果及响应界。内层 Entry → 实参准入与身份、形状、区域、谓词、合流、B/W/P → N(前、真、假、后) → O(分支) → 可选父 O。另保留 CLI 参数及文件错误。 |
| [独立阶段](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L721-L745) | 限额 → 计划验证 → 取消 → 扣绑定工作 → 绑定 → 引擎入口与实际检查、N、O 及父 O。该入口取消并非最先报告。 |
| [双案例预检](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L1066-L1138)及[启动](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L1161-L1216) | Entry → 限额及双方计划 → 边、引擎、固定引用和绑定成本 → 两案例实参绑定 → 声明成本及按需核验证据角色 → B/W/P/R → 生产者 N → 消费者 N → 生产者 O（内层、宿主）→ 消费者 O（内层、宿主）→ 首个生产者。保留逐阶段实参检查。 |
| [循环](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/repeat.rs#L564-L614) | Entry → 限额 → 验证及闭合 → 绑定 → BeforeCount → 次数校验 → AfterCount → 固定引用与任务 B/W/P → N(前、体、后) → O。非法次数先于过期原始凭据。 |
| [函数验证](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L688-L727)及[启动](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L1416-L1450) | Entry → 限额 → 核源码、调用图、帧与各位置预算 → 绑定 → 固定引用与任务 B/W/P → N(先顶层，后沿用映射顺序的各帧，帧内依步骤) → O。即使执行访问定义顺序不同，预检顺序仍不变。 |

旧检查完成后若数值凭据过期，报告 `R_IR_COMPILER_WITNESS`。全部数值检查完成后原外层凭据过期，报告 `R_IR_CONTROL_WITNESS`。两者预检均在 ROOT，启动内核为零。更早的旧错误含原摘要非法仍归原类别。若适配器令过去可接受的输入新增失败，阻断迁移。理论上不应发生的内部错配须私下中止并阻止晋级。不能给旧例替换新公开错误。

### 6.2 失败前缀属于接口

- [VM](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation.rs#L1621-L1642) 在**每条指令**前轮询，输入指令也在内。字面量增加内核计数，输入不增加。不同探针事件可能具有相同计数。区域仅加一次既有前缀。双阶段在其边界仅加一次此前阶段的前缀。嵌套返回计数包含子调用，全局不重复累加。
- 保留 `code/start/end/kernels_started` 及各接口自己的附加项。宿主含阶段及案例，循环含阶段、轮次及完成轮数，函数含阶段、调用 ID、深度及完成调用数。保留原始源码字节、ROOT、范围端点、JSON 字段顺序、格式和退出码。用私有事件序号在相同前缀下精确重播取消。
- 依入口检查谓词前后、区域入口、每个 VM 轮询、入帧及返回前后、区域边界、交接、案例间、固定引用检查、阶段与双阶段提交以及序列化。循环在体边界探针前增加完成轮数。函数完成数在 BeforeReturn 和 AfterReturn 之间变化。[已有事件表](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L2016-L2051)可用作可执行模板。内核轮询可携指令范围，而控制轮询可能使用 ROOT 或调用范围。
- 证据 API 在完整有界字符串就绪前，已完成的不透明任务仍属私有。[序列化](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L1553-L1579)失败保留 serialize 阶段及最终前缀，不发部分记录。检查后置钩子错误、有条件注入的空间预留失败、数值溢出、首例后及最后一次轮询取消。失败后立即用干净输入复用同一计划，要求与新运行一致。协作取消目前没有实测中断时限。

### 6.3 仅针对混合配置的建议判定顺序

C6 前另冻混合诊断类别及源码范围表。对 M1 建议按入口取消 → 选项和输入规格合法性 → 全图有界结构、类型及静态守卫验证 → 实际绑定 → 次数探针与校验 → 任务 B/W/P/R 及控制限额 → 全部区域凭据再到图外层 → 准入启动。不得挪用旧错误码表达新控制限制。首错即停。n=0 的合法混合计划仍按 MAX 准入，轨迹和完成核对按实际零次。

每次获准转移消费待到达目标，产生唯一的下一义务或终态。调用记录唯一续点。回边结清本轮后才能开始下一轮。`Finish` 要求到达预期根出口、有序义务全部完成、除根外栈清空、进入与返回配平、最终别名和上界已验。测试中用独立参考核对轨迹。仅靠允许后继集合及未超限的计数无法证明每个必经访问都发生。

私有轨迹行记录任务与案例、事件序号、定义、静态位置、动态访问、迭代向量、深度、块、边角色、区域、阶段、源码范围、全局启动内核数、已完成调用与轮数、寄存器策略、别名类变化、前后存活字节和结果。验证方按顺序比较，直至含中止事件本身。不得调用调度器自己的后继函数生成预期轨迹。轨迹留在公开记录之外，观察器内存须有界。

## 7. 身份、源码对应与未来持久化

**区分三个问题。** 结构验证检查能否合法执行。原始凭据检查进程内内容是否仍与首次签发摘要一致。可信请求检查程序是否为调用者所要求。三者单独都不能确立数值正确性。现有[宿主](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host.rs#L419-L436)、[循环](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/repeat.rs#L196-L231)及[函数](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L640-L687)指纹依赖已有有序字段和格式。保持其输入内容、源码字节及 ID 函数。私有图元数据不得进入参与公开摘要的嵌套 Debug 表示。独立编译各自拥有源码。保留原有元数据重解析。普通重放中新增降低、重签发、复制源码次数必须均为零。

**在测试中扩展 E0b2b2。** 验证方独立于候选提供原始字节流、有序规格、方言、版本、精度和守卫。逐字段比对数值操作码、操作数、字面量原始位、描述、范围、有序绑定、控制拓扑、续点、作用域、策略及重算预算。双阶段测试绑定双方源码请求、边及证据角色。另列人工预期图和独立计算轨迹，避免编译器及投影成为唯一裁判。合法改写应通过自己的请求，与原请求比较则失败。即使内部凭据全部自洽，此测试也应拒绝整体计划替换。现有公开 API 并无这种外部预期请求入口。

**持久化继续关闭。** 优先保存可移植源码、版本化请求和状态模式，在当前限额下重新编译。未来可执行缓存需独立评审来源策略，定义有版本的规范编码、顺序、位宽、字节序和浮点位。分配前严格限制长度、深度和展开量，独立绑定请求、全面复核并有界重建比对。缓存键含编译器与语义版本、依赖、解析顺序、常量输入、布局、单位、后端、精度、目标和线程策略。拒绝有歧义、重复、尾随、截断、不兼容或无授权的内容且不执行。仅在获准时由独立可信源码恢复。禁止序列化进程指针、Rust Debug 文本、作为授权依据的内部凭据或未经核验的原生代码。

## 8. 首个混合见证 · 单轴切换反馈

### 8.1 拟议样例 M1

这是合成离散控制器回归算例。没有实机数据、实测采样周期、辨识增益、安全性结论或连续求解器。定义二元列向量 X = [e, v]ᵀ。第一项为位置误差除以参考长度，第二项为速度乘采样周期再除以同一长度。所有存储数值均为无量纲有限 binary64。误差负时取半增益，否则取全增益。先更新速度再更新位置。每一轮必须重新观测当前状态。

```text
K = 1/2 if e < 0 else 1
v_next = v/2 − K·e
e_next = e + v_next

A = [[1/2, 1/2], [−1/2, 1/2]]
B = [[  0, 1/2], [  −1, 1/2]]
H = [[1, 0]]
X0 = [[2], [0]]
Z = [[+0]]
N = [[n]], n ∈ {0,1,2,3,4,5,6}
```

按 `A,B,H,X,Z,N` 顺序声明六个互不共享、精确容量、规范列主序的稠密输入。A、B 为 2×2，平铺分别为 `[0.5,-0.5,0.5,0.5]` 与 `[0,-1,0.5,0.5]`。H 为 1×2，X 为 2×1，Z、N 为 1×1。无额外固定引用、数值字面量或编码响应。MAX 是控制元数据。以下是**控制图规格**，现有语法和 CLI 均不支持。每个带数值赋值的块表示一个 v7 区域，包括只做别名绑定的区域。

```text
B0    Saved ← X, M ← B, P ← Z                     Jump B1
B1    LoopHead(N, MAX=6)                           body B2 / exit B8
B2    P ← gemm_f64(H,X)                           Jump B3
B3    Lt(P,Z)                                     true B4 / false B5
B4    M ← A                                       Jump B6
B5    M ← B                                       Jump B6
B6    join(M)                                     Call step(M,X) → X, resume B7
B7    Latch                                       back B1
B8    Y ← X                                       Jump B9
B9    Finish
F0    step(U,V)   R ← gemm_f64(U,V)               Jump F1
F1    Return R
```

未改变的槽按原身份穿过合流。B6 先读取传入的 X，返回时才覆盖它。计数器不能由程序赋值。该拟议配置下顶层具名槽保持可观察。每个执行轮次访问同一个静态调用点一次。不得展开图或把增益判定移出循环。

### 8.2 可独立复算的判据

此次分别用标量递推与矩阵相乘复算。给定输入所有运算都能用二进制分数精确表示。验证方可用整数分子及二的幂作分母复算，再编码为 binary64，遵守数值内核输出正零的规则。字母记录到第 n 步为止**实际执行**的矩阵。此处槽 P 为最后一次**更新前**的观测。预算公式中的 P 仍指载荷。n = 0 时它与 Z 同句柄。

| n | 轨迹 | P | Y 列向量转置展示 | 块访问 | VM 入口 | 内核 |
|---:|---|---:|---|---:|---:|---:|
| 0 | ∅ | +0 | [2, +0] | 4 | 2 | 0 |
| 1 | B | 2 | [+0, −2] | 12 | 5 | 2 |
| 2 | BB | +0 | [−1, −1] | 20 | 8 | 4 |
| 3 | BBA | −1 | [−1, +0] | 28 | 11 | 6 |
| 4 | BBAA | −1 | [−0.5, 0.5] | 36 | 14 | 8 |
| 5 | BBAAA | −0.5 | [+0, 0.5] | 44 | 17 | 10 |
| 6 | BBAAAB | +0 | [0.25, 0.25] | 52 | 20 | 12 |

每个 n 的精确序列须为 `B0 (B1 B2 B3 [B4|B5] B6 F0 F1 B7)ⁿ B1 B8 B9`，按表选臂。每个列出的块计一次。访问 = 8n+4，VM 入口 = 3n+2，谓词 = 启动调用 = 返回 = 完成回边 = n，GEMM = 内核 = 2n。n=0 时子帧最大深度为零，其余为一。固定四次区域赋值，每轮三次，共 4+3n 次有序 VM 绑定插入。安装形参和返回绑定另计。比较全部根绑定。Saved 保持原始 X。Y 与最终 X 同句柄。正轮数时该句柄不同于 Saved。M 与所选矩阵同句柄，零次为 B。子帧局部量不外泄。

### 8.3 推导预算与待测项目

| 指标 | 在上述配置下的推导 | 状态 |
|---|---|---|
| F、G、B | F = 32+32+16+16+8+8 = 112 B。每轮两个输出生成 8+16 = 24 B。任意 n 保守数值 B = 112+6·24 = 256 B。不透明 R = 0。 | 推导值。其他额度充分时 256 应准入、255 应拒绝。 |
| 滑动数值背板 | n=0 峰值/最终 112/112 B。n=1 为 136/136 B。此后观测时可同时持有旧 X、旧 P 和新 P（共 144 B）。子帧绑定前持有前代 X、P 及新 X（共 152 B）。返回后及最终为 136 B。 | 依精确容量及上述根集推导。用分配身份及弱引用释放验证，不依赖收据自报。 |
| GEMM 小计 | [工作公式](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/matrix/f3_ordinary.rs#L95-L113)给出每轮 9+16 = 25，借用字节 32+48 = 80。六轮工作 150，借用 480 B，生成 144 B。按[现有契约](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime.rs#L382-L423)，预期参数及返回数值复制、GEMM 输入复制和堆暂存均为零。 | 仅算术推导。全任务 W 还包括其他费用。 |
| 全成本 | 全部 W/P、计划与图内存、分配峰值、验证及轨迹开销、栈、RSS、墙钟与 CPU 时间、延迟及取消上界。 | **未验证。** C6 运行前冻结公式和有限阈值。在此之前 M1 仅为设计，没有运行时实测结果。 |

### 8.4 能区分错误实现的反例

- 将 N 改为 −0、−1、1.5、7。−0 走零次路径，其余预检拒绝。另用 Z=−0，等号分支不变。缓存首次谓词会在三步时得到 BBB。反转分支或把等号并入真臂必须被精确轨迹检出。即使误选等号分支后 X 相同也判失败。
- 把 A 第一行设成两个 binary64 最大有限值。两轮成功。第三轮进子帧时 X 为 [−1,−1]ᵀ，第六个内核求和溢出。预期在子帧 GEMM 范围报告 [R4_GEMM_NONFINITE_OUTPUT](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation.rs#L688-L704)，调用已启动三次、返回两次、完成两轮回边，零发布。若破坏的是 A 使用处的类型或守卫，即使 n=0 也须拒绝。
- 分别在第二次返回前、第二次返回后但 B7 前取消。两者均已启动四个内核、完成一轮。完成调用数分别必须是一和二。两种失败后均用未改变输入重跑 n=6。测试溢出恢复时先恢复原矩阵。
- M1 每轮必调用。另留盲例 M2，仅负臂调用，另一臂显式恒等传值，分别给负及非负初始误差。旁路不得访问子帧，仍须验证冷路径被调函数及 MAX 预算。该例可检出用静态调用数代替实际控制的实现。

## 9. 供 Dot 分派的工作单与独立验收

以下 C0–C7 是 E0c 内部建议的审查分段，不更改任何公开计划名或上游里程碑。各段以前一段独立签署的结论为前置。分支、循环、调用沿同一调度器演进，避免并行开发三套实现。

| 分段 | 执行代理 E 交付 | 独立验证代理 V 放行前须证明 |
|---|---|---|
| C0 · 冻结 | 记录固定提交、实际集成基线、E0b2b2 差异、精确工具链、原观测矩阵、公开样例及资源范围。不改运行时。 | 验证后续仅测试的前提，冻结独立预期输出、别名类、事件顺序、拒绝优先级、盲例与预算。生产有差异则隔离并重审。 |
| C1 · 静态投影 | 仅测试构建提供各入口的借用块与边视图、确定性字段记录及验证器。执行不变。 | 逐一还原旧区域与转移顺序，含空块及冷块。单独变异目标、极性、范围、作用域、有序实参、容量、寿命、返回槽和出现映射。错误投影不得进入 VM。 |
| C2 · 共用步进 | 一个私有游标及有界显式栈，区域与边调度、分支转移。在测试构建隔离事务比对。生产不变。 | 核对入口、VM、绑定、待提交保留、失败及释放。新旧试验须分别重建等价别名图。实际任务不跑影子 VM。 |
| C3 · 分支切换 | 当前分支 CLI/API、单阶段和双阶段消费者改走公共步进。退出原生产分支调度。保留 v6。 | 两平台对拍双臂、相等、冷路径溢出、保留顺序、双阶段交接和完整证据。审全部生产调用点。 |
| C4 · 循环切换 | 同一步进增加循环头、回边和次数状态。旧循环 API 迁入。保留预算及完成钩子。 | MAX 零、n=0/1/MAX、非法次数、视图父容量闭合、别名延迟释放、逐轮存活集、边界取消与末轮失败。禁止展开源码或循环体。 |
| C5 · 调用切换 | 同一步进增加进入、返回及续点。保留出现位置守卫。退出旧递归执行遍历。 | 深度、重复位置、同签名不同父背板、别名或分离返回、原精确次数及所有回滚探针。审查三入口仅一套生产控制循环及一个数值执行器。 |
| C6 · 混合证明 | 仅测试构建用公共构建接口组合一个有界循环、标量比较、静态一阶调用、固定二维 F64，效果限暂存绑定。先冻结全成本与拒绝次序。 | 独立复算 M1 与盲例 M2，验证冷路径、轨迹义务、实际与上限次数、内存限制和破坏对照。禁止样例专用转移或放宽生产语法。 |
| C7 · 另审开放 | 明确评审后才增加独立版本的可选 Rust 宿主契约和一个可执行示例。交付能力表、限制、诊断、测量和回退记录。 | 独立提供源码与规格走真实新入口，同时覆盖全部旧 CLI 及宿主入口。在集成树复验。仅测试构建的图不能标为公开支持。 |

### 9.1 最少独立对照

| 样例 | 冻结预期与反证 |
|---|---|
| [保留分支](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/region_execution.rs#L461-L497) | X=2，T 分别 3/2，Y 分别 12/2，内核 4/0，均调度三个区域。保留长度为前段、所选臂、后段指令数之和。真臂首个中间量 4 的背板与 Y 不同。交换乘数 2、3，Y 不变而中间量变 6。核对前缀、序列和可信请求。 |
| [分支 CLI](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03-BRANCH.md#L18-L30) | 原容量样例 224 B 接受，223 在内核前拒绝。检查 512 与 513 次赋值、±0 相等、未选臂数值溢出与结构非法的差异。空后段仍调度。 |
| [宿主双阶段](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03B-HOST.md#L40-L55) | B/W = 816/1,005,546。带证据 P/R = 28,649/8,800，不透明为 19,849/0。核对 312→448→496→632→680 B、交接零复制、句柄及范围相同。第二案例失败时第一案例仍私有。 |
| [循环](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03C-REPEAT.md#L56-L67)与[弱引用](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/repeat.rs#L1271-L1309) | MAX=4 的公开 n=0/3/4 均为 B/W/P = 120/443/1224。峰值 56/88/88，最终 56/72/72 B。n=3、X=[4,8] 时对比携带 Old=X 和无别名两版。第一代 X 仅在 Old 版活过第二轮，两版都在第三轮后释放。 |
| [函数](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03D-FUNCTIONS.md#L59-L69)、[返回计数](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L1786-L1807)和[弹栈弱引用](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_foundation/views_runtime/host/functions.rs#L1932-L1997) | B/W/P/R = 112/500/1040/0。峰值/最终 96/64 B。进入 [1,2,3]，返回 [2,3,1]，含下层的内核计数 [2,2,4]，全局 4。同一 X=[−0,5] 传两次，只编辑第一形参。返回第二个保留原句柄及位值，返回第一个得到分离的 [7,5]。检查子帧失活存储消失。 |

对各入口确实开放且非零的 B/W/P/R 分量逐一测试恰好等于及少一单位，其他上限充分。预检失败必须证明 VM 入口为零，不能只看内核为零。组合外层及数值凭据同时过期、旧身份错误加过期凭据、低预算加过期凭据、非法次数加低预算、第二例重名加消费者凭据过期、预先取消加非法限额，按各自适用入口对照第 6 节及旧基线的首错。对短例每个探针序号注入取消。核对失败字段和之前成功的结果，再复跑。保留合法改写搭配其正确请求的阳性对照。

### 9.2 复跑真实入口

后续 E、V 各自在干净仓库根目录执行，隔离构建，使用全新空输出位置。固定已登记的工具链及 rustfmt、clippy，预置可离线使用的锁定依赖。仍须跑完整默认及可选矩阵。以下 Bash 子集对应[公开运行时作业](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/.github/workflows/opt-in-quality.yml#L91-L109)。Windows GNU 下将空后缀赋值替换为 `suffix=.exe`。本次审计没有执行下列命令。

```bash
set -euo pipefail
suffix=""
rustc -Vv
cargo test --locked --offline
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
python -I -B validation/runtime-foundation-experimental.py target/release/ruat$suffix
python -I -B validation/runtime-cow-v1.py target/release/ruat$suffix
python -I -B validation/runtime-sparse-fixtures/generate.py sparse-fixtures-ci
python -I -B validation/runtime-sparse-replay-v1.py target/release/ruat$suffix sparse-fixtures-ci sparse-evidence-ci
python -I -B validation/runtime-branch-v1.py target/release/ruat$suffix
cargo build --locked --offline --release --features runtime-foundation-experimental --example typed_replay
python -I -B validation/runtime-typed-replay.py target/release/examples/typed_replay$suffix
cargo build --locked --offline --release --features runtime-foundation-experimental --example typed_repeat
python -I -B validation/runtime-typed-repeat.py target/release/examples/typed_repeat$suffix
cargo build --locked --offline --release --features runtime-foundation-experimental --example typed_functions
python -I -B validation/runtime-typed-functions.py target/release/examples/typed_functions$suffix
```

从同一构建根目录，把[文档示例](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NV-A03-BRANCH.md#L4-L12)的源码存为 `fixtures/example.rscript`，走真实 [CLI](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_experimental_cli.rs#L52-L91)。保留成功退出 0、拒绝退出 2。采集含换行的标准输出原始字节及标准错误。将[写出失败处理](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_experimental_cli.rs#L179-L204)与计算事务分开。操作系统写失败时部分字节可能已送达，不再追加第二条记录。原子取消测试需走 Rust 宿主探针。

```bash
"target/release/ruat$suffix" runtime-experimental --profile ordinary-f64-v1 fixtures/example.rscript --result Z --plan branch-v1
"target/release/examples/typed_replay$suffix"
"target/release/examples/typed_repeat$suffix"
"target/release/examples/typed_functions$suffix"
```

使用 [Rust 导出接口](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/runtime_experimental.rs#L86-L97)直接测独立阶段、双阶段、循环和函数。适用时覆盖不透明与编码路径。该固定提交没有循环、函数或混合 CLI 计划。在同一目标与工具链下做**基线对候选**，覆盖 v4 普通、v5 COW、v6 稀疏、v7 分支及宿主示例。查源码摘要、ID、结果位、形状、原始记录、失败、公开收据、前缀及别名拓扑。跨平台另核对契约字段。[循环校验器](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/validation/runtime-typed-repeat.py#L128-L149)检查 ID 格式，[函数校验器](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/validation/runtime-typed-functions.py#L318-L339)比较重复运行。同一二进制两次运行若 ID 一致地漂移，仍可能通过重复性测试。须独立保存旧基线原始字节。

### 9.3 执行门禁与回退

1. **协调方。** 明确单段、基线树、授权路径、运行额度、证据位置及 E/V 分工。E 提交前保护样例摘要、参考、盲例、额度及阈值。排除无关改动。此计划不授权使用私有数据、新增依赖、远端提交或发布。
2. **E。** 每次转移一个可逆变更，附私有测试与真实入口、工作树清单、构建和特性细节、命令原始日志及退出码、样例与产物指纹、全部失败、资源表和回退证据。旧模式和锁文件不变。不要在运行时保留新旧双调度器作为失败回退。旧可执行文件留在隔离验证位置。
3. **V。** 在独立目标及证据目录重建提交的精确树。读取候选输出前冻结盲例。用独立推导的路径核对逐步事件流，只保留有界、无所有权的记录。核验新旧路径每个访问数值区域一次 VM 入口，每个成功区域一次绑定，迁移不引入额外重复验证或降低。独立重算容量和无容差样例位值。不得替 E 修产品或把候选生成的期望值当标准。
4. **性能。** 记录 CPU、系统、工具链、线程、功耗条件、机器限额和测量方法。分开编译、验证准入、复用计划执行、序列化、进程启动。小负载及近上限负载均随机安排旧新版 release 配对运行。含零数值工作控制、合法长别名链、重复视图与 MAX 循环。预先规定预热、样本量、噪声规则、可接受的 p50/p95 回退幅度、控制分配上限和取消延迟。提供全样本，字节数和 RSS 峰值与 B 分列。缺限额或证据不确定则性能未决。本次不推断速度。
5. **判定。** PASS 要求两个获批目标上适用断言全过、零未解释差异、证据可复跑。缺 E0b2b2 基线核对、未测预算或缺目标均 HOLD。语义、身份、次序、释放、回滚安全或资源违规均 FAIL。失败时封存该次证据，暂停后继，恢复上个已验收隔离版本，复跑同一样例与旧检查，核实调用者数据及文件格式不变，再分配新尝试 ID。之后树变更须重开受影响门禁。集成评审须单独通过工程门禁。

## 10. 扩展点与停止条件

- **N 维及工具箱。** 经统一值模型一次扩展槽描述。校验 dtype、秩、轴、步幅、偏移、广播与只读状态、父范围、单位和精度。工具箱算子须声明类型与效果规则、形状传递、别名行为、预算、取消和诊断。未支持布局须单独准入转换或明确拒绝。[视图基础能力](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/src/value_views.rs#L55-L105)不能证明 v7 已端到端支持 N 维。
- **并行及代码生成。** 保留串行解释为基准。初期仅准入已证明独立、效果无冲突的纯区域，总暂存有界，合并、归约及首错规则确定。生成目标须使用同样的已验证语义、守卫、源码映射和事务点。仅在已证明无副作用的边界恢复执行。精确及宽松数值配置分别复验。
- **模型执行。** 控制访问次数没有物理时间含义。未来模型调度器负责时钟、采样率转换、事件、求解器重试与已接受步状态。可在规定采样点或事件调用有界程序事务。求解器拒步时必须丢弃推测程序效果。MNA/DAE 装配、状态初始化和混合事件语义仍按[模型架构](https://github.com/yuchenmax88-wq/rust-matlab/blob/abbf20bbd69a0d57de69865eb3d9cd1b8be31123/docs/NUMVERIS-ARCHITECTURE-AND-GATES.md#L157-L187)另设门禁。

**建议。** 先安排 C0、C1。授权调度切换前要求固定版本轨迹、E0b2b2 差异核对、可双向核验的投影及签署后的拒绝矩阵。继续关闭混合执行、对外 IR、生产默认变更及发布。
