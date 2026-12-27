<p align="center">
  <img src="docs/assets/numveris-banner.svg" alt="Numveris 数理求真：Rust 内核、离线科学计算与工程仿真" width="100%">
</p>

<h1 align="center">Numveris 数理求真 <sub>· 原 RUAT</sub></h1>

<p align="center">
  <strong>开源、离线的科学计算与工程仿真平台。</strong><br>
  Rust 数值内核、可复现的工程工作区，面向独立的 MATLAB 类工程计算环境长期研发。
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> ·
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1">下载 RC</a> ·
  <a href="docs/demo/README.md">演示</a> ·
  <a href="docs/ROADMAP.md">研发路线图</a> ·
  <a href="LICENSE">MIT 许可证</a>
</p>

> **当前发布候选版：v1.0.0-rc.1。** Numveris（数理求真）为新项目名称，仓库名与可执行程序 `ruat` 保持不变。公开 RC 不是稳定正式版，也不等同于持续更新的 `main` 开发源码。后续开发功能不会自动进入已经分发的 RC 下载包。

## 为什么开发 Numveris？

工程计算应当能够编辑、核验、复现和交付，不应依赖在线服务。Numveris 是自主研发的科学计算项目，将数值脚本、控制与物理模型、工程数据、绘图和验证整合进一个工程工作流。

长期目标是建设新一代 Rust 科学计算平台，为 MATLAB、Simulink 和 Simscape 的工程任务提供可信的开源替代路径，追求更现代的架构、更强的工程能力以及经等价任务实测证明的更高效率。我们依靠独立数值证据逐步打通工程场景，不依赖专有运行时。详见[架构验收门槛](docs/ARCHITECTURE-GATES.md)。能识别某种文件、增加一个函数名称或发布一个版本，并不代表已经完成替代。

- **离线优先：** 已支持的工作流不依赖账号、服务器或云端运行时，计算、工程数据与结果保留在本地。
- **Rust 数值内核：** 原生计算与 WebAssembly 共用核心；当前核心无外部 Cargo 依赖，禁止 unsafe Rust。
- **证据优先：** 明确模型适用范围、数值诊断、原始输出、参考检查和可复现构建记录。
- **重视工程数据：** 参数修订、单位、来源、审核与结果导出，支持可追溯的计算流程。

## 程序实际演示

以下是**已公开 v0.8.0 离线浏览器工作台的历史实拍截图**，用于展示已有工作流。它们不是效果图、原生 Windows 截图或新 RC 界面截图。

| RC 充电电路 · 时域仿真 | RC 低通滤波 · 幅频响应 |
| :---: | :---: |
| [![公开 v0.8.0 浏览器工作台运行 RC 仿真，501 个样点](docs/demo/assets/workbench.jpg)](docs/demo/assets/workbench.jpg) | [![公开 v0.8.0 浏览器工作台计算 RC 幅频响应，101 个样点](docs/demo/assets/rc-frequency.jpg)](docs/demo/assets/rc-frequency.jpg) |
| 501 个样点，5 ms，电容末电压约 4.96631 V。 | 101 个频率样点，复数传递函数及幅频曲线。 |

**[离线运行历史演示](docs/demo/README.md)**，或[下载其单文件 HTML](docs/demo/RUAT.html?raw=1) 后本地打开。[截图来源](docs/demo/PROVENANCE.md)记录对应的公开源码和演示文件。更新版本请从 Releases 获取 RC 发行包。

## 项目覆盖的能力

