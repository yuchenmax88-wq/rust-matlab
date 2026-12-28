# Numveris / RUAT · 完整工程替代架构与研发监管门禁

**当前优先决议 · 2026-12-28 23:04（北京时间）。** 旧版退出维护及兼容目标。[统一内核替代决议](NUMVERIS-SINGLE-ENGINE-DECISION.md#中文决议) 优先于下文旧基线中要求保留旧 API、制品、记账、轮询次数或仅为兼容而保留旧行为的条款。当前类型化运行时接入用户入口，高效普通浮点为默认，可复现/认证为显式配置，按实际资源准入，同一模型/GUI 协议是架构目标，不表示迁移已经完成。历史证据只在新架构适用的数学、语义或安全不变量下具有价值。

**2026-12-28 规模架构更新。** [全平台硬件自适应资源架构](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md#中文架构设计) 是后续优先承重层，取消无关的固定尺寸上限但保留数值、资源及兼容门禁。

[English](NUMVERIS-ARCHITECTURE-AND-GATES.md) | 简体中文

**独立复核版规划基线 1 · 2026-12-27 UTC · 仅限文档 · 不代表产品发布或能力验收**

基线为 [main 固定提交 fa0c0aa0379f1237b763de01a59b91e15df46ea6](https://github.com/yuchenmax88-wq/rust-matlab/commit/fa0c0aa0379f1237b763de01a59b91e15df46ea6)。项目名为数理求真 Numveris，crate 和可执行程序名为 `ruat`。[已发布预发行版](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1) 单独管理。新接口、预算与门禁均为建议。第 10 节列出现有可执行检查。

**提请审查的决定。** 保留已有工程通路，优先完成一条横跨存储、编译与工程的用户操作链。共享原生数组，修改切片而保留旧别名，应用稀疏算子，换机重开结果。`calc`、默认算术、文件版本与分发包保持原状，另行决策。

**阅读次序。** 第 1 节核对基线，第 2 节选场景，第 3–6 节查技术契约，第 7–8 节查验收与预算。第 9 节评估上游选型，第 10 节复现已有证据，第 11–12 节规定代理职责、失败恢复与首批任务。两版共用编号。

[1 审计](#1-固定提交审计) · [2 台账](#2-滚动替代台账) · [3 执行](#3-统一值与执行契约) · [4 数值](#4-数值后端与精度配置--f3) · [5 仿真](#5-统一模型执行与物理网络--f4) · [6 迁移](#6-文件离线工作台与扩展--f5)

[7 验收](#7-独立验收设计) · [8 资源](#8-硬件资源与可比性能--f6) · [9 上游](#9-上游项目审查与依赖政策) · [10 复跑](#10-复核-r7-证据与复跑验收) · [11 监管](#11-研发监管与代理协议) · [12 路线](#12-滚动交付与待审决策)

## 1. 固定提交审计

结论仅对指定源码树、二进制、入口、输入、独立参考、精度配置与平台有效。本次核读所引源码、CI 日志与公开记录并复算计时汇总。未重编产品、重跑 CI、操作桌面或使用商业求解器。只读源码最高记 I。此次按子系统审计，未逐路径认证。

| 证据 | 所见与处理 |
|---|---|
| [README.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/README.md) · [README.zh-CN.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/README.zh-CN.md) · [RELEASE-1.0.0-rc.1.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/RELEASE-1.0.0-rc.1.md) | 英文验证表仍引用 `833ce37` 与 Linux 662 项通过。RC 的 Linux 记录是 623/0/2 和 49 项核验。保留 RC 哈希和 v0.8 浏览器历史图片的时间标识，审查后另增带日期的主线检查点。 |
| [PROGRESS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PROGRESS.md) · [RUNTIME-NATIVE-PLAN.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/RUNTIME-NATIVE-PLAN.md) | 两个推送工作流共 8 项 Windows/Linux 作业通过。Linux 默认 699/0/2，理想模型核验 49/49。R7 相对 R5 的同机三组方阵合成 CLI 指标为 2.055463×。没有 MATLAB 对比、内核单测或内存结论。二进制身份缺口见第 10 节。 |
| [AGENTS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/AGENTS.md) · [REPLACEMENT-ROADMAP.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/REPLACEMENT-ROADMAP.md) · [ARCHITECTURE-GATES.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/ARCHITECTURE-GATES.md) | 保留当前独立文件交换边界和仅用标准库的核心。未来接纳独立 MATLAB 前端或可选后端前，先审查明确的约定修订。保留原生语言主体、Rust 参考执行和本地运行。实验纳入不能自动改变默认行为。 |
| [ROADMAP.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/ROADMAP.md) · [MATLAB-COVERAGE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/MATLAB-COVERAGE.md) · [PARITY.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PARITY.md) | 保留最初两条工程闭环和 V0.9–V2 主题作为待办。版本与函数数量不能关闭门禁。早期对照表早于 Windows 画布。其三个脚本外部核验在取得新工件前保持待验。 |

### 1.1 数值与语言通路

| 核查路径 | 已有范围 | 首要差距 |
|---|---|---|
| [Cargo.toml](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/Cargo.toml) · [lib.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/lib.rs) · [main.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/main.rs#L308-L317) | Rust 2024，核心无外部 Cargo 依赖，禁止 unsafe。release 按体积优化并用 LTO，release-speed 为 opt-level 3。运行时和两个 MAT5 特性独立。 | 每个工件绑定特性清单。文件、适配器、加速器和 GUI 留在纯计算之外。编译优化与算术语义分开。 |
| [workspace.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/workspace.rs#L55-L94) · [numeric.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/numeric.rs) · [matrix.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix.rs#L1-L48) · [WORKSPACE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/WORKSPACE.md) | `Workspace::eval` 克隆工作区并直接求值，限制 128 KiB 和 512 条语句。有限非空矩阵按行存放，实虚部分离，语言按列从一索引。 | 按语义转换。对拍旧 JSON 行序和新原生列序。证明可回滚后才用暂存写集替代整个会话复制。 |
| [value_foundation.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L82-L126) · [DenseStorage](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L334-L338) · [value_views.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_views.rs#L170-L269) · [write_word](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_views.rs#L397-L440) | 私有 0–8 阶、零长度轴、类型标记、原生 F64 或交换缓冲、有符号步长及共享所有权。置换、转置、广播与已测 COW 写辅助函数受测试编译条件限制。 | 经审查开放真实类型写入、负步长与零步长、共享和复制收据。内部 C64 为两个 8 字节分量，公开格式须明示分量宽度。 |
| [sparse.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/sparse.rs#L34-L77) · [Csc](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L715-L785) · [Op](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L521-L549) | CSR 排序三元组、重复求和并去掉精确零。私有 F64 CSC 要求每列行号严格递增，保留原始位。已有 MakeCsc 和 Spmv 指令。 | 转换须明示结构零和重复语义。不得绕回稠密工作区，私有指令不能算作 CLI 支持。 |
| [compiler](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L1059-L1153) · [control](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L1533-L1548) · [views_runtime.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation/views_runtime.rs#L621-L679) · [runtime_experimental_cli.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_experimental_cli.rs) | 带位置 AST、类型寄存器计划、私有一致性封印和验证器。每次新会话，非空有限二维实 F64 结果、字面量、名称、有限索引及显式 GEMM。分支原型仅用于测试。CLI 取消标志初值为假且未接线。 | 此路径尚缺通用公开 HIR、调用帧、稀疏 CLI、会话重绑与主机取消传递。保留计划 v4 和协议 1 的边界。摘要不能授权加载外来 IR。 |
| [contraction.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix/contraction.rs) · [f3_backend.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix/f3_backend.rs) · [f3_ordinary.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/matrix/f3_ordinary.rs#L255-L315) · [fft.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/fft.rs) | 旧矩阵收缩仅末端舍入，分块精确原型仅测试。R7 类型 GEMM 用普通分离乘加。认证 FFT 在支持的向量上接受至 1024 的二次幂长度。 | 分开精度与调度契约。不能据此推断任意长度 FFT、通用分解缓存或跨平台性能。保留极端输入诊断。 |

### 1.2 工程、交换与交互

| 核查路径 | 保留项 | 待补证明或集成 |
|---|---|---|
| [units.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/units.rs#L1-L32) · [expression.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/expression.rs) · [mod.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph/mod.rs#L31-L75) · [GRAPH.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/GRAPH.md) | SI 七维整数指数、比例与偏移、类型化端口及角度与周期语义。 | 文件、语言、端口和求解器统一量类别与仿射规则。单凭 SI 指数无法区分能量和转矩。 |
| [schedule](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph/mod.rs#L155-L197) · [GraphSession](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph/runtime.rs#L737-L885) · [subsystem.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/graph_document/subsystem.rs) · [ode.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/ode.rs#L1-L22) | 确定性直接依赖调度、时间表、条件监视、单步和一级子系统原型。已有显式方法、RK45、后向与 BDF2 等 ODE 选项。 | 层级版本、实例状态、直接环求解、事件迭代、状态图和连续离散联合回滚。求解器枚举不能证明 DAE 覆盖。 |
| [physics.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics.rs#L902-L939) · [Device](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified.rs#L33-L73) · [NewtonBackend](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified.rs#L167-L205) · [JacobianStamps](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified.rs#L1165-L1173) · [PHYSICS-SPARSE-FULL-MNA-P0.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PHYSICS-SPARSE-FULL-MNA-P0.md) | 多种专用分派与共享 RLC、受控源、二极管、NPN、定时开关机制并存。默认稠密与实验稀疏校正可共享非线性循环。稀疏静态 CCVS 扩展只接纳限定传感拓扑。 | 按元件验证迁移到统一残差、初始化和事件契约。静态 CCVS 与暂态全网稀疏分别验收。不能外推任意混接。 |
| [sampled_feedback.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/sampled_feedback.rs) · [feedback.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics/unified/feedback.rs) · [v12](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/G3_SAMPLED_HYBRID_MULTIRATE.md) · [v13](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/G3_SAMPLED_BRANCH_READINGS.md) | 零相位保持、预定开关与 Shockley 支路。v13 新增已接受左状态的有向电阻电流读数。所引离散后向欧拉研究各报告 18 种工程变体、2,712 个独立行。 | 保留左采样与右瞬时值区别。历史拒绝基线、连续收敛、事件定位与实测数据另行复核。 |
| [exchange.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange.rs) · [typed.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mat5/typed.rs) · [mdl.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mdl.rs) · [prj_definition.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/prj_definition.rs) · [mlx_headers.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mlx_headers.rs) · [exchange](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/README.md) | 有限 MAT4/MAT5、可选类型提取、惰性 MDL 投影、有限 PRJ 与 MLX 头检查，另有独立压缩、SLX、FIG 和 MLX 通路。 | 分开登记导入、提取与原生计算。旧适配器门禁说明列出六个 SLX、两个 FIG、一个 MLX 真实见证测试未运行。合成通过不能补此缺口。 |
| [mod.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/mod.rs) · [storage.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/storage.rs) · [database.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/database.rs) · [data.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/data.rs) · [NATIVE-CANVAS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/NATIVE-CANVAS.md) · [V07-ACCEPTANCE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/V07-ACCEPTANCE.md) · [bridge.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/ui/bridge.rs) | 工程数据版本、证据脱离、新目标写入、流式检查、Windows 编辑、历史一级子系统验收与离线 WASM。 | 保留不支持的附件，区分草稿与执行。每个声称支持的系统均须实测全新安装、原生 GUI 和 CLI 重放。浏览器与 Node 单列证据。 |

## 2. 滚动替代台账

**证据粒度。** 每行对应产品和版本/更新号 × 任务 × 功能或模块 × 操作与方向 × 格式版本 × 输入类别与限制 × 平台/ABI × 后端和精度 × 前端。附来源网址与取样日期、前置条件、负责人、业务影响、原生路径和开关、初态、输入哈希和权利、可观察输出与副作用、参考版本、容差、拒绝行为、预算、命令、构建哈希、日志、独立结论、失效条件和下一阻塞。保留旧版，将每次状态变化关联到改变它的决定。

| 代码 | 登记条件 |
|---|---|
| ? | 未盘点或缺证。即使无法访问原厂实现也保留未决。 |
| U | 该入口不支持，登记明确诊断或限制。拒绝符合预期仅能使负例通过。 |
| P | 规划中，已关联依赖与退出用例。尚不表示可用。 |
| I | 已实现，标注具体范围，私有原型单列。该行完整实测证据未齐。 |
| V | 实测通过，输入、命令、参考、实测值和环境可查。保留合成、历史、原生或硬件等范围限定。 |

子项状态混合时父项标为**部分通过**，不取平均。另设**阻塞、失败、失效**标记。依赖、参考、编译器/ABI、选项、设备、许可或格式变化时，重开受影响 V 行。历史 V 留存，新组合回到 I 或 ?。已支持任务回归时，阻断受影响能力晋级。

### 2.1 版本与范围管理

以[产品目录](https://www.mathworks.com/products/alphabetical.html)、[MATLAB 索引](https://www.mathworks.com/help/matlab/referencelist.html)、[Simulink](https://www.mathworks.com/help/simulink/) 和 [Simscape](https://www.mathworks.com/help/simscape/) 发现范围。快照只含允许保留的元数据和链接。另从获授权工程依赖图生成第二份清单，包含间接调用的工具、掩模、回调、模型、硬件和未公开扩展。双向核销。无场景映射的产品保留 ?。即使官方目录未列出，未知用户依赖也应登记。

沿用已有见证来源，**建议**首批外部对照选 R2024b 系列，在授权主机记录实际[发行版和更新号](https://www.mathworks.com/help/matlab/ref/matlabrelease.html)及已装工具箱版本。结合[归档](https://www.mathworks.com/help/doc-archives.html)和[版本变化](https://www.mathworks.com/help/matlab/release-notes.html)为旧版或新版差异另建行。不得把当前网页内容倒填到早期版本。厂商每次发布和本项目候选冻结时均比对清单，记录新增、变更、弃用、移除和未映射项。

### 2.2 场景矩阵与负责队列

每行均为**待细分场景族**。状态仅对应左侧所述观察范围。末列是未来退出试验。F 编号表示架构依赖，不表示完成。

| 编号 · 门禁 | 当前范围 | 下一项用户任务及判据 |
|---|---|---|
| A01 · F1/2 | V R7 稠密样例，I 私有视图，U 公开 N 维写入 | 切片三维复数传感数据，设别名、修改和回滚。按用例 A 核形状、类型、位值、所有权和复制字节。 |
| A02 · F1/2/3 | V Linux 合成、可选稀疏构造应用及 CSC 混合宿主（A02-01/02）；U 混合 CSC 构造、索引修改和分解 | 含重复项的传感器关联矩阵构造、运算与持久化。按 B 核独立坐标、填充、重复策略和无稠密分配。 |
| A03 · F2/5 | V 有界共用分支、循环、函数和可选宿主，I `calc` 子集，P 独立 .m 前端 | 不改多文件工程运行函数、闭包、类、路径冲突、异常和调试器。按 C 对比全部可观察量。 |
| A04 · F3/6 | V 可选普通原生 [LU](NV-A04-01-LU.md#中文说明)、[CPQR](NV-A04-02-QR.md#中文说明)及 [SPD Cholesky](NV-A04-03A-CHOLESKY.md#中文说明)、[统一显式分解调度](NV-A04-03B-DISPATCH.md#中文说明)、Linux 私有[归一化三角作用](NV-A04-04A-NORMALIZED-CHOLESKY.md#中文说明)；I 既有受保护求解/CG；V Linux [SPD 一范数条件数启发式估计](NV-A04-04B-CONDITION.md#中文说明)；V Linux 私有[LU 逆与转置逆作用](NV-A04-04C1-LU-ACTIONS.md#中文说明)；U LU/QR/通用条件估计、秩亏 QR/SVD 和通用稀疏分解 | 标定拟合及扩散工程复用明确选择的分解，识别秩亏或不定输入，导出重开后复算。按 D 独立核残差、秩、条件、精度与规模；未覆盖负载仍保留。 |
| A05 · F3/6 | V 固定 WASM/原生 FFT 对照，U 此路径通用长度 | 振动信号从原始采样到频谱和报告。按 E 核质数长度、逆变换、泄漏与时间缺口。 |
| A06 · F4 | V 理想图套件，I 一级原型 | 多级实例复用带掩模和变体的控制器，延迟独立、总线多速率。按 F 核展开、状态隔离和事件顺序。 |
| A07 · F3/4 | I 共享装配和有限稀疏模式 | 同网组合 RLC、受控源、二极管与开关。按 G 独立重算残差、能量、事件和收敛。 |
| A08 · F4/6 | I v12/v13 采样绑定，P 通用混合 | 耦合控制器、电机、负载、热损耗和故障。按 F–H 核离散时钟、左右信号、状态重启和物理平衡。 |
| A09 · F1/5 | I 有限编解码，V MAT7 合成 CI 子集，? 真实往返 | 导入外部类型化稀疏数据，编辑支持模型并另存。按 J 双端重开，核依赖、值及损失清单。 |
| A10 · F2/5/6 | I 工作区、工程审核、流式处理与绘图 | 大型测温数据导入、缺失清洗、修订参数、二维与三维看图、报告导出、搬移复算，按 K 核验。 |
| A11 · F5/6 | V 历史 Windows 子集，? 当前三端重放 | 原生编辑、调试、撤销、崩溃恢复、打包和离线重开，同包 CLI 复算。按 K 核无障碍输入与数值复现。 |
| A12 · F5/6 | P 扩展和部署生命周期，? 设备证据 | 离线安装工具箱、双语言调用、交换 FMU、生成目标代码并上机重放。按 L 分关验收。 |

### 2.3 功能域展开登记

拟议任务初记 P，未映射产品记 ?。每个产品、模块库、求解选项、建模 API、界面动作、文件类型、硬件支持包与部署输出都要建子行。覆盖默认值、重载、无效输入、状态与帮助。每个工作流除合成夹具外，增加未经修改的工程与独立留出变体。目前无法给出完整度百分比。

| 队列 | 能力族 | 工程级观测 |
|---|---|---|
| D01 · A01–04 | 语言、数组、异构数据、日历、容器、类、句柄、脚本、工程、交互与批处理 | 迁移含同名冲突和保存状态的包，核作用域、分派、别名与诊断。 |
| D02 · A04 | 稠密与稀疏代数、特殊函数、插值、积分、常微分、微分代数、时滞、边值与偏微分方程、网格、符号和自动微分 | 热网格细化至通量和误差收敛，核解析导数、符号假设与奇异边界。 |
| D03 · A04/10 | 线性、二次、非线性、整数与全局优化，拟合、不确定度、统计、随机流和实验设计 | 核可行性、KKT 残差或可信界与差距、留出预测、区间覆盖与种子行为。 |
| D04 · A04/12 | 机器学习、深度学习、强化学习、模糊规则、文本、预测维护与模型部署 | 冻结划分训练故障分类器后重载，核校准、推理张量、复现区间和资源。 |
| D05 · A05 | 数字信号、音频、小波、时频、滤波、流式、采样与定点 | 不等分块处理多通道记录，核增益、相位、时延、连续与饱和。 |
| D06 · A05/12 | 有线无线、蜂窝、无线局域网、蓝牙、卫星、天线、射频、相控阵、雷达、混合信号、信号完整性与高速串行 | 重放获授权基带记录或合成链路，核同步、EVM、误码率区间和标定频谱。 |
| D07 · A10/12 | 图像视频采集与处理、医学成像、机器视觉、视觉检测、点云与三维重建 | 重开标定检测集，核几何、元数据、区域掩码、坐标变换与延迟。 |
| D08 · A06/08 | 辨识、线性化、PID、鲁棒控制、模型预测控制、整定与模型标定 | 辨识对象、约束整定、加入扰动，核裕度、响应、饱和与控制周期。 |
| D09 · A06/12 | 模块库、编程建模、路由、总线、变长信号、模型引用、掩模、变体、字典、状态图和离散事件实体 | 重排定义，核并行状态优先级、时序逻辑、队列同刻顺序、资源等待、回调与转换。 |
| D10 · A07/08 | 电气、三相电力、磁、电子、变换器、驱动、电池、热网与故障 | 核变换器纹波、转矩、电芯电荷热平衡、开关与参数适用性。 |
| D11 · A07/08 | 平移、旋转、位置、传动、多体、接触、等温与热液体、气体、湿空气、两相流、历史液压气动迁移与自定义域 | 核约束漂移、碰撞事件、质量、动量、焓、物性范围和越域拒绝。 |
| D12 · A06/08/12 | 机器人、ROS、导航、地图、融合跟踪、航空航天、无人机、车辆动力学、动力总成、道路场景和驾驶仿真 | 重放含传感丢失的时间路线，核坐标系、定位误差、场景事件与网络时序。 |
| D13 · A04/10 | 金融、金融工具、风险、计量与数据源、生命科学数据格式和定量模型 | 用公开或合成表格核约定、单位、连接、缺失与拟合输出。受限数据源分列。 |
| D14 · A09–12 | 科学数据、HDF5、NetCDF、表格、数据库、流式、仪器、工业通信、采集、车载网络、物联网和硬件 | 记录、断线、重连与回放，核时间戳、丢包、保真、所有权和恢复。 |
| D15 · A10/11 | 图形对象、动画、二维三维交互、实时文档、应用、报告、本地化、无障碍、教学、测试、分析、Git 与帮助 | 从笔记本制作应用，调试、打包、异机键盘运行，核图形数据、导出和无障碍树。 |
| D16 · A06/12 | 系统架构、需求、追踪、覆盖、模型检查、故障注入、静态分析及受监管流程证据 | 改需求后追踪至模型、生成代码与失败测试，保存审核链。工具鉴定与认证须独立授权。 |
| D17 · A12 | 嵌入式 C/C++、AUTOSAR、DDS、实时、PLC、HDL、FPGA、SoC、GPU 代码与验证 | 对比主机、目标与硬件轨迹的溢出、时序、复位、内存和超期。板卡与工具链逐项分列。 |
| D18 · A11/12 | 并行工作进程、GPU、集群、编译应用、SDK、生产与 Web 部署、协作、在线教学、可选助手和自动化 | 工作进程或网络中断后重放本地任务，核续跑、权限和隔离。必须联网的能力单列。 |

## 3. 统一值与执行契约

### 3.1 值、布局与写入 · F1

**描述符。** 逻辑类别、元素类型、复数分量宽度、形状、单位、量类别、缺失语义与设备同物理存储分离。稠密视图保存分配身份与代次、元素偏移、有符号元素步长、逻辑范围、分平面和访问权。长度与容量分计。文件 ABI 不得泄露 Rust 对象布局、地址或编译器私有指令。用带版本、字节序和长度校验的记录。8 维可保留为内联优化，更高阶用带元数据预算的动态路径。区分内部零阶标量、语言 1×1、1×0、0×1 和 0×N×M。兼容层明示尾部单例轴省略规则。

**寻址证明。** 语言索引只转换一次为受检零基坐标。非空数组以宽整数检查 `dᵢ=(nᵢ−1)sᵢ`。每平面要求 `0 ≤ offset + Σmin(0,dᵢ)` 且 `offset + Σmax(0,dᵢ) < length`。字节缩放与宿主可寻址性另验。空视图不得解引用。逻辑迭代第一轴最快。转置改变步长，共轭转置还须共轭数值。reshape 须证明线性遍历一致，否则显式物化并计费。单例轴的零步长广播仅供读。原位写还须证明地址映射为单射，仅检查边界不够。

**写事务。** 赋值前冻结右端读取与索引。快照、视图、调试器和外部借用固定旧代次。仅当可写存储唯一且无重叠，并证明余下操作无失败或有撤销日志时原位写。否则一次性分离逻辑目标，必要时展开重复地址，按规定顺序暂存重复索引赋值。不动无关缓冲。别名、元数据、结果与收据一并提交。分配、配额、类型或取消失败均丢弃暂存状态。实测分离大小、分配身份、容量峰值、打包与被引用父缓冲。小视图引用巨大父缓冲时，比较驻留与复制成本后决定快照策略。

**提升与损失。** 每一语义版本建立可机读算子表，覆盖逻辑、有符号及无符号 8–64 位、binary32/64、成对复数、字符、文本、缺失/NaN/Inf 和定点。逐操作数对规定结果类型、溢出、饱和、舍入、归约累加器、比较、带符号零、空集单位元与警告。测试 2⁵³ 附近整数和极值。记录、元胞、分类值、表和时间表须包含字段序、行键、标签、时区和有效掩码。句柄身份与值复制分开规定。保位文件可保留算术配置必须拒绝的 NaN 载荷。未知值不得当成零。

**稀疏契约。** COO 装配明示重复归并规则，再校验规范 CSR 或 CSC、单调指针及末端 nnz、唯一有序索引、索引位宽、显式零以及结构与数值代次。明示方向、类型、转置和共轭。预留索引转换和输出 nnz 上界。符号分析需要时，即使数值变零也保留结构。稀疏数组加非零标量等数学上稠密的结果须显式预算准入或拒绝。稀疏乘稠密、稀疏乘稀疏、转置和多右端分行验收。

### 3.2 共同语义层 · F1/F2/F4

脚本绑定、图端口传播、物理方程检查、参数导入、内核分派和序列化共用类型与量纲服务。按需将有界 SI 指数扩为受检规范有理指数和命名维度。分开维度、量类别与显示单位。仿射绝对量在边界转换。绝对量相减得差量，绝对量加差量得绝对量。拒绝两个绝对温标相加和未经定义转换的偏移温标相乘。区分周次、弧度、普通时间倒数、能量与转矩、带日期汇率的货币及信息量。普通 MATLAB 数组不自动带工程单位，模型边界要求显式绑定。未知信息生成约束与运行时守卫。

### 3.3 编译器、持久化与取消 · F2

1. **前端。** 原生语法独立。另设兼容解析器，保存注释、字节位置、原编码、续行与具体语法，以便诊断和安全编辑。根据显式路径快照解析索引与函数调用歧义、优先级、`end`、冒号、引号与转置、命令形式及名称查找。按目标版冻结[索引](https://www.mathworks.com/help/matlab/math/array-indexing.html)与[扩展](https://www.mathworks.com/help/matlab/matlab_prog/compatible-array-sizes-for-basic-operations.html)语义。与 NumPy 对照时显式处理轴对齐差异。
2. **降低层次。** 带位置 AST 解析到 HIR，记录符号身份、重载、捕获方式、形状约束、量类别、副作用和预期输出个数。动态分支用受检分派，退回通用执行不能重复副作用。再降为基本块、类型寄存器和显式控制、异常与取消边。验证支配、初始化、维度、跳转、所有权、调用签名及各分支资源估计。循环、递归与动态分配在运行期限额。
3. **执行。** 先建解释器。调用帧跟踪局部变量、返回、闭包、栈、`global`、`persistent`、异常清理与断点。副作用进入写集。对外写入要求显式权限、新目标和最终提交标记。不可逆设备动作需单独模式和审计。列出 MATLAB 可见的部分副作用与原生原子事务的差异。分别在内核前、块内、求解迭代之间及序列化前测试超时。主机中断必须传到令牌。
4. **复用。** 缓存键含规范源码与映射、依赖图和路径顺序、语义版本、输入类别/形状/布局/单位、常量依赖、优化器、后端、目标指令集、线程与精度配置。每次入口复查所有守卫和当前预算。签名相同换数据复用计划，捕获常量变化使专门化失效。持久化可移植源码、状态模式与收据。不兼容时重新编译。融合、JIT 或 AOT 前先剖析，并要求声明的可观察行为一致。

## 4. 数值后端与精度配置 · F3

**后端契约。** 按算子、类型、形状与步长、对齐、稀疏性、别名限制、设备、确定性模式和误差模型查询能力。选后端前估计工作、临时区、打包和传输字节。记录计划、线程池、算法、标志、复制和原因。提交不可变输入、独占输出、临时区与取消令牌，返回数值、诊断与实测计数或类型化拒绝。不得暗换低精度重试。并行度由单层统一管理，防止嵌套超订。

| 契约 | 可观察规则与门禁 |
|---|---|
| 现有旧契约 | 保留支持的精确收缩、方向归约、认证 FFT 与各自拒绝规则。求解和逐元素函数无统一精确保证。 |
| 现有 `ordinary-f64-v1` | 保留第 10 节串行 binary64 见证与有条件绝对误差界。分离乘加、最近偶数、渐进下溢、GEMM 零规范化。拒绝非有限输出。改变结合序或引入融合乘加须另设配置。 |
| 拟议标准与混合 | 分别声明输入、累加、残差和输出精度。允许分块、SIMD 与声明的融合乘加，逐算法验误差。准入混合求解须有迭代改进和高精度残差。停滞则拒绝。 |
| 拟议可复现 | 固定归约树、种子、BLAS、线程数、指令集与浮点环境。在声明域内重复位值相同。跨指令集逐位一致单列。 |
| 拟议认证与独立参考 | 明示正确舍入、区间包络或仅经高精度参考核对。记录证明适用域、区间宽度、精度和未决项。要求认证但无法证明时拒绝。 |

**顺序。** 先做 GEMV/GEMM、稀疏应用和可复用不可变 LU/QR/Cholesky。再做列主元 QR、揭秩最小二乘、SVD、特征值/Schur 与广义问题。区分对称正定、对称不定和非对称稀疏。CG 需要正定契约。不同填充模式上比较预条件 Krylov 与选主元直接法。先按轴扩展通用 FFT、卷积和变换，再扩大优化与信号库。后端成本模型用实测形状标定。小型 Rust 备选路径也须明确选择并验收。

**分解寿命。** 符号分解按稀疏结构、排序、约束、索引类型和后端版本作键。系数、缩放、步长或线性化改变通常使数值分解失效。仅右端改变可复用两者。拓扑变化或主元失效要求重新分析或明确拒绝。约束只读借用、内存压力淘汰、奇异警告和工作区驻留。以 1、8、64 个右端核求解次数和实际分配。

**精度记录。** 保存完整分布与最差下标。按分量用 `abs(y−r) ≤ atol + rtol·abs(r)`，分单位预冻尺度。线性求解每右端另报 `η∞ = norm∞(b−Ax)/(norm∞(A) norm∞(x)+norm∞(b))` 和原始单位逐行缩放残差。分母为零仅在分子也为零时通过。附条件估计、主元增长、已知时的前向误差、秩和收敛原因。重根比不变子空间，受限最优比 KKT 条件，随机输出预设显著性与多重检验控制后做分布测试。小残差本身不足以证明前向精度。

## 5. 统一模型执行与物理网络 · F4

状态、时间、端口、快照、残差、容差和诊断共用一套契约。保留专业图调度、非因果方程编译和数值方法。模型可调用编译后的纯函数或有界有状态服务。脚本不得绕开领域调度器推进状态。对照公开的[仿真阶段](https://www.mathworks.com/help/simulink/ug/simulating-dynamic-systems.html)、[过零](https://www.mathworks.com/help/simulink/ug/zero-crossing-detection.html)、[网络求解](https://www.mathworks.com/help/simscape/ug/how-simscape-simulation-works.html)和[物理域](https://www.mathworks.com/help/simscape/lang/foundation-domain-types-and-directory-structure.html)，逐版本记录差异。

### 5.1 模型编译

1. 调度前解析版本化定义、模型引用、变体条件、掩模、总线、采样周期、数据字典和单位。为实例指定持久路径和独立状态槽。共享只读定义和编译代码。在预算内迭代展开。递归引用报告环与源位置。展开后的每行须能回溯端口、方程和源文件。
2. 各激活区域建立直接馈通图。将强连通分量缩点后按稳定规则拓扑调度。仅在端口语义允许时用状态或延迟断环。直接代数环须有残差及合格求解器，否则列出问题连线。版本化条件使能、触发、复位、保持输出及状态图进入退出顺序。离散事件实体、资源队列和并行状态图须有明确优先级。
3. 非因果连接生成跨变量相等、带方向的通变量和为零。输运属性需定向混合与零流量极限。建立方程变量关联图并匹配，定位欠定、超定、缺参考和理想约束环。块排序、安全别名消去、状态选择与降指标须保留证明和反向映射。先支持结构正则的一阶指标 DAE，未支持的高指标显式拒绝。

### 5.2 残差、元件装配与积分器

**拟议元件契约。** 每个元件声明端子、方向、参数与范围、内部状态、未知量、稀疏结构、行单位、初值目标、残差、雅可比贡献、触发条件、复位律与观测量。统一采用 `F(t,y,ydot,p,mode)=0`。隐式公式的导数系数为 `α` 时，装配 `J = ∂F/∂y + α ∂F/∂ydot`。远离不连续点，用独立缩放方向差分核解析或自动微分结果。审计保留未缩放原方程。改进节点分析 MNA 专用于电学装配。流体及机械约束可选不同坐标。

| 元件，方向 a → b | 当 v = va − vb 时的局部贡献 |
|---|---|
| 二端支路 | 按流出为正在 a 加 +i、b 加 −i。电阻 i=v/R，电容 i=C·dv/dt。雅可比两行互反，参考节点也入账。 |
| 电感、电压源、串联理想电流探头 | 增支路电流未知量，对应行分别为 v−L·di/dt、v−Vs 或 v。保留初始磁链或电流约束及测量方向。理想电压探头只观测 va−vb，电流为零，不引入导电支路。 |
| 受控源和结 | 压控电流源贡献 g·(vp−vq) 及交叉偏导。流控电压源增加 v−r·isense。Shockley 支路用稳定 expm1、一致导数和范围诊断。按定义保持感测链路不导电。 |
| 开关及耦合端口 | 理想契约下断开 i=0，闭合 v=0。结构变化须重分析。冲激或矛盾闭合需显式模型或拒绝。电损耗作为电域到热域的内部能量传输，两域分别记录等量反号的条目；合并能量衡算时只抵消内部传输，保留实测电源功及外部热流。 |

**求解生命周期。** 分开硬初值、目标和自由导数。缩放求一致初值后再验原约束。非刚性 ODE 选适用 RK，受支持的刚性或残差系统选隐式后向欧拉/BDF，纯时钟模型离散推进。旧方法经适配保留。每个非线性试步用缩放牛顿和阻尼，显式限制迭代及拒步，按矩阵类别选线性后端。报告加权误差、残差、更新范数、条件、拒步、分解复用及失败原因。牛顿收敛不能单独证明局部截断精度。禁止暗加泄漏、延迟或放宽容差。

### 5.3 混合时序与事件原子性

新模型建议采用下列默认顺序，旧调度独立冻结。可表示时使用精确时钟起点、整数计数与有理周期。寻找最早触发区间，限制步长至下一时钟、输入不连续点或终点。保留根方向、容差与插值方法。

1. 快照已接受状态、导数、求解历史、时钟队列、随机流和输出。试算无副作用。数值失败或发现更早根时拒步并恢复。
2. 联合边界先完成左侧求解，从同一状态采集所有到期输入，包括 v13 有向电流。同步计算下一离散状态，按规定顺序处理复位与模式变化，v12/v13 合并边界只解一次右侧一致性。无显式复位时保持储能连续。
3. 新事件配置在同一物理时刻按递增微步迭代新激活条件。检测重复模式、抖振或预算耗尽。拒绝时附轨迹，不暗推时间。按需失效旧因子并重启多步历史。残差、守恒和事件检查通过后才发布。记录前后状态与同刻排序。

## 6. 文件、离线工作台与扩展 · F5

### 6.1 迁移契约

识别 → 安全清点 → 类型读取 → 语义导入 → 编辑 → 原生执行 → 新目标导出 → 原工具重开重跑 → 保真核对，各步分别记录。读写方向独立。区分**字节无损、重编码语义无损、需确认的明确损失、不透明保留、拒绝**。占位符不能授权执行依赖它的图。仅在权利及结构允许时惰性保留未知载荷。兼容报告须按对象 ID 和源位置逐项列映射、丢弃、变化与未决。

| 载体 | 分格与保护 |
|---|---|
| [MAT 版本](https://www.mathworks.com/help/matlab/import_export/mat-file-versions.html) · [mat4.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mat4.rs) · [mat5.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/exchange/mat5.rs) · [MAT7](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/mat7-exact/README.md) | 分开 v4、Level-5 非压缩 v6、压缩 v7、混合记录及 v7.3 HDF5。冻结字节序、类别、逻辑、字符、复数平面、阶数、稀疏、嵌套元胞、引用、分块、局部读取、偏移及名称。MAT7 合成保位不能证明 v7.3 或广泛类型运算。 |
| [.m / .mlx](https://www.mathworks.com/help/matlab/matlab_prog/file-format-for-live-scripts.html) · [.mlapp](https://www.mathworks.com/help/matlab/creating_guis/app-designer-file-formats.html) · .fig · .prj | 区分可执行源码、文本实时文档、包内容、应用 XML 附件、图形与工程元数据。文本、输出、绘图、布局、回调和依赖解析分别处理。保留编码、路径大小写与 Unicode。检查文件时禁止执行回调。 |
| [.mdl / .slx](https://www.mathworks.com/help/simulink/ug/save-models.html) · [.sldd](https://www.mathworks.com/help/simulink/ug/what-is-a-data-dictionary.html) · .ssc | 按生成方版本确定结构。映射层级、库链接、掩模、参数来源、变体、字典编码、端口 ID、总线、周期、初值、求解器和图纸。外部重开后比规范图与轨迹。降版列明损失。 |
| CSV、文本、电子表格、图像、归档与原生工程 | 固定分隔符、小数点、单位、时区、缺失、公式、日期、精度、路径与附件。保留原始输入及可机读步骤。更换根目录重开，禁止依赖环境中偶然存在的文件。区分原值和抽稀显示。 |

默认把外部文件作为数据。分配前限制解码总字节、对象数、深度、维度、引用与解析时间。原生编解码器隔离。拒绝路径穿越、根目录外别名、外部实体展开、未经要求的网络资源与隐式初始化。隔离损坏或未知活动内容。对 .p、.slxp、.sscp、.ctf 等受保护脚本、模型、元件和部署，登记依赖，在合法范围保留，寻求授权的开放等价物。不得绕过保护或隐藏调用运行时。

### 6.2 跨主机统一工程

- **核心与外壳。** 纯 Rust 领域 API 与本地引擎协议分开。协议含版本协商、请求号、文档修订、能力清单、类型化二进制缓冲、取消、进度和稳定错误。保留既有 CLI JSON。大值分块或传摘要。拒绝过期界面响应。保住 Windows 行为，用同一任务试验跨平台桌面外壳。根据启动、文本输入、无障碍、绘图和体积选型。WASM 可选，独立限额。
- **工程数据。** 算法、公式、元件定义、设备修订、模型、材料、常数、案例和独立参考各用独立 ID。绑定单位、不确定度、条件、校准日期、来源权利、作者、审核者和状态。AI 补录从待审开始。缺失保持未知。计算完成、数值通过、资料已审、工程适用分别记录。依赖改变后脱离原资格，仅失效受影响结果，原件只读保留。
- **工程生命周期。** 版本清单含内容哈希、相对路径、锁文件、源码、模型、参数修订、容差、来源与结果。区分草稿、已提交工程与不可变运行。崩溃日志绑定具体基线修订。先校验暂存副本，在支持的平台原子发布最终清单。中断恢复不得覆盖原件。测试旧读取器拒绝不兼容大版本。
- **包与互操作。** 本地签名包带锁定解析、离线文档、显式权限、测试夹具、回滚和撤销信息。先做版本化 C 数据边界及隔离子进程协议。按方向增加 Python、C++、Java、.NET/COM 和服务桥接。规定所有权、寿命、回调、异常、线程、数组顺序和字节序。[MEX](https://www.mathworks.com/help/matlab/matlab_external/choosing-mex-applications.html) 源码适配、二进制 ABI 与 S-function 生命周期独立验收。原生模块能执行任意代码，默认关闭，按发布方、包和权限开启。本地通路不要求账号、网络、遥测或专有运行时。

## 7. 独立验收设计

**以下 A–L 为未来试验规格，尚无这些新命令。** 打开候选前冻结夹具、种子、失败类别、预算、参考构建及数值门槛。下列建议容差仅用于指定输入，先用独立参考验证可行性。若不可行，为用例升版并同时重跑基线与候选。不得根据失败候选倒推容差。

收集四类独立证据。**合成**覆盖边界、置换、病态和已知解。**真实软件生成的合成样本**由获授权目标安装环境生成并保存自编输入。**实测**要求传感器标定、时钟同步、单位与不确定度。**迁移**要求经授权真实工程和锁定依赖，原样通道不得手改。留出盲测集。翻译、辅助和有损通路单列。保留合法公开复现材料和受控私有摘要。仅有私有结果不足以支持可公开复现的声明。

### 7.1 值与程序

**A · 所有权。** 按列生成 1…24，形状 [2,3,4]。A 赋给 B，写 B(2,3,4)=−1，A 末项须仍为 24。重叠列复制先取旧右端。反转两轴、置换、选空轴、重塑并经重复视图赋值。[2,1,4]+[1,3,1] 扩为 [2,3,4]。独立坐标循环核全部位值，含 ±0、复数共轭、整数与非法转换。只读无载荷复制。本例共享完整 F64 写入仅需一次 192 字节逻辑分离。另计分配器余量。事务预算少一字节时拒绝，所有别名不变。

**B · 原生稀疏计划。** 一基 COO 取 (1,1,2)、(1,1,−1)、(2,3,4)、(3,2,−2)、(3,2,2)，形状 3×3。求和去零后 nnz=2，x=[3,5,7]ᵀ 得 [3,28,0]ᵀ。同计划重绑 x=[1,2,3]ᵀ 得 [1,12,0]ᵀ。验 CSC→CSR→CSC、独立配置显式零保留及多次加载快照。拒绝乱序交换索引、过期签名与数值溢出。100,000² 逻辑单位阵只存 100,000 项，乘全一向量应不变，禁止分配稠密方阵，预算单列。由未来类型化输入通道提供数据，不要求超大文本字面量。

**C · 程序行为。** 覆盖折叠维度中的 `end`、重复和逻辑索引、隐式扩展、非共轭与共轭转置、名称遮蔽、包和私有函数、匿名捕获、嵌套可变状态、多返回值、可选和变长参数、继承、重载、句柄别名、异常捕获与栈展开。每例按前端冻结标准输出、警告或错误类别、位置、工作区差异、文件副作用、断点和调用栈。第二次循环后取消，比完整旧状态。重绑两批数据重放，再改变搜索顺序核失效。原生与 MATLAB 配置的有意差异明确列出，不归一化抹去。

### 7.2 数值与实测数据

**D · 两组观测数据。** [NIST Longley](https://www.itl.nist.gov/div898/strd/lls/data/LINKS/DATA/Longley.dat) 含 16 个观测、六个自变量和截距。残差自由度须为 9，各系数相对误差 ≤1e−7，残差平方和 836424.055505915 相对误差 ≤1e−9。比较缩放列主元 QR 和独立 SVD，恢复列置换，再重复一列触发秩诊断。[NIST Thurber](https://www.itl.nist.gov/div898/strd/nls/data/LINKS/DATA/Thurber.dat) 含 37 条半导体迁移率观测，按给定七参数三次有理式从两组起点拟合。残差自由度为 30，观测点分母有限且非零，残差平方和对 5642.7082397 的相对误差 ≤1e−7，参数相对误差 ≤1e−5。保存拟合单位和残差图，搬移重开复算。仅为检查抄录，用公布的舍入系数代回两份原表，所得残差平方和约 836424.05550625 与 5642.708239667。本次未运行 Numveris 拟合。

**E · 频谱任务。** 采用脉冲、零、整频点复单音、非整频点单音和固定种子噪声，长度 1、7、32、257、1024、4096。测试双方向、分页批次和反向步长。拟议普通 binary64 对照独立 ≥100 位直接 DFT，归一化单位尺度输入最大分量误差 ≤`100·2⁻⁵³·max(1,ceil(log₂ N))·max(1,Σabs(x))`，逆参考按 1/N 缩放。核往返、冻结噪底以上相位及同归一化能量。旧保位与拒绝门禁不变。实测时间缺口须明示重采样或拒绝。

### 7.3 工程场景

**F · 层级与混合执行。** 在 1、8、64 层及预算边界复用同一控制器定义，展开两个实例，仅激励一个。反转声明顺序、启停一个子系统并重接总线。合成 [0,1] 秒含两端，传感器周期 1 ms，控制器 10 ms，均零相位。要求 1001、101 次触发和 101 次同刻，累计漂移不超过 1e−12 秒。0.5 秒时加入故障和复位。冻结有序转换记录，比左采样、保持值、右侧解、未激活状态及 0.47 秒续跑结果。失败环路和错单位须指出涉及的两个端口。旧图先复位再采样和 v13 左读数分别立约。按声明检测范围测试双过零与相切。

**G · 一份混合电路。** 先保留 [ACCEPTANCE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/ACCEPTANCE.md) 中 5 V 滤波器和 3,001 点 RLC 参考。再设地 0，源 S=1 V，S 至 A 为 R=100 Ω，A 至 B 为 L=10 mH，B 至 0 为 C=10 µF，初始储能为零。在 B 至 0 并接二极管（Is=1e−12 A，nVt=0.026 V）、感测 B−0 的 g=1 mS 压控电流源和串联理想开关的 1 kΩ 负载。2 ms 闭合、4 ms 断开。后向欧拉步长分别取 20、10、5、2.5 µs，精确对齐两事件，运行至 8 ms。开关只接入负载，不直接短接电容。

- 独立降维取 `i=iL`、`v=vB`、开关标志 `s∈{0,1}`，得 `L·di/dt=1−100i−v` 与 `C·dv/dt=i−Is·expm1(v/0.026)−(0.001+s/1000)v`。离散参考把后向欧拉电流代入第二式，括住单调电压方程根并高精度二分。左端点前沿用旧模式，右侧施加新代数约束。逐状态含事件两侧按绝对 1e−10 V 或 1e−12 A 加相对 1e−8 比较。
- 连续动力学对照独立收敛的降维 [Radau 积分](https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.solve_ivp.html)，在开关处切段。元件定律匹配时再用独立 [ngspice](https://ngspice.sourceforge.io/docs.html) 电路。高于参考噪底时，末两次平滑段步长减半误差比须在 [1.5,2.7]，否则暂缓加密。逐节点含地核 KCL、源功、电阻和结热、受控源功率、储能变化以及每步后向欧拉数值耗散 `(L·Δi²+C·Δv²)/2`。建议能量平衡误差除以各项绝对值和（下限 1e−12 J）后 ≤1e−8。浮地、矛盾理想驱动及后期理想钳位须拒绝，不发布部分成功。

**H · 多域耦合与实测。** 在已有电机负载阶跃试验增加绕组热模型 `Cth·dT/dt=i²R−(T−Tamb)/Rth`。取 R=1 Ω、Cth=10 J/K、Rth=2 K/W，环境和初始 300 K。单独用 2 A 恒流见证，预期 `T=300+8(1−exp(−t/20))` K，合格自适应求解器在 0–100 秒每 0.1 秒观测，最大偏差 1e−4 K。接回电机后对比电输入积分与机械功、磁能、动能、热储能、摩擦和散热。独立模型须统一约定。真实设备预登记标定不确定度、带宽、对齐与留出负载轨迹。拟合轨迹不得重复算作验证。缺仪器时实测行保留 ?。

### 7.4 迁移与交付

**J · 交换。** 将合成字节夹具与真实外部软件生成的自编样本交叉，覆盖适用的双字节序、压缩与非压缩、未知记录、损坏、截断、非法尺寸和缺失引用文件。导出后用独立读取器及目标工具重读。形状、类型、名称与指定位值须完全相同，静默损失为零，原件摘要不变，无回调或额外写入。真实 SLX 须走完自编模型 → 导出 → 图导入 → 原生编辑运行 → 新文件导出 → 外部重开与对时轨迹比较。仅生成 ZIP 只能计生成方一行。

**K · 完整用户旅程。** 导入带单位、两个缺口和一个尖峰的测温数据。映射坐标、修订一个传感器、拟合、绘图、导出，在保存时强制中断。清空测试缓存后换路径、再换机器重开最后提交工程。核对每个原始样本、缺失掩码、极值、绘图坐标、单位、参数修订、参考和 CLI 输出。离线记录网络尝试，要求隐式调用为零、数据无损。验证纯键盘、读屏标签、国际输入、高 DPI、位图与矢量导出及无界面报告。每个声明支持的桌面独立复跑，离线 HTML 另用真实浏览器验收。

**L · 部署。** 构建含可选依赖的本地包。测全新安装、离线解析、依赖缺失、ABI 不兼容与回滚。交换自有 FMU，声明支持状态保存恢复时须验证。对同一控制器分模型、软件、处理器、硬件在环比较。定点位值和时钟顺序完全一致，浮点在冻结包络内，指定板卡和时段内零超期。测最坏时延、抖动和内存。缺板卡或获准参考不记平台通过。

## 8. 硬件、资源与可比性能 · F6

### 8.1 以可测准入逐步替代固定上限

当前 [limits.rs](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/limits.rs) 规定矩阵 100,000 元素、工作区 200,000 标量槽、稀疏 300,000 项、线性工作量 4,000 万、100,001 个样本和 12 通道。私有 [Policy](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/value_foundation.rs#L31-L50) 允许逻辑计数至 10¹⁰，但稠密仅 100,000 项、载荷 8 MiB。[Limits](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation.rs#L39-L53)、[ViewLimits](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation/views_runtime.rs#L7-L19) 和[序列化器](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_foundation/views_runtime.rs#L501-L579)分别限制工作量 2 亿、累计载荷 16 MiB、稠密驻留 8 MiB 和响应 2 MiB。[Physics](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics.rs#L25-L44) 与图另有限制。各替代路径有边界、取消和失败证据前保留原配置。

**策略。** 在用户配额、进程或容器额度、架构寻址、实测可用内存和显存、预留余量后可用存储中取相应最小值，形成显式任务预算。按分配去重驻留缓冲，另计元数据、代码缓存、暂存、输出、锁页传输、分解填充、逐线程临时区、临时磁盘、步数、期限和取消时延。计入寿命重叠。使用受检运算、可失败预留和分阶段复查，再独立测操作系统工作集或 RSS 峰值。不可预测填充采用增量预留加事务中止。分块、流式、外存或精简输出均由用户明确选择，不暗改类型、顺序、结果数量或精度。

**建议验收主机。** 每次固定真实系统镜像、芯片、指令集、内存、电源设置与存储。从 2 GiB 受限执行器、8 GiB 桌面、≥32 GiB 工作站开始。受限执行器试用含启动在内的 512 MiB 进程预算和独立 1 GiB 临时文件配额。以上是试验环境。测每个上限的下方、等值和上方。静态可知超额要求内核前拒绝，不许因耗尽内存被杀、留下部分工程或泄露句柄。可取消 CPU 区块建议 100 次固定种子试验中从主机请求至确认停止 p99 ≤250 ms。不可中断后端单列。

| 规模阶梯，未实测者均为建议 | 升阶前必交数据 |
|---|---|
| 流式 10⁴、10⁵、10⁶、10⁷ 行再到超过内存 | 文件与生成源分列，核摘要、行数、缺口、极值、积分、首图时间、吞吐、内存和磁盘峰值。有界窗口对比不同块长。 |
| 稠密 10⁴…10⁷ 元素，GEMM 阶 32、128、256、512、1024、2048、4096，另加长窄、复数和视图 | 分开分配和算量。三块独立实 F64 方阵打包前至少 24n² 字节，4096 阶即 384 MiB，算量约 2n³。千万个 F64 元素本身为 80 MB。可行时完整对照，大规模另做独立残差抽查。 |
| 稀疏 n=10³…10⁶，对角、网格、鞍点、非对称电路、高低填充 | 报 n、原始 nnz、索引字节、排序、符号与数值时间、因子 nnz、峰值填充和迭代数。u32 索引 F64 CSR 向量外载荷为 12·nnz+4·(行数+1) 字节。构造、SpMV、求解和多右端分列。 |
| 混合 10²…10⁵ 方程、层深扇出、事件突发及长跑 | 测结构分析、雅可比、线性求解、拒步、事件吞吐、每秒接受仿真时间、日志开销、守恒与检查点恢复。含长跑内存趋势和刻意磁盘满中断。 |

### 8.2 测量和公开规则

- 分开冷安装启动、进程启动、解析绑定验证、热计划重放、内核、分解复用、传输同步、输入输出、图表更新与用户全程。样本量足够时记 p50/p95/p99，另记吞吐、CPU、RSS 或工作集峰值、显存、分配与复制字节、有表计时的能耗、输出摘要和误差。设备同步后停表。禁止热内核对冷进程。
- R7 原判定不改。新性能声明建议冻结至少三个独立会话，每例每会话预热五对、计时 ≥30 对，预定平衡 AB/BA 次序，固定亲和性和线程，另记首次启动。保留原始数据与中断。报告配对比中位数和按会话再按样本对重采样的预登记 95% 区间，固定种子抽样 10,000 次，列会话差异。噪声过大或检验力不足时暂缓并设计新批次。不事后删样本。
- 建议优化门禁在正确性和预算通过后执行。主任务基线/候选耗时比置信下界须 >1.05，任何保护任务中位耗时不得超过原 110%，内存峰值不得超过原 110% 或绝对配额，拒绝不得增加，精度不得放宽。亚毫秒用例预设绝对差。纯架构改造可在预注册的不退化门禁下晋级，不作提速声明。
- MATLAB 对比需另获授权，在同一主机采用相同任务、数据、指定版本、线程、精度、输出及计时边界。记录编译/JIT 预热、工具箱、BLAS、GPU 传输及失败。逐例公开区间、盈亏平衡规模与边界。其他实现或机器不能填此行。旧路线中的 150 MB 基础包、2 秒冷启动和 200 MB 空闲内存目标须在固定桌面档复核。采用前定义包体字节、首次可交互 p95 和空闲 60 秒后稳定驻留集。

### 8.3 平台验收矩阵

| 通路 | 本次审查证据 | 发布前须补证据 |
|---|---|---|
| Linux x86-64 GNU | 指定 CI 行及历史 RC CLI 为 V。第 10 节计时主机另列。 | 固定最低发行版与 C 库。测全新解包、离线安装、CLI、所称显示系统上的原生桌面、文件权限、大小写敏感路径、搬移、升级和回滚。 |
| Windows x64 GNU | 指定 CI 行为 V。历史 RC 工作台记录独立。 | 真机干净 GUI 与 CLI、非 ASCII 路径、文件锁、显示缩放、键盘和崩溃恢复。MSVC 作为另一目标实测后方可声明。 |
| macOS arm64 与 x86-64 | 本次审查两种架构各为 ?。 | 实机原生构建、适用的分发签名和公证、离线首启、权限、视网膜屏缩放、包搬移与回滚。转译和交叉编译不能代替。 |
| Linux/Windows ARM、加速器和集群 | 逐设备、驱动和部署记 ?。 | 固定原生包、驱动/SDK 与内存拓扑。核传输、重连、缓冲寿命与确定性设置。实验室没有的设备维持未验。 |
| 离线 HTML 与 WASM | 指定 Node 检查为 V。该候选真实浏览器为 ?。 | 各声明浏览器及版本从磁盘打开自包含文件。干净配置下测真实选文件、另存、重载、无障碍、堆上限、数值一致和零网络尝试。 |

一种编译器或包的结果不能覆盖另一种。记录包摘要、系统构建、ABI、硬件档、特性矩阵、工具链和离线轨迹。CLI 与界面对比须按同一计算身份和完整原值进行，另核显示舍入。

## 9. 上游项目审查与依赖政策

**下一轮评审建议。** 由项目用 Rust 自主实现并控制语言、类型与量纲规则、所有权模型、诊断、调度、元件方程和求解器的可观察行为。CPU 数值内核优先评估 faer 和 RustFFT。对刚性系统，通过可选 C 接口试验 SUNDIALS。稀疏排序、矩阵分解和仿真集成分别决策。下表提出使用方式与发布门槛，不代表已经审定仓库锁定的依赖、引入代码、获准再分发或证实行为等价。

### 9.1 集成、自研与对拍的分工

| 项目与一手资料 | 建议用途与工程边界 | 许可核查与决策 |
|---|---|---|
| RunMat [编译流程](https://runmat.com/docs/runtime/compiler) · [HIR 源码](https://github.com/runmat-org/runmat/blob/main/crates/runmat-hir/src/lib.rs) | 研究绑定标识和源码位置如何贯穿控制流转换与虚拟机分派。自行规定调用与索引歧义、闭包捕获等语义。保存可追溯的设计记录并自行编写用例。 | [BUSL-1.1 条款](https://github.com/runmat-org/runmat/blob/main/LICENSE.md)涉及 0.7.0 及以后版本和 0.7.0 之前的开发版本，每个版本首次发布三年后转为 Apache-2.0。[附加授权](https://github.com/runmat-org/runmat/blob/main/FREE-USE.md)排除其定义的竞争性产品或服务，把实际采信研究结果的使用视为生产使用。限于公开设计分析。具体权利审查通过前，禁止复用代码、捆绑运行时或以其基准结果作为决策依据。 |
| GNU Octave [索引文档](https://docs.octave.org/latest/Index-Expressions.html) · [数组源码](https://github.com/gnu-octave/octave/blob/default/liboctave/array/Array-base.cc) | 在验证环境单独安装 Octave，对拍向量方向、重复索引、维度折叠和逻辑掩码。分版本记录 Octave 扩展和差异。 | 项目采用 [GPL-3.0-or-later](https://github.com/gnu-octave/octave/blob/default/COPYRIGHT.md)。扩展包单独审查。默认不随产品分发解释器、上游脚本或测试。 |
| Julia [性能指南](https://docs.julialang.org/en/v1/manual/performance-tips/) · [广播源码](https://github.com/JuliaLang/julia/blob/master/base/broadcast.jl) | 研究动态分派与特化循环分离、广播融合和复用中间结果时的主动物化。在外部核对选定算术。由本项目 IR 规定舍入、副作用和求值顺序。 | 核心为 [MIT](https://github.com/JuliaLang/julia/blob/master/LICENSE.md)。[第三方条款](https://github.com/JuliaLang/julia/blob/master/THIRDPARTY.md)涉及 SuiteSparse 的混合许可。避免要求用户安装 Julia 运行时。 |
| NumPy [视图文档](https://numpy.org/doc/stable/user/basics.copies.html) · [索引源码](https://github.com/numpy/numpy/blob/main/numpy/_core/src/multiarray/mapping.c) | 用形状、步幅和数据类型用例对拍。显式转换轴顺序、索引起点、广播和类型提升。NumPy 基本切片可能共享写入，RUAT 须用写时复制保持值语义。 | NumPy 自身为 [BSD-3-Clause](https://github.com/numpy/numpy/blob/main/LICENSE.txt)。[二进制 wheel 与捆绑库](https://github.com/numpy/numpy/blob/main/doc/source/license.rst)需单独列清单。仅用于验证。 |
| faer [API](https://docs.rs/faer/latest/faer/index.html) · [源码](https://docs.rs/faer/latest/src/faer/lib.rs.html) | 评估借用矩阵视图、选主元 LU、列主元 QR 和 SVD。适配层负责秩阈值、警告行为、逐页迭代和数据打包。单独评测小矩阵。 | [清单](https://docs.rs/crate/faer/latest/source/Cargo.toml.orig)与[镜像许可证](https://github.com/sarah-quinones/faer-rs/blob/main/LICENSE)标明 MIT。发布包另含移植代码声明，发布前须完成下述逐文件审查。 |
| RustFFT [API](https://docs.rs/rustfft/latest/rustfft/) · [规划器](https://docs.rs/rustfft/latest/src/rustfft/plan.rs.html) | 复用规划器与 SIMD 选择。自行实现选轴、补零、截断、跨步批处理和逆变换缩放。限制计划与临时工作区内存。 | [清单](https://docs.rs/crate/rustfft/latest/source/Cargo.toml.orig)提供 [MIT](https://github.com/ejmahler/RustFFT/blob/master/LICENSE-MIT) 或 [Apache-2.0](https://github.com/ejmahler/RustFFT/blob/master/LICENSE-APACHE) 两种选择。记录所选授权并保留适用声明。 |
| SuiteSparse [概览](https://github.com/DrTimothyAldenDavis/SuiteSparse) · [KLU 数值重分解](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/KLU/Source/klu_refactor.c) | 单独评估排序算法。对稀疏电路矩阵比较 KLU。仅在结构和排序不变时复用符号分析。数值更新时重新检查主元和残差。 | [AMD](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/AMD/Doc/License.txt) 与 [COLAMD](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/COLAMD/Doc/License.txt) 为 BSD-3-Clause。[BTF](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/BTF/Doc/License.txt) 与 [KLU](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/KLU/Doc/License.txt) 为 LGPL-2.1-or-later。[UMFPACK](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/UMFPACK/Doc/License.txt) 的公开许可为 GPL-2.0-or-later。[CHOLMOD](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/CHOLMOD/Doc/License.txt) 按模块区分，例如 Cholesky 为 LGPL-2.1-or-later，Supernodal 为 GPL-2.0-or-later。审查完整的 [KLU 依赖链](https://github.com/DrTimothyAldenDavis/SuiteSparse/blob/dev/KLU/README.txt)。暂缓混合打包。 |
| SUNDIALS [模块](https://github.com/llnl/sundials) · [IDA 数学说明](https://sundials.readthedocs.io/en/latest/ida/Mathematics_link.html) · [源码](https://github.com/LLNL/sundials/blob/main/src/ida/ida.c) | 对常微分方程试验 CVODE，对残差形式的微分代数方程试验 IDA，对非线性系统试验 KINSOL。IDA 采用 1–5 阶变阶 BDF，一致初值计算能力有明确的适用问题范围。项目自主负责结构分析、降指标、量纲缩放和事件顺序。 | 核心为 [BSD-3-Clause](https://github.com/llnl/sundials/blob/main/LICENSE)。从最小串行构建起步。[可选库](https://sundials.readthedocs.io/en/latest/sundials/Install_link.html)尤其 KLU 及语言绑定须另审。 |
| Modelica [连接规则](https://specification.modelica.org/maint/3.6/connectors-and-connections.html) · [流体输运变量](https://specification.modelica.org/maint/3.6/stream-connectors.html) · [规范源码](https://github.com/modelica/ModelicaSpecification) | 从规范推导势变量相等、带符号流量守恒、随流向混合的测试。另行定义层级、初始化与事件行为。 | 取自 3.6 版的内容保留[该版发布声明](https://specification.modelica.org/maint/3.6/)。[规范仓库许可证](https://github.com/modelica/ModelicaSpecification/blob/master/LICENSE.md)为 CC BY-SA 4.0。记录确切版本，解释文字自行撰写。 |
| Modelica 标准库（MSL）[目录](https://doc.modelica.org/om/Modelica.html) · [电阻源码](https://github.com/modelica/ModelicaStandardLibrary/blob/master/Modelica/Electrical/Analog/Basic/Resistor.mo) | 自行设定模型参数，对拍热耦合和电损耗。核查单位、初值和外部资源后再准入选定元件。 | 受审仓库根目录采用 [BSD-3-Clause](https://github.com/modelica/ModelicaStandardLibrary/blob/master/LICENSE)。外部函数、数据、图像和所选具体版本分别审查。 |
| OpenModelica [指南](https://openmodelica.org/doc/OpenModelicaUsersGuide/latest/) · [编译器源码](https://github.com/OpenModelica/OpenModelica/blob/master/OMCompiler/Compiler/SimCode/SimCodeMain.mo) | 用外部环境验证自编模型。保存编译器、库、求解器和事件设置。追查双方是否使用相同积分器。 | [编译器条款](https://github.com/OpenModelica/OpenModelica/blob/master/OSMC-License.txt)提供 AGPL v3 和与 OSMC 会员资格相关的其他选项。[运行时条款](https://github.com/OpenModelica/OpenModelica/blob/master/OSMC-Runtime-License.txt)对其覆盖的代码另提供 BSD New。生成代码、编译器和运行时授权分别核查。 |
| FMI 3.0.2 [规范](https://fmi-standard.org/docs/3.0.2/) · [C 头文件](https://github.com/modelica/fmi-standard/blob/v3.0.2/headers/fmi3Functions.h) | 对模型交换测试宿主积分，对联合仿真测试参与方求解，对调度执行测试宿主激活模型分区。导入与导出分别验收。 | [文档采用 CC BY-SA 4.0，附带代码采用 BSD-2-Clause](https://github.com/modelica/fmi-standard/blob/v3.0.2/LICENSE.txt)。每个 FMU 单独审查权利与二进制内容。将其中的原生代码视为不可信载荷。 |

**会改变选型的审查实例。** 本次查阅的 faer 发布包页面显示版本为 0.24.4。[Eigen 声明](https://docs.rs/crate/faer/latest/source/COPYING.EIGEN.MPL2)列出采用 MPL-2.0 的分治 SVD 移植算法。还需核对 [LAPACK](https://docs.rs/crate/faer/latest/source/COPYING.LAPACK.BSD)、[AMD](https://docs.rs/crate/faer/latest/source/COPYING.SUITE_SPARSE.AMD.BSD) 和 [COLAMD](https://docs.rs/crate/faer/latest/source/COPYING.SUITE_SPARSE.COLAMD.BSD) 声明。映射实际分发文件及启用路径，履行适用的 [MPL 源码提供](https://www.mozilla.org/en-US/MPL/2.0/FAQ/)和署名义务，或用构建证据证明已排除相关代码。仅扫描 crate 级 SPDX 标记无法完成审查。此发布包仅作示例，须另行解析仓库实际锁文件。分支头和 `latest` 链接可能变化。

### 9.2 适配器准入测试

以下为拟议验收用例。实施前冻结计算配置、阈值、随机种子与独立期望结果。通过公开脚本或模型入口，逐一显式指定后端并记录实际采用的后端。缺少适配器时保持不支持状态，静默回退判失败。

1. **别名与中间表示转换。** 构造 `A = reshape(1:24,[2 3 4])`，执行 `B = A`，再执行 `B(:,2,:) = B(:,1,:)`。应有 `A(1,2,4) = 21` 与 `B(1,2,4) = 19`。核对解释与优化路径的完整数组、形状、类型、诊断和仍被持有的别名。再测源与目标重叠、空轴和重复下标。统计复制字节数，分离前禁止直接修改共享缓冲。
2. **稠密矩阵与频谱。** 用独立构造的已知解和范数后向误差检验 LU 求解。对于秩亏 QR 和重奇异值，检查秩、重构、正交性和不变子空间。对长度 1、7、64 和 257 的 FFT，在连续与跨步轴上分别用高精度直接 DFT 核验两个方向。RustFFT 两个方向均不缩放。逆变换每个变换轴恰好应用一次倒数因子。测试脉冲、复单频、全零和往返变换。规划、打包、执行和写回分开计时。
3. **电路与混合仿真。** 对初始电压为零的 1 µF 电容，经 1 kΩ 电阻施加 1 V 阶跃。以伏特为单位核对 `vC(t) = 1 − exp(−t/1 ms)`，半压穿越时刻为 `1 ms × ln(2)`。用解析解检查组装残差、支路电流、节点平衡和事件序列。另测拓扑变化、时钟沿与事件重合、初值不一致。须使过期符号状态失效，并按文档恢复或返回带类型的失败。保留拒步与求根迭代记录。
4. **独立性。** 记录双方算法、库、版本、精度和线程设置。两个前端调用同一求解器可验证转换过程。数值签收另需解析解、更高精度结果或独立实现的参考。涉及 MATLAB 系列兼容性声明时，须有经授权的目标版本实跑或获准且来源可追溯的记录。明确登记差异与参考环境不可用的情况。

### 9.3 再分发与离线发布门禁

- **审批前**附上不可变的上游版本标识及归档哈希、各目标实际启用的特性、构建和运行依赖图、复制或生成材料的来源、许可正文、所选授权、义务、责任人、复核人和移除方案。清点原生目标文件、可选加速器、示例、测试数据和安装包内容。区分内部验证与各个分发包。
- **构建时**对照软件物料清单核验实际链接文件与打包资源。按适用条款检查声明、对应源码和重新链接所需材料。检查外部接口的整数位宽、标量表示、回调所有权、取消、错误和线程上限。权利不明或产物不符时拦截对应包。动态加载或进程隔离本身不会赋予许可。
- **发布时**在各目标的干净环境中断网、清空缓存，用签名本地包安装。无须安装参考软件即可启动、加载模型、执行、保存和重开。验证缺失可选后端时有明确诊断。归档追踪记录、内存峰值、哈希和上一份验收通过的包。任何后端升级均须重做许可、精度、资源和性能检查。失败时禁用该后端，重新验证上一份获准配置后才能晋级。

### 9.4 仓库现有依赖

仓库[许可证](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/LICENSE)为 MIT。对比[核心锁文件](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/Cargo.lock)与 [MAT7 适配器锁文件](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/mat7-exact/Cargo.lock)，后者解析出本地受限 zlib 适配器、[miniz_oxide 0.9.1](https://docs.rs/crate/miniz_oxide/0.9.1) 和 [adler2 2.0.1](https://docs.rs/crate/adler2/2.0.1)。[zlib 清单](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/zlib-bounded/Cargo.toml)关闭默认特性，选择 `block-boundary`。所读[上游 0.9.1 清单](https://github.com/Frommi/miniz_oxide/blob/master/miniz_oxide/Cargo.toml)列出 MIT OR Zlib OR Apache-2.0。adler2 介绍标明 0BSD。打包前逐包核实实际缓存归档、校验值、编译特性和随附声明。不能笼统宣称项目无第三方代码。检索服务无法读取 faer 的 Codeberg 主站，以上采用发布包文件及 GitHub 镜像。许可结论属于初筛，仍须按所选分发物审查。

**每个后端的决策顺序。** 先说明用户缺失操作。并列比较合格 Rust 路径、适配器和外部参考的数值一致、目标平台、含转换的总时间、内存、维护、离线安装、安全更新与分发权。保留被否方案及停用条件。含 unsafe 的外部接口独立于禁用 unsafe 的核心，另行审查所有权和异常边界，必要时进程隔离。禁止未声明下载，除 crate 外审查构建脚本、原生传递库和生成表。禁止从代码许可推定数据或测试使用权。

## 10. 复核 R7 证据与复跑验收

### 10.1 固定提交通过了哪些检查

本次审计逐项汇总 [提交 fa0c0aa](https://github.com/yuchenmax88-wq/rust-matlab/commit/fa0c0aa0379f1237b763de01a59b91e15df46ea6) 的 GitHub 作业日志，并从已公开的逐次样本复算统计结果。未重新运行产品、测量性能或构建发布包。[v1.0.0-rc.1 预发行版](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1) 应单独登记。其[标签](https://api.github.com/repos/yuchenmax88-wq/rust-matlab/git/ref/tags/v1.0.0-rc.1)指向 `b6efc17ba17028b100c3b0a9f71df38923f39cba`。发布记录中的 Linux 默认套件为 623/0/2，数值验收为 49/49。本次只核对标签和发布元数据，未独立核验归档内容及其历史不可变性。

[默认工作流](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849)和[可选工作流](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792)的八项作业全部成功。各单元格为 x86-64 GNU 平台、rustc 1.101.0 的 Rust 测试通过数 / 失败数 / 忽略数。各行重用了大量相同测试，相加会重复计数。

| 配置 | Linux | Windows | 同一作业中的其他检查 |
|---|---|---|---|
| 默认配置 | [699/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849/job/160589307466) | [698/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849/job/160589307096) | 49/49、CLI、Node 下的嵌入式 WASM |
| `native-feature` | [703/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307445) | [702/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307548) | 实验性 MAT5 mxdouble、49/49 |
| `mat7-adapter` | [15/0/0](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307525) | [15/0/0](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307193) | 独立构建及导出、混合、类型合成脚本 |
| `runtime-foundation` | [700/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307602) | [699/0/2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307408) | 显式开启实验特性的 release CLI 与独立 Python 校验器对拍 |

两平台的默认总数各由 120 条 Rust 测试汇总行相加得到。[一项符号链接拒绝测试](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/v09_prj_definition_cli.rs)仅适用于 Unix。两项忽略记录分别是需要单独选择的流式压力试验，以及由往返测试主动拉起的[编解码子进程](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/v07_subsystem_codec.rs#L276-L295)。[默认工作流定义](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/.github/workflows/quality.yml)启用了 `--no-bench`。Node 在模拟 DOM 中执行了实际嵌入的 WASM，包含 17 个 FFT 向量、8,074 个逐位比较分量和 7 次预期拒绝。真实浏览器、原生桌面界面、Windows MSVC、macOS、ARM 和性能均需另行验收。复核时两次运行的 Actions 制品列表均为空。

### 10.2 通过默认用户入口复跑

从已检出指定提交的全新隔离工作树根目录开始。使用 Linux x86-64 GNU 的 POSIX shell，预备 Git、Rust 1.101.0、rustfmt、Clippy、`wasm32-unknown-unknown` 目标、Node、可用 `python` 调用的 Python 3，以及锁文件指定的依赖。工作流按浮动 stable 选择工具链，每次复跑都应记录实际版本。采用 Cargo 默认路径，不覆盖构建配置。此提交的 run-demo.cmd 在新检出时可能因行尾规则被标为已修改；下列检查仅允许它与固定 Git blob 逐字节相同，其他改动均拒绝。下列命令遇到非预期失败就停止，还需检查文中列明的输出字段。

```sh
set -eu
test "$(git rev-parse HEAD)" = "fa0c0aa0379f1237b763de01a59b91e15df46ea6"
git diff --cached --quiet
git diff --quiet -- . ':(exclude)run-demo.cmd'
test -f run-demo.cmd && test ! -L run-demo.cmd && test ! -x run-demo.cmd
git show HEAD:run-demo.cmd | cmp - run-demo.cmd
test -z "$(git ls-files --others --exclude-standard)"
rustc -Vv
cargo -V
node --version
python --version
cargo run --locked --offline --example quality -- --full --no-bench
cargo run --locked --offline --example acceptance
./target/release/ruat calc examples/frequency.m
./target/release/ruat project projects/filter.ruat
```

[质量检查入口](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/examples/quality.rs)依次检查格式、Clippy、Rust 测试、数值验收、release CLI、热模型波形及离线功能。热模型参考为 `validation/heating.csv`，绝对容差 `1e-10`，相对容差为零。末行应包含 `offline page tested: true`。再次运行[数值验收示例](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/examples/acceptance.rs)，检查 JSON 中的 `suite=ruat-0.4-ideal-v1`、`status=pass`、零失败及 49 项检查。这些检查来自[七个理想算例](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/v04.rs)，覆盖 RC、RLC 的方程与图模型比对，以及电机、弹簧、温控、水箱和数字时序。参考来源为解析式和固定时序，无法据此判定实物保真度或跨产品等价性。[README 的两个入口](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/README.md#L102-L115)分别运行复数频响工作区和 RC 工程。前者应成功计算，后者应返回 501 个采样点并通过数值检查。

仅在主机资源预算允许时单独运行[千万行合成斜坡试验](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/v06_data.rs#L193-L222)。要求实际执行并通过一项测试，10,000,000 个有效采样，零缺失。输入为程序生成的流，结果只覆盖流式分析，文件吞吐量和通用求解规模仍需单测。

```sh
cargo test --release --locked --offline --test v06_data \
  ten_million_synthetic_points_with_analytic_reference -- --ignored --exact
```

### 10.3 实验运行时及拒绝行为

用单独的 Cargo 目标目录保留默认可执行文件。[可选工作流定义](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/.github/workflows/opt-in-quality.yml)将各特性放在不同作业中。独立 MAT7 适配器先执行 `cargo fetch --locked --manifest-path exchange/mat7-exact/Cargo.toml` 获取依赖，再运行离线步骤。准备依赖时可能需要联网。合成验证只覆盖指定配置。

```sh
set -eu
feature=runtime-foundation-experimental
out=target/r7-runtime
cargo clippy --locked --offline --features "$feature" --target-dir "$out" --all-targets -- -D warnings
cargo test --locked --offline --features "$feature" --target-dir "$out"
cargo build --locked --offline --release --features "$feature" --target-dir "$out" --bin ruat
bin="$out/release/ruat"
demo=examples/runtime_ordinary.rscript
"$bin" runtime-experimental --profile ordinary-f64-v1 "$demo" --result P
rc=0
"$bin" runtime-experimental --profile ordinary-f64-v1 "$demo" --result Missing || rc=$?
test "$rc" -eq 2
python -I -B validation/runtime-foundation-experimental.py "$bin"
```

[仓库示例脚本](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/examples/runtime_ordinary.rscript)应只输出一条 JSON，退出码 0，状态 `computed`，计划版本 4，F64 形状 `[4,1]`，列优先位值解码为 `[58,139,64,154]`，GEMM 调用两次。反例应返回 `R5_RESULT_NAME`，已启动内核数为零，无结果字段，stderr 为空，退出码 2。[CLI 集成测试](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/tests/runtime_experimental_cli.rs)还检查错误配置、超长或非法输入、溢出时无部分结果，以及旧 `calc` 对指定 2×2 矩阵求平方后按行优先返回 `[7,10,15,22]`。实验特性只接受有界的有限二维实数子集。[命令行入口](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/runtime_experimental_cli.rs)传入的取消标志恒为 false。

[独立 Python 校验器](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/runtime-foundation-experimental.py)保留 R5 标签。必须通过 36 条字面量路径和 18 个 GEMM 算例，其中 14 个接受，逐一核对 611 个串行 binary64 输出位值及精确有理数误差界，另有 4 个非有限结果应按预期拒绝。每个点积允许的绝对误差为 `4k·2⁻⁵³·Σ|aᵢbᵢ| + 4k·2⁻¹⁰⁷⁵`。额外的 250×1×400 外积通过 JSON 核对所有 100,000 个值均为 1。收据仅统计规定范围内的分配和工作量，进程峰值内存需另测。

### 10.4 复算计时判定

[冻结的计时脚本](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r6-cli-bench-r2.py)在同一台 Linux x86-64 主机上，从启动进程计时到完整接收 JSON，涵盖启动、解析、验证、执行和序列化。[R6 HOLD](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r6-native-storage-hold.jsonl)和 [R7 PASS](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r7-native-plan-pass.jsonl) 各有 380 条记录，包括 14 次预检、70 次预热和 280 次正式计时。两次预注册记录仅候选程序摘要不同，输入记录一致。所有记录退出码均为零，stderr 摘要对应空输出，同组内的 stdout 摘要一致。文件保留的是摘要，未附原始输出流。

| 合成维度 m×k×n | R5 中位数 ms | R7 中位数 ms | 配对速度比中位数 |
|---|---:|---:|---:|
| 2×2×2 | 1.247 | 1.263 | 0.996221× |
| 17×33×35 | 3.828 | 2.118 | 1.824075× |
| 32×32×32 | 4.366 | 2.325 | 1.884227× |
| 48×48×48 | 8.451 | 3.970 | 2.141750× |
| 60×60×60 | 12.616 | 5.746 | 2.151925× |
| 8×256×8 | 7.595 | 3.513 | 2.138602× |
| 250×1×400 | 11.768 | 11.580 | 1.037785× |

每组剔除 5 对预热，正式计时按 AB、BA 交替执行 20 对。先对每一对计算 `old_ns/new_ns`，再求组内中位数。只对 32、48 和 60 阶三组方阵的中位数计算几何均值，门槛为 ≥1.05。各组另要求候选时间中位数不超过旧值的 1.10 倍。若旧值低于 1 ms，则改用旧值加 0.1 ms 作为上限。复算确认 **R5→R6 为 0.995524× HOLD**，**R5→R7 为 2.055463× PASS**。R7 在 140 对正式计时中有 18 对更慢。该统计量仅支持这些固定任务的同机 CLI 比较，未证明 MATLAB 相对速度、纯 GEMM 内核性能、内存收益或其他平台的计时结果。

| 可执行文件 | 已记录的 SHA-256 |
|---|---|
| 计时 R5 | `62c8fa7dfb0ad1417bc09507837db35132229700baed3c8876913872534cf01d` |
| 计时 R7 | `6b59d884e7207ead3dbca5a7db753a128b4903335f52c1090db011679069491a` |
| Linux CI 运行时独立校验 | `3076e4841294435ed1698a5c44a2455fc83ab72a0292d989f3ba989a1f94c20e` |

Linux CI 二进制文件的摘要与计时 R7 不同。后续 NV-00 独立复核直接从保留的历史包中读取两份计时 ELF，分别与上述 R5/R7 摘要匹配，且两份计时前独立校验记录（退出 0）对应相同实际文件、同一合成输入及校验脚本。两者通过 18 个 GEMM 算例（14 接受、4 正确拒绝，611 位值）、36 个字面量及 10 万输出位值。见 [NV-00 证据绑定](NUMVERIS-NV00-EVIDENCE.zh-CN.md)。这补齐历史计时字节与正确性校验的绑定，但现有公开计时记录仍缺少 CPU 型号、精确编译器、构建参数及两份可执行文件与完整源码提交的可重建对应关系。CI 的独立正确性结果只直接归属于 CI 校验文件。脚本记录处理器亲和性，但不主动设置，也不构建程序或强制前置独立验收。

重新对比时，将 `R5_BIN` 和 `R7_BIN` 指向两个不同且来源可信的 release 可执行文件，将 `NEW_JSONL` 指向可写证据目录中尚不存在的路径。先核对摘要和来源，固定主机、亲和性、构建配置及线程设置，再对两个程序分别执行正确性校验。计时脚本以排他方式新建文件。要求退出码 0，末条记录为 `PASS`。出现 `HOLD` 时应连同原始样本保留。若无法取得历史程序，重新构建的程序须单独标识。仅利用[已有公开证据](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/RUNTIME-NATIVE-PLAN.md)即可复算统计结果，无需重建当时的二进制文件。

```sh
set -eu
test -x "$R5_BIN" && test -x "$R7_BIN" || exit 1
test ! -e "$NEW_JSONL"
python -I -B validation/runtime-foundation-experimental.py "$R5_BIN"
python -I -B validation/runtime-foundation-experimental.py "$R7_BIN"
python -I -B validation/f3-ordinary/r6-cli-bench-r2.py "$R5_BIN" "$R7_BIN" "$NEW_JSONL"
```

### 10.5 单独记录外部参考证据

可选交换测试使用另一份干净工作树，提前缓存独立适配器锁文件指定的依赖。三个输出目录名均须未被使用。要求所有命令退出码为零，原生数值验收 49/49，各适配器脚本完成对应的合成检查。下列命令选取测试和执行步骤，额外的格式与静态检查见上文可选工作流。

```sh
set -eu
cargo test --locked --offline --features mat5-mxdouble-experimental
cargo run --locked --offline --features mat5-mxdouble-experimental --example acceptance
manifest=exchange/mat7-exact/Cargo.toml
adapter=exchange/mat7-exact/target
cargo test --manifest-path "$manifest" --target-dir "$adapter" --locked --offline
cargo build --manifest-path "$manifest" --target-dir "$adapter" --locked --offline --release
python -I -B exchange/mat7-exact/validation/synthetic_export.py \
  "$adapter/release/ruat-mat7-exact" mat7-ci-evidence
python -I -B exchange/mat7-exact/validation/synthetic_mixed.py \
  "$adapter/release/ruat-mat7-exact" mat7-mixed-ci-evidence
python -I -B exchange/mat7-exact/validation/synthetic_typed.py \
  "$adapter/release/ruat-mat7-exact" mat5-typed-ci-evidence
```

[历史 Simulink 作业](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/50002409306/job/154131645323)基于 [7ba23a3](https://github.com/yuchenmax88-wq/rust-matlab/commit/7ba23a33261941431716cff13acee31cbaf87523)，使用 MATLAB 24.2.0.2712019 R2024b 生成项目自编的 Constant → Gain → Outport 模型并核验波形。日志明确说明未运行 RUAT。该次运行目前未列出可下载制品。[限定范围的 SLX 适配器](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/exchange/slx-r2024b/README.md)要求为真实载体测试提供另行核验的样本。应分别登记外部生成、载体核验、导入、执行和数值比较结果。相同且已核实的输入通过全部步骤之前，端到端结论维持未验证。

### 10.6 无需构建即可复算两份冻结计时记录

下列只读检查在固定提交根目录用 Python 3 运行。复算前先拒绝缺对、次序不符与摘要不一致。只检验公开记录的内部一致性，不能证明确由某二进制生成。两次历史判定都必须吻合，含 HOLD。

```sh
python -I -B - <<'PY'
import hashlib, json, math, statistics
from pathlib import Path

def verify(rows):
    assert len(rows) == 380 and rows[0]["type"] == "prereg"
    head = rows[0]
    assert (head["warmup_pairs"], head["timed_pairs"]) == (5, 20)
    assert head["compute_cohort"] == ["square32", "square48", "square60"]
    assert len(head["cases"]) == 7
    ratios, slower, ok = {}, 0, True
    for case, *dims in head["cases"]:
        data = [x for x in rows if x.get("name") == case]
        assert len(data) == 54 and data[0]["shape"] == dims
        pre = [x for x in data if x["type"] == "preflight"]
        assert [x["route"] for x in pre] == ["old", "new"]
        events = [x for x in data if x["type"] == "sample"]
        assert len(events) == 50
        assert len({x["stdout_sha256"] for x in pre + events}) == 1
        assert all(x["exit"] == 0 and x["ns"] > 0 and
                   x["stderr_sha256"] == hashlib.sha256(b"").hexdigest()
                   for x in pre + events)
        old, new = [], []
        for j in range(25):
            phase, i = ("warmup", j) if j < 5 else ("timed", j-5)
            pair = events[2*j:2*j+2]
            assert all((x["phase"], x["pair"]) == (phase, i) for x in pair)
            order = ["old", "new"] if i % 2 == 0 else ["new", "old"]
            assert [x["route"] for x in pair] == order
            if phase == "timed":
                t = {x["route"]: x["ns"] for x in pair}
                old.append(t["old"])
                new.append(t["new"])
                slower += t["new"] > t["old"]
        a, b = map(statistics.median, (old, new))
        ratio = statistics.median(x/y for x,y in zip(old,new))
        ratios[case] = ratio
        good = b <= (1.10*a if a >= 1_000_000 else a+100_000)
        ok = ok and good
        s = data[-1]
        assert (s["old_median_ns"], s["new_median_ns"]) == (a, b)
        assert s["nonregression"] == good and s["paired_median_ratio"] == ratio
    score = math.exp(sum(math.log(ratios[k]) for k in head["compute_cohort"])/3)
    verdict = "PASS" if ok and score >= 1.05 else "HOLD"
    assert verdict == rows[-1]["status"]
    assert math.isclose(score, rows[-1]["compute_geomean_paired_median_ratio"],
                        rel_tol=1e-13)
    return verdict, round(score, 6), slower

root = Path("validation/f3-ordinary")
for name in ("r6-native-storage-hold", "r7-native-plan-pass"):
    records = (root / (name + ".jsonl")).read_text(encoding="utf-8").splitlines()
    print(name, verify([json.loads(line) for line in records]))
PY
```

预期 `HOLD, 0.995524` 和 `PASS, 2.055463`，R7 有 18 对较慢。缺原始记录即阻塞，不得从汇总数补造。

### 10.7 用 CLI 验证工程、图与物理模型

在全新检出目录使用 10.2 默认构建。以下命令新建工作目录并保留全部证据。[graph](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/main.rs#L429-L448) 和 [physics](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/physics_cli.rs) 正常无参考退出为 3。[工作台运行](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/src/engineering_project/mod.rs#L578-L591)返回 0 可能仅代表点值通过，须另查独立核验状态。[digital.graph](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/projects/digital.graph) 在 6 ms 的采样应为 3 V。下列流程采用公开的 [RLC 电路](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/V08-ACCEPTANCE.md)、已有 [RLC 图](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/projects/rlc.graph)和逐点解析核对。

```sh
set -eu
bin=./target/release/ruat
e=$(mktemp -d ./target/acceptance.XXXXXXXX)
printf '%s\n' "$e"
rc=0
"$bin" graph projects/digital.graph "$e/digital" || rc=$?
test "$rc" -eq 3
"$bin" sample "$e/digital/waveforms.csv" output hold 0.006
cat > "$e/rlc.physics" <<'DECK'
ruat-physics 1
time 0.00001 s 0.030000000000000002 s
ground G
node Supply
node N1
node N2
voltage Drive Supply G 5 V
resistor R Supply N1 4 ohm
inductor L N1 N2 10 mH 0 A
capacitor C N2 G 100 uF 0 V
DECK
rc=0
"$bin" graph projects/rlc.graph "$e/graph" || rc=$?
test "$rc" -eq 3
rc=0
"$bin" physics "$e/rlc.physics" "$e/physics" || rc=$?
test "$rc" -eq 3
python -I -B - "$e" <<'PY'
import csv, json, math, sys
from pathlib import Path
for kind, current in (("graph", "I_A"), ("physics", "IL_A")):
    d = Path(sys.argv[1]) / kind
    assert json.loads((d / "result.json").read_text())["status"] == "unchecked"
    with (d / "waveforms.csv").open(newline="") as source:
        rows = list(csv.DictReader(source))
    assert len(rows) == 3001
    w = math.sqrt(960000.0)
    for i, row in enumerate(rows):
        t = i * 1e-5
        assert abs(float(row["time_s"])-t) <= 2e-14
        decay = math.exp(-200*t)
        v = 5*(1-decay*(math.cos(w*t)+200*math.sin(w*t)/w))
        a = 500*decay*math.sin(w*t)/w
        assert abs(float(row["Vc_V"])-v) <= 1e-8
        assert abs(float(row[current])-a) <= 1e-9
    print(kind, "PASS", len(rows))
PY
```

要求出现两行 PASS。新增比较仅核电流与电压。接受 G 前还须独立审计 `audit.csv` 内 KCL、源功与热量。复跑历史离散混合试验须提供会拒绝对应新绑定的可信早期二进制及未用输出路径。选基线前阅读 [check_hybrid_multirate.py](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/check_hybrid_multirate.py) 与 [check_branch_readings.py](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/check_branch_readings.py)。同一当前执行文件用两次会使拒绝对照失效。

```sh
set -eu
python -I -B validation/check_hybrid_multirate.py "$NEW_CLI" "$PRE_V12_CLI" "$NEW_OUT12"
python -I -B validation/check_branch_readings.py "$NEW_CLI" "$PRE_V13_CLI" "$NEW_OUT13"
```

**仅限获授权参考实验室。** 在另一份全新检出目录，按指定相对目录导出三个[旧版脚本](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/PARITY.md)。再在获授权外部主机使用既有的 [matlab_reference.m](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/matlab_reference.m)。九个变量须形状一致且 `abs(error) ≤ 1e−11 + 1e−10·abs(reference)`。归档版本、输出及异常。此处不能证明语言、警告、工作区或性能等价。最终用户分发包不依赖该实验室。

```sh
set -eu
mkdir out
for case_name in fit solve signal
do
  ./target/release/ruat calc "examples/$case_name.m" "out/$case_name"
done
matlab -batch "addpath('validation'); matlab_reference"
```

**本次文档核验。** 第 10.6 节只读统计已用公开的两份 JSONL 核验，各自复现历史裁决，缺行副本均被拒绝。第 10.7 节电压与电流对照用两份符合指定列名的内存解析 CSV 夹具测试。两份各 3,001 行均通过，第 2017 号样本改动 1 mV 后失败。该项仅验证比较器。CLI 和外部实验室命令留给后续获授权运行。

## 11. 研发监管与代理协议

### 11.1 权限与隔离

| 角色 | 职责 | 边界 |
|---|---|---|
| 协调审查人（小昱） | 负责优先级，按当前主线核对，批准具体范围、权利、成本和验收计划。分配独立工作树并安排集成顺序。决定接受、缩小、暂缓或退回。 | 规划不自动授权功能开发、对外上传、访问本地私人电脑、支出、合并或发布。各按实际授权执行。 |
| 执行代理 E | 复现固定基线，隔离变更，实施一个可逆切片和测试，更新文档与测量收据，报告全部尝试。 | 不得自批、修改冻结参考或阈值、查看留出标签、扩大权限或发布。 |
| 独立验证代理 V | 实施前独立编写或审查参考、留出变体、拒绝对照与误差模型。提交后干净重建、走用户入口、质疑假设，签署有范围结论。 | 独立工作树、构建目录、必要时独立缓存及证据目标。不修产品、不用候选生成金样、不共享可写期望值。 |
| 集成与发布负责人 | 核具体源码树、独立裁决、声明、包清单、升级恢复与目标矩阵，再取得发布授权。 | 作业通过不代表可发布。不得重打标签或替换 RC。 |

角色可自动化。记录实际获准提供方、指定模型与推理档位，能获得回执时留存。指定模型与额度是约束。不可用时停止该分工并指出缺失能力，不能从文字推定运行身份。仅用公开或明确授权输入。公开日志不得含私有源码、模型、授权标识、主机名、令牌或用户路径。

### 11.2 派工与收据表单

每个独立可逆变更复制一张卡。待定字段须在依赖它的运行前解决。批准的计划、夹具清单、执行脚本与独立参考分别计算摘要。改变输入或阈值必须新建尝试。代码审查、控制台输出、证据与能力台账共用 ID。

| 字段 | 示例任务卡，待审尚未分派 |
|---|---|
| 任务 / 负责人 / 修订 | NV-A01-01 · E 与 V 待定 · 小昱审查 · 基线 fa0c0aa0379f1237b763de01a59b91e15df46ea6 须复核 · 未授权目标分支 |
| 范围 / 禁区 | A01、F1、用例 A。在显式实验边界验证写时复制。保持默认特性、旧数据和计划 v4 收据。不增运行时依赖、不改默认或发布。 |
| 输入与允许路径 | 拟限 `src/value_foundation.rs`、`src/value_views.rs`、隔离集成测试和进度文档。运行时接口变化另审。只用公开自生成数组。 |
| 前置 | 实施前冻结所有权决策记录、拟议特性入口、内存范围和确切错误码。记录编译器与目标、主机策略、权利、CPU/线程、时间和存储额度。 |
| 流程 / 退出 | 前后执行 10.2–10.3。经约定入口加 A 与留出重叠用例。要求位值相同、别名保留、复制计数符合、少一字节拒绝。仅测试辅助函数通过不予晋级。 |
| 回滚 | 关闭实验入口并恢复此前隔离构建。重开保存的输入、复跑 10.2，确认数据和旧行为不变。保存失败和恢复收据。 |

**E 交接。** 附任务与尝试号、基线和候选树及已生成提交、补丁清单与理由、特性和锁文件差异、精确构建和命令、平台版本、输入/可执行文件/输出摘要、含退出码原始日志、资源轨迹、已知限制、未跑检查及回滚演练。失败与成功尝试全列。为 V 预留新的空证据目标。不得预填未来提交哈希。

**V 裁决。** 失败也须回填下表。独立参考不得引用产品内核。记录共享算法来源，关键结果用第二种方法。区分独立重建二进制和提交计时的候选。在实际计时文件上先跑参考，计时后复核摘要。精确复现有差异时保留两个摘要并说明比较对象。

| 必填字段 | 证据要求 |
|---|---|
| 身份 | 任务、尝试、角色、环境、工作树干净证明、源码/脚本/参考/夹具/程序摘要、命令、时间、权利与保存位置。 |
| 正确性 | 用例 × 平台 × 配置 × 方向。期望与实际、最差位置与单位、残差、负例、回滚、独立来源及未解释差异。 |
| 性能与风险 | 原始试验号、统计量、不确定度、内存峰值、失败与取消成本、许可和安全变化、未声明回退及排除格。 |
| 处置 | GO 仅限列明格，HOLD 表示证据不足，NO-GO 表示验收失效。含原因、负责人、下一最小试验与失效条件。 |

### 11.3 失败、回滚与版本

1. 冻结失败源码树、原始输出和上次接受状态。标记受影响行与下游依赖。超时、执行环境缺失、工件过期或权利不明记 HOLD。数值失配、静默损失、绕过、意外联网、损坏或违反发布预算记该契约 NO-GO。隔离敏感证据，仅披露脱敏复现。
2. 同清单在最后良好版和候选复现，分层定位。错误参考须由独立方修正、升版并双边重跑。重试偶过在解释前仍待定。范围改变不能继承旧裁决。主机断连后先查现有收据与目标摘要再重试。
3. 合并前暂扣候选或在隔离构建停用特性。已授权集成后，用受审反向提交或恢复上一签名包。禁止重置共享历史或强推。格式不兼容时恢复迁移前副本。核启动、原文件摘要、重开、已验用例和无孤儿进程。重开可能失效的依赖行。
4. 授权研发后按 [AGENTS.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/AGENTS.md) 与 [CONTINUE.md](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/docs/CONTINUE.md) 核工作区、分支、近期历史与实际远端头，保留无关修改，启用独立分支与工作树。变更小而可单独撤回。测试、理由、相关 README、契约和进度随变更提交。运行 Git 工作区和暂存区两类空白检查，审暂存路径，排除本地产物和凭据。本稿不授权提交、推送、合并、打标签或分发。
5. 公开 API、语言方言、数值配置、工程格式、插件 ABI、参考包和产品分别版本化。补丁须遵守声明语义，兼容可选新增用次版本。稳定契约破坏性变化须明确迁移和主版本边界。工件变化发布新预发行标识。固定清单、校验和、工具链与声明。逐目标重验实际合并树、安装包和回滚。旧版不可变，获准推送后另核远端回执。

## 12. 滚动交付与待审决策

### 12.1 依赖门禁与交付物

沿用架构门禁 P0–P4 作为依赖阶段。F5 清点、F6 测量、平台原型、来源权利与外部夹具准备从 P0 开始。各族前置通过后独立晋级，后续阶段须守住此前验收。RC 版本号不能推进门禁。

| 阶段 · 优先级 | 进入及交付 | 强制退出与停止条件 |
|---|---|---|
| P0 · 立即 · F1/F2 切片 | 分别固定主线与不可变 RC。交付差距台账、原有公开基线、值和 IR 决策、仅测试与可达清单、独立 A/B 向量、重放和失败轨迹。R7 提供稠密起点。 | 同一有界原生路径证明列优先类型值、稀疏构造与应用、源位置/IR 验证、计划复用和原子拒绝；A01 首个二维 F64 切片不等于 A 的完整 N 维功能，A02 须通过一份计划及两组输入的显式用户入口复跑。私有证明另标。不改默认。只有辅助函数可达则暂缓。 |
| P1 · 后续 · F1/F2/F3 | P0 契约通过。交付公开实验 N 维/COW、类型输入桥、控制流、函数、调用帧、取消和 CPU 后端接口。提供含工作区、稠密与稀疏求解及报告的可搬移示范工程。 | A/B 目标行、C 中有界原生函数/循环、重绑与取消子行，以及 D 之前的已知解线性回归；完整 C 的闭包、类、调试器及未修改 .m 兼容行分批验收，不因 P1 通过而自动晋级。两会话重绑、取消和重开，核实际复制字节与峰值内存。旧快照和 `calc` 保持可用。状态泄漏或隐式转换即停止。 |
| P2 · F3/F6 | P1 数值契约完成。交付可复用分解、稀疏直接/迭代选择、通用 FFT、合格可选后端、精度规格、版本化主机预算与规模台账。 | D/E、极端尺度、秩与条件、多右端和内存阶梯。仅对过关任务授权高性能后端。未支持目标保留参考通路。 |
| P3 · F4 与 F3 | P1 期间开始残差接口评审，晋级需 P2 求解证据。交付元件注册、结构检查、一致初值、稀疏 MNA/DAE、混合时间、层级控制器、控制到物理工程及恢复。 | F–H、既有 v12/v13 与 RLC 回归、外部独立参考、完整事件与守恒轨迹、负例及编辑导出重开。对照模型不一致时暂缓该域。 |
| P4 · 按产品 F5/F6 | 依赖相应 P1–P3 切片。交付分版本 .m 兼容、模型与文件导入导出、调试和应用工具、三端原生桌面、独立离线包、SDK、工具箱与部署通路。 | 各声明环境通过 C 目标版行及 J–L。须有真实输入、未见真实工程及升级回滚。缺系统、许可、板卡或服务不能替代验收。 |
| 持续收口 · F1–F6 | 按参考版本展开 D01–D18。交付缺口报告、迁移手册、纵向性能与兼容证据、支持策略和可复现归档。 | 限定替代声明要求相同范围内所有必选行 V 且工程全程可重复。任一必要依赖未决即不得宣称完整。上游或用户工作负载变化时重开。 |

### 12.2 审查后的首批任务

| 次序 | 依赖与候选交付 | 独立质询 |
|---|---|---|
| NV-00 | 无功能变更。有记录时补源码、CI、计时二进制映射。冻结旧版、R7、MAT 与混合验收清单。不可恢复缺口如实登记。 | 按 10.6 复算原始汇总，核作业 SHA 和构建步骤，故意缺项须失败。历史 R5/R7 字节已找回并绑定独立正确性记录；缺失的完整构建来源与 CPU 细节仍阻塞可重建历史计时复跑。 |
| NV-A01-01 | NV-00 范围冻结后，按 11.2 卡约定最小显式可观测值操作。 | 核 COW、有符号步长、复制字节和旧结果不变。禁止放宽旧预算换通过。 |
| NV-A01-02 | 1～8 维原生 F64 值与受检步幅视图贯穿共享类型化编译器、VM 与混合调度器（Linux 有界实现 V，见[验收](NV-A01-02-ARRAY-MIXED.md#中文说明)）。 | 要求真实零拷贝仿射视图、显式物化、所有者/槽位核算和原始数值对照；保留旧档位。更多 dtype、通用索引和统一混合原生 CSC 准入仍开放。 |
| NV-A02-01 | 描述符与重复规则确定后，将有界稀疏构造及应用接入同一受验原生计划，单独显式准入。 | 用 B 及同一计划两份输入的用户入口重放、留出零模式、错误指针和打断重放。核无稠密分配与精确回滚。 |
| NV-A02-02 | 在已受验数值路径中接入规范 CSC 不可变一等值（Linux 范围 V，见 [验收](NV-A02-02-MIXED-CSC.md#中文说明)）。 | 同一混合调度器、真实所有者、原生 SpMV、独立数值及资源审计；混合构造和持久化仍未完成。 |
| NV-A03-01 | A01/A02 后，在另批契约下加入 HIR 绑定、一个有界函数、循环和索引更新、主机取消与工程持久化。 | 同计划换输入，改变捕获值，嵌套调用内失败，比较作用域与干净重开。 |
| NV-A04-01a | 原生数组引入不透明可复用普通有限 F64 LU 因子资源（Linux 有界实现 V，[验收](NV-A04-01-LU.md#中文说明)）。 | 主元步骤历史、一次分解多个右端求解、仿射直接获取、真实容量及别名、确定性拒绝与独立数值验证。性能、QR 与稀疏分解独立门禁。 |
| NV-REF / NV-DEP | 与 NV-00 并行。取得合规夹具描述，清点参考版和可选依赖具体版本。预登记 D、E、G 与 J。设计适配接口但不开启。 | 核数据权利、衍生声明、真实生成方证据链与独立性。未经明确决策记录不纳入依赖。 |

**评审节奏。** 每次交接比较实际范围、未解决风险、过期结论、预算偏差和依赖阻塞。近期队列仅含入口冻结项，下一队列保留依赖工作，探索队列评估替代后端与新增产品。正确性、静默损失、关键路径不支持及能解除多项依赖的工作优先于提速。实施前落实独立验证者。决策归档备选、异议、理由、负责人和复核条件。验收迟到则推迟晋级，其他独立取证可继续。

**发布声明模板。** “针对[对照产品与更新号]的[指定输入类别]，在[系统/架构]上，[工件摘要]按[精度及资源契约]完成[操作]。独立[参考]满足[冻结阈值]。仍有[已知损失、拒绝模式与未验依赖]。” 只有该项通过第 8 节时才附速度比较。版本号、测试数量、目录大小或孤立基准都不能替代此声明。

外部架构参考：[SciRS2 v0.6.7 架构借鉴与独立验收建议](REFERENCE-SCIRS2-v0.6.7.md)。非依赖引入或性能承诺。


A04-04c2：[共用普通 LU 一范数条件估计算法](NV-A04-04C2-LU-CONDITION.md#中文说明)，与旧 SPD 共用估计流程、真实转置逆、单工作向量，明确启发式而非证书。
后续 [规范 CSC/符号/数值/多 RHS/主元 MNA 研究](REFERENCE-SPARSE-DIRECT.md#中文说明)，参考 faer、SciRS2/OxiBLAS 和 SuiteSparse，不直接引入依赖。

NV-A04-SPARSE-01a：[统一 CSC 稀疏符号分析](NV-A04-SPARSE-01A-SYMBOLIC.md#中文说明) 已在独立优化验证中完成 10 万阶对角结构，下一步数值 LLᵀ，不等于已完成数值分解。

NV-A04-SPARSE-01b：[统一数值稀疏 LLᵀ](NV-A04-SPARSE-01B-LLT.md#中文说明) 在真实十万阶对角因子上独立验证，严格原始结构重绑定及显式资源门禁；下一阶段可复用多 RHS 求解。