| 领域 | 当前已实现范围（以链接中的契约为准） |
| --- | --- |
| 数值工作区 | 有限实数与复数矩阵、索引、算术、线性方程求解、QR 最小二乘、部分初等函数、脚本求值与事务式工作区。 [工作区](docs/WORKSPACE.md) |
| 信号与数据分析 | 已支持的统计、时间序列/CSV 分析、插值、波形导出和频率响应；RC 之后的开发源码加入限定的认证 FFT/IFFT 及方向归约。 [后续开发](docs/POST_RC_DEVELOPMENT.md) |
| 控制与信号图 | 已支持的状态空间/控制计算、带类型与校验的信号流图，以及有界图调度及原生画布。 [信号图](docs/GRAPH.md) · [原生画布](docs/NATIVE-CANVAS.md) |
| 物理电路 | RLC、电源、部分受控与非线性器件，基于显式方程及受约束的 MNA/DAE 路径组织物理建模工作流。稀疏路径为实验性实现，支持场景有明确边界。 [格式规范](docs/FORMAT.md) · [稀疏 MNA 研发](docs/PHYSICS-SPARSE-FULL-MNA-P0.md) |
| 工程与数据 | 参数目录及修订、单位、来源与审核记录、自包含工程、检查和机器可读结果。 [工程](docs/PROJECT.md) · [底层设计](docs/FOUNDATION.md) |
| 文件交换 | 原生 MAT4、有限 MAT5/MDL/PRJ 操作，以及针对指定 MATLAB 相关格式的独立可选适配器。文件交换有范围和格式限制，并非通用工程执行。 [文件交换](exchange/README.md) |
| 使用界面 | 原生命令行、Windows Compact 工作台、嵌入 Rust/WASM 的离线 HTML；在已支持路径中绘图、检查结果。 [Windows 打包](docs/PORTABLE-WINDOWS.md) |

## 新一代实验运行时（开发源码）

新的 Rust 编译/执行链已将列优先共享稠密数据、受检视图和普通 F64 矩阵后端接通。此命令必须显式启用，不替换原有 `calc` 或公开 RC 发行包。

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
./target/release/ruat runtime-experimental --profile ordinary-f64-v1 examples/runtime_ordinary.rscript --result P
```

合成算例返回带类型、形状与原始 binary64 位值的列优先结果，以及限定范围的计算收据。[实验运行时说明](docs/runtime-foundation-experimental.md) · [独立 CLI 验收](validation/runtime-foundation-experimental.py)。这是有限原生语法的预览，不代表任意 MATLAB 脚本兼容、速度优势或稳定 API。

[原生执行计划架构与实际性能记录](docs/RUNTIME-NATIVE-PLAN.md)（固定合成算例的新旧版本对拍，不是 MATLAB 性能对拍）。

**2026-12-27 主线核验（固定 `fa0c0aa`）：** Linux 默认门禁 699 通过、0 失败、2 忽略，49/49 理想数值验收，Windows/Linux 8 项 CI 作业均通过。[独立验收与历史计时字节绑定](docs/NUMVERIS-NV00-EVIDENCE.zh-CN.md)。此核验不是 RC 重新发布、完整语言兼容或性能超越声明。

## 技术架构

![Numveris 架构概念示意：原生命令行、Windows 工作台和离线 WASM，Rust 数值内核、工程数据、结果和独立限定交换](docs/assets/numveris-architecture.svg)

计算核心与使用界面解耦，模型与工作区格式有明确的契约、资源限制和诊断，可选文件交换适配器保持隔离。上图是架构概览，并不代表所有子系统或平台功能已达到完整对等。

## 快速开始

### 1. 获取便携发行包

打开 **[GitHub Releases 的 v1.0.0-rc.1](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1)**。选择适合自己系统的发行包，对照提供的 SHA-256 校验和验证文件，解压并阅读随包说明。

| 发行包 | 启动方式 |
| --- | --- |
| Windows x64 Compact | 打开 `RUAT.Workbench.exe`，或使用随附原生命令行。 |
| Linux x86-64 GNU Compact | 使用 `ruat` 原生命令行，或打开随包离线页面。 |
| Linux x86-64 GNU Speed | 使用另一套优化配置构建的原生命令行，共用 Compact 离线页面。Speed 是配置名，并非与 MATLAB 的实测速度结论。 |

### 2. 从源码构建

安装支持 Rust edition 2024 的工具链，在仓库根目录执行：

```sh
cargo build --locked --offline --release --bin ruat
cargo test --locked --offline
```

若要构建单文件离线工作台，首次安装 WASM 目标可能需要联网下载，随后执行：

```sh
rustup target add wasm32-unknown-unknown
cargo run --locked --offline --example offline
```

打开 `target/RUAT.html`，构建后的文件可以离线使用。

### 3. 复算两个工程示例

```sh
# 复数 RC 频率响应及工作区变量
./target/release/ruat calc examples/frequency.m

# 运行自包含 RC 工程及工程检查
./target/release/ruat project projects/filter.ruat
```

Windows 原生命令行为 `target\release\ruat.exe`。也可参照[公开 RLC 电路演示](docs/demo/README.md#2-复算串联-rlc)。

仓库同时提供[示例](examples/)、[工程](projects/)、[格式文档](docs/FORMAT.md)和[验证用例](validation/)。

## 如何检验项目的能力？

| 证据范围 | 结果 |
| --- | --- |
| **公开 RC：Linux x86-64** | 默认 623 项通过、0 失败、2 忽略；49/49 独立数值验收。独立可选 MAT5 配置 627/0/2。原同机搬移调用通过，22 项固定 Node/WASM 检查通过。 |
| **公开 RC：Windows x64** | 原 12 套原生便携测试通过；同一主机两次独立冷构建及 ZIP 组装逐字节一致。实际 5 V RC 工作流显示 501 个样点、5 ms 末值约 4.96631 V；工作台点值检查通过，固定参考未核验。 |
| **RC 后 main（2026-12-26）** | 已核验源码节点 [`833ce37`](https://github.com/yuchenmax88-wq/rust-matlab/commit/833ce376e4fa6edceb5907c3e425c7581f369a9a)：Linux 全量质量门禁 662 项通过、0 失败、2 忽略；49/49 独立验收；六项 Windows/Linux CI 通过。真实嵌入 WASM/Node 对照包括 17 组 FFT、8,074 个逐位分量与 7 个拒绝样例。 |

[发行证据](docs/RELEASE-1.0.0-rc.1.md) · [验收准则](docs/ACCEPTANCE.md) · [研发进度](docs/PROGRESS.md) · [RC 后开发](docs/POST_RC_DEVELOPMENT.md)

具备所需工具和 WASM 目标后，可运行完整质量门禁：

```sh
cargo run --locked --offline --example quality -- --full --no-bench
```

### 哪些能力仍未实现或未验证？

- 原生脚本与文件交换属于明确限定的子集，不支持任意 MATLAB 程序或通用 Simulink/Simscape 工程。
- 默认原生 MAT4 支持有限二维稠密 binary64 实/复数，默认原生 MAT5 仅支持未压缩有限实数 double。独立扩展 MAT5 和限定 MAT7/SLX/FIG/MLX 适配器不包含在 RC 下载包中。
- 矩阵、工作区、求解器与查看器的资源限制不同。千万行压力测试仍标记忽略，不将有限规模的通过结果宣传为无上限计算。
- 当前 RC 的真实浏览器验收、可分发的新版 Windows 界面截图、完整跨平台桌面功能及 MATLAB 同机性能对照尚未完成。
- 不宣称完整替代 MATLAB/Simulink/Simscape 或已经取得速度优势。

## 研发路线与贡献

项目将从已经验证的数值与工程底座继续推进通用求解器、丰富的原生语言与类型、可复用模块和物理模型、更广文件交换、跨平台界面与大规模实测性能。每个阶段以可复算的实际工程、独立数值参考和明确的验收门槛判定，而不是以增加函数或版本数量为目标。

- [架构底座与可测验收门槛](docs/ARCHITECTURE-GATES.md)
- [长期研发路线图](docs/ROADMAP.md)
- [完整替代目标与验收](docs/REPLACEMENT-ROADMAP.md)
- [总体架构、全功能域和研发监管门禁](docs/NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md)
- [MATLAB 能力覆盖清单](docs/MATLAB-COVERAGE.md)
- 如果发现问题，欢迎[提交 Issue](https://github.com/yuchenmax88-wq/rust-matlab/issues)，附最小复现工程、预期输出、系统及源码或发行版本。

## 许可证

采用 [MIT 许可证](LICENSE)，发行包包含适用的第三方通知。Numveris 为独立项目，与 MathWorks 无从属关系；MATLAB、Simulink 与 Simscape 仅作为文件交换和能力对照的参考。
