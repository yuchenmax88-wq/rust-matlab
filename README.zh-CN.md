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
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1">历史 RC</a> ·
  <a href="docs/demo/README.md">演示</a> ·
  <a href="docs/ROADMAP.md">研发路线图</a> ·
  <a href="docs/NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md">完整技术规划</a> ·
  <a href="LICENSE">MIT 许可证</a>
</p>

<p align="center">
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/quality.yml"><img src="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/quality.yml/badge.svg?branch=main" alt="Quality CI"></a>
  <a href="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/opt-in-quality.yml"><img src="https://github.com/yuchenmax88-wq/rust-matlab/actions/workflows/opt-in-quality.yml/badge.svg?branch=main" alt="Opt-in quality CI"></a>
</p>

> **研发目标重置：当前 main 为唯一研发目标。** 旧 RC 仅保留历史记录，不再维护、不再兼容。Numveris（数理求真）为暂定名，核心底层完整验收后再正式改名。仓库与可执行程序 `ruat` 不变。[当前统一内核决议](docs/NUMVERIS-SINGLE-ENGINE-DECISION.md#中文决议)

> **开发版脚本入口已迁移：** `ruat calc` 默认使用普通 F64 类型化运行时（schema 3，可选原生稀疏输入），不回退旧工作区。旧 calc 位置参数导出/CSV 及旧语言语法在此明确拒绝。详见[类型化计算](docs/TYPED-CALC.md#中文说明)和剩余迁移边界。

## 项目概览

Numveris 的目标是用 Rust 建设统一的离线科学计算与工程仿真平台，长期覆盖 MATLAB、Simulink 和 Simscape 的典型工程任务。当前正在建设新一代底层，不是正式替代版本。

| 方向 | 当前主线可复现的能力 |
| --- | --- |
| 数值计算 | 原生类型化脚本与 REPL、列主序多维数组、零复制视图、写时复制索引赋值、结构化控制流、用户函数。[运行示例](docs/TYPED-CALC.md#中文说明) |
| 可扩展数值内核 | 原生稀疏 CSC 运算、可复用分解、GMRES、显式普通 F64 与可选快速矩阵后端。已实测千万元素计算及文件往返；并非所有算法均达到此规模。[规模验证](docs/NV-RES-NATIVE-STREAM-GEMM.md) |
| 工程仿真 | 共用 MNA 残差、雅可比、求解器与物理审计；支持已验收的 RLC、受控源和二极管场景、BE/BDF2、自适应试步及驱动节点对齐。[可编辑电路及命令](docs/NV-NATIVE-PHYSICS-ADAPTIVE-FILE.md#中文说明) |
| 混合事件基础 | 可直接命令行运行的有限多段事件工程与统一有界Rust结果读取器，真实提交/候选/动作报告/成功交付分离；实际96未知量分块记录、此前十万文本行及十万连通节点真实事件接续。[运行事件工程](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md#简体中文) · [结果读取](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-RECORDED.md#简体中文) |
| 工作台与数据 | 真实离线波形查看器、工程记录与单位、来源、审核信息；独立文件转换边界。新内核与全部桌面工作流仍在集成。[查看器](docs/NV-NATIVE-PHYSICS-VIEWER.md#中文说明) |

**快速体验当前开发源码：**

```sh
cargo build --locked --offline --release --bin ruat
./target/release/ruat calc examples/typed-calc.rscript --result Y
```

[运行原生自适应电路](docs/NV-NATIVE-PHYSICS-ADAPTIVE-FILE.md#中文说明) · [运行可编辑事件工程](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md#简体中文) · [读取事件结果](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-RECORDED.md#简体中文) · [查看事件波形](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-VIEWER.md#简体中文) · [完整技术路线](docs/NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md) · [研发日志](docs/PROGRESS.md) · [实时 CI](https://github.com/yuchenmax88-wq/rust-matlab/actions)

规模由真实资源准入与可配置预算约束，目标是逐步消除固定元素数上限；目前仍有算法、载体、平台限制。性能必须按同机、同任务、同精度对拍确认，不宣称已经全面领先 MATLAB。

## 真实离线波形查看器

<p align="center">
  <img src="docs/assets/native-physics-viewer-rc-voltage.png" alt="真实离线浏览器RC电压波形" width="48%">
  <img src="docs/assets/native-physics-viewer-extrema.png" alt="真实离线浏览器采样极值" width="48%">
</p>

公开合成数据的真实浏览器截图。[运行与资源验收、已知边界](docs/NV-NATIVE-PHYSICS-VIEWER.md#中文说明) · [真实CI运行](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52867750915)。

<p align="center">
  <img src="docs/assets/native-physics-viewer-refined-repair.png" alt="真实 Chromium schema3 修正摘要和电压波形" width="48%">
  <img src="docs/assets/native-physics-viewer-refined-current.png" alt="真实 Chromium 选定电流极值与修正摘要" width="48%">
</p>

[真实离线 Chromium 验收](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52890074757) 通过；同一求解器的合成记录数据截图，零外部网络请求、零页面错误。
 
### Schema5混合事件记录

<p align="center">
  <img src="docs/assets/native-event-plan-ordinal.png" alt="真实离线界面：已提交、候选及Event按记录序号独立显示" width="48%">
  <img src="docs/assets/native-event-plan-decimated.png" alt="24次事件73个状态组真实记录，实际保留11个采样点" width="48%">
</p>

真实 Chromium 159.0.8154.112，[离线浏览器专项CI通过](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53047426219)：16项独立坐标/点数预算场景及独立真实文件/资源测试，零外部网络请求、零页面错误。[更多真实截图与复现方法](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-VIEWER.md#简体中文)。


### Schema6定时事件记录

<p align="center">
  <img src="docs/assets/native-timed-plan-time.png" alt="真实定时事件前后电压，同一实际时刻" width="48%">
  <img src="docs/assets/native-timed-plan-decimated.png" alt="真实49状态24事件记录，有界保留实际极值和事件前态见证" width="48%">
</p>

真实离线 Chromium 159.0.8154.112，[18项浏览器场景通过](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53081096327)，零外部请求、零页面错误。[查看器、截图和复现证据](docs/NV-NATIVE-MNA-TIMED-PLAN-VIEWER.md#简体中文)。

### Schema7开关定时计划真实记录

<p align="center">
  <img src="docs/assets/native-open-timed-plan-time.png" alt="真实schema7开关波形物理时间轴" width="48%">
  <img src="docs/assets/native-open-timed-plan-decimated.png" alt="真实schema7抽样波形及事件前态结构证据" width="48%">
</p>

真实离线 Chromium 159.0.8154.58：[21项浏览器验收通过](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53160500465/job/164619748233)，零外部请求、零页面错误。[查看器与证据](docs/NV-NATIVE-MNA-OPEN-TIMED-PLAN-VIEWER.md#简体中文)。

### Schema-8 通用求解记录

<p align="center">
  <img src="docs/assets/native-general-viewer-long-ordinal.png" alt="真实49状态24事件的离线波形与事件前证明" width="48%">
  <img src="docs/assets/native-general-viewer-fill-limit.png" alt="真实稀疏填充受限诊断" width="48%">
</p>

真实 Google Chrome 159.0.8154.112：[GitHub 浏览器验收](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53219405817) 12 项完整浏览器场景和 8 项截断/异常场景通过，旧/新格式切换与真实分块取消通过，零外部请求和页面错误。 [更多截图、使用方法与证据](docs/NV-NATIVE-GENERAL-TIMED-PLAN-VIEWER.md#简体中文)。

## 最新研发状态（2027-01-02）

| 事项 | 已核验的情况 |
| --- | --- |
| 历史预发行（不维护） | [v1.0.0-rc.1](https://github.com/yuchenmax88-wq/rust-matlab/releases/tag/v1.0.0-rc.1)，仅历史预发行，不维护、不作为兼容目标。 |
| 最新完整远端CI检查点 | [N7d3a 55c72f0](https://github.com/yuchenmax88-wq/rust-matlab/commit/55c72f028f6385e4bcdb6381c829a2fa8be36c15)：[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53285822542) 8/8、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53285822561) 30/30全部通过（Windows/Linux）。 |
| 最近标准CI检查点 | [N7d3b 3c34657](https://github.com/yuchenmax88-wq/rust-matlab/commit/3c346571955667e5f31f8d203d029f69f55acdec)：[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180416) 8/8，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53292180385) 27/30，3个Windows任务超时未计通过。本轮只定向调整相应任务时限，不删除测试。 |
| **主计算引擎原生CSC与稀疏SpMV（N7a1）** | 实际100,003阶/300,007非零，及100,003×100,001稀疏矩阵；48/48真实CLI，1,908/1,946项零失败。[命令及证据](docs/NV-NATIVE-CALC-CSC.md#简体中文) |
| **主计算引擎可复用稀疏LU（N7a2）** | 十万阶、249,999非零、49,999实际填充，一次认证分解，两次独立求解，54/54真实CLI。 [命令与证据](docs/NV-NATIVE-CALC-CSC-LU.md#简体中文) |
| **主计算引擎原生稠密LU（N7b1）** | 512/1024阶真实全量稠密分解复用，两次多列右端求解，40/40真实CLI。 [命令与证据](docs/NV-NATIVE-CALC-DENSE-LU.md#简体中文) |
| **主计算引擎原生SPD Cholesky（N7c1）** | 512/1024阶真实全量正定稠密矩阵，一次压缩分解、两次多列右端求解，50/50真实CLI。 [命令与证据](docs/NV-NATIVE-CALC-DENSE-CHOL.md#简体中文) |
| **主计算引擎原生列主元QR最小二乘（N7d1）** | 真实10万×3全量非零矩阵，两组独立多列右端，解与残差原子提交及零复制投影，66/66真实CLI。[命令与证据](docs/NV-NATIVE-CALC-DENSE-QR.md#简体中文) |
| **主计算引擎秩感知基本最小二乘（N7d2）** | 真实10万×3秩2相关矩阵，两组独立多列右端，54/54真实CLI。已选列基本解，不是最小范数。[命令与证据](docs/NV-NATIVE-CALC-DENSE-QR-RANKED.md#简体中文) |
| **可复用最小范数COD底层（N7d3a）** | 真实直接接口、虚拟上梯形转置和共享第二次QR；真实10万×3秩2验证。2,015/2,051项零失败；直接底层。[接口与证据](docs/NV-NATIVE-DENSE-QR-COD.md#简体中文) |
| **主计算引擎可复用最小范数COD（N7d3b）** | 真实脚本、10万×3秩2与两组多列右端，79/79实际CLI，2,027/2,063项零失败。[命令与证据](docs/NV-NATIVE-CALC-DENSE-QR-COD.md#简体中文) |
| **矩形欠定最小范数底层（N7d4a）** | 真实直接API，3×10万全存储秩2、两组右端，40万输出逐位核验，2,050/2,086项零失败。[接口与证据](docs/NV-NATIVE-DENSE-QR-RECT.md#简体中文) |
| **主计算引擎矩形欠定最小范数（N7d4b）** | 同一原生脚本入口，真实3×10万秩2、两组多列右端，400,004个输出值逐位核验，74/74实际CLI、2,060/2,096项零失败。[命令与证据](docs/NV-NATIVE-CALC-DENSE-QR-RECT-COD.md#简体中文) |
| **统一原生复数值（N7e0）** | 两真实数值平面，构造与投影不复制数值，六份大规模实际流808,036字逐位核验；95/95真实CLI、2,072/2,108项零失败。[命令与证据](docs/NV-NATIVE-CALC-COMPLEX.md#简体中文) |
| **原生复数文件原子往返（N7e1）** | 真实双平面原子导入输出，八份大规模流1,212,054字逐位核验；114/114实际CLI、2,090/2,126项零失败。[命令与证据](docs/NV-NATIVE-CALC-COMPLEX-INGRESS.md#简体中文) |
| **可扩展普通FFT/IFFT（N7e2）** | 直接原生实数/复数向量、资源预算准入、131,072点完整变换；独立182/182真实CLI、12/12 SciPy全频对照，2,111/2,147项回归零失败。[命令与证据](docs/NV-NATIVE-CALC-FFT.md#简体中文) |
| **通用自适应Text7工程文件与CLI（N6b3）** | 真实可编辑SI模型、100,001未知量、500,005观测、15,667帧、28/28实际CLI；1,898/1,936项零失败。[命令与证据](docs/NV-NATIVE-PHYSICS-GENERAL-ADAPTIVE-FILE.md#简体中文) |
| **通用自动步长控制器（N6b2）** | 真实100,001未知量完整轨迹：一次拒绝、两次接受、九次求解至Finished；1,886/1,924项零失败。[接口及证据](docs/NV-NATIVE-MNA-GENERAL-ADAPTIVE-CONTROLLER.md#简体中文) |
| **通用自适应BE试算（N6b1）** | 共用真实通用稀疏LU/BE，100,001未知量、299,997器件、三次真实求解，1,874/1,912项零失败。Host API，控制器/CLI下一步。[接口及证据](docs/NV-NATIVE-MNA-GENERAL-ADAPTIVE-BE.md#简体中文) |
| **通用schema8预览与离线界面（N6a7d）** | 真实49状态/24事件、45项WASM对照、77个类型化诊断字段，1,860/1,898项零失败；真实Chromium通过。[预览及证据](docs/NV-NATIVE-GENERAL-TIMED-PLAN-VIEWER.md#简体中文) |
| **通用schema8增量解码器（N6a7c）** | 单一有界读取器、真实40万观测三个选定索引、原子证明/失败，1,853/1,891项零失败。[接口及证据](docs/NV-NATIVE-GENERAL-TIMED-PLAN-RECORDED.md#简体中文) |
| **通用Text6 schema8命令行（N6a7b）** | 真实LU证明与类型化诊断、40万观测12,514帧，两套独立十万规模，1,842/1,880项零失败。[命令及证据](docs/NV-NATIVE-TEXT-GENERAL-TIMED-OBSERVATION.md#简体中文) |
| **通用Text6定时工程文件（N6a7a）** | 可编辑SI文件接入同一通用内核，显式线性策略，独立两套真实十万未知量验证，1,827/1,865项零失败。[接口及证据](docs/NV-NATIVE-TEXT-GENERAL-TIMED-PLAN.md#简体中文) |
| **通用MNA自动定时Event名单（N6a6）** | 实际右程序自动查找、共享单一求解操作，真实十万未知量及独立10万借用名单行，1,812/1,850项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-TIMED-ROSTER.md#简体中文) |
| **通用MNA定时轨迹（N6a5）** | 实际v2调度、每次单一操作、同一通用LU、Event及BE/BDF2历史，真实十万未知量，1,799/1,837项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-TIMED-EVENT.md#简体中文) |
| **通用MNA同刻驱动Event（N6a4）** | 实际一次右侧采样，认证原始CSC及C/L连续性，真实十万未知量/449999器件，1,787/1,825项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-EVENT.md#简体中文) |
| **通用MNA动态驱动（N6a3）** | 实际一次V/I/G采样贯穿统一通用LU及终态物理验收，真实十万未知量/100001选定I/G，1,773/1,811项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-ACCEPTANCE.md#简体中文) |
| **统一通用MNA接受（N6a2）** | 同一Initial/BE/BDF2控制器中复用原始CSC LU修正、终态满秩与严格物理验收；真实十万未知量35万器件，1,758/1,796项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-GENERAL-ACCEPTANCE.md#简体中文) |
| **通用非对称稀疏LU（N6a1）** | 实际因子复用、精确/普通主元、原始CSC审计，真实连接十万未知量及双右端，1,745/1,783项本地测试零失败。[后端及证据](docs/NV-NATIVE-CSC-LU.md#简体中文) |
| **schema7开关定时计划离线查看器（N5b2g）** | 统一Rust解码、真实Event前态证明与抽样，40万真实观测，1,728/1,766项本地测试零失败。[查看器和证据](docs/NV-NATIVE-MNA-OPEN-TIMED-PLAN-VIEWER.md#简体中文) |
| **原生Text5开路CLI与schema7（N5b2f）** | 真实文本文件及带证明的流式输出，十万节点40万观测值，1,711/1,749项本地测试零失败。[可运行示例与证据](docs/NV-NATIVE-TEXT-OPEN-TIMED-PLAN.md#简体中文) |
| **原生驱动开路自动Event程序表（N5b2e）** | 自动真实右程序查找、统一定时MNA，真实十万节点，1,684/1,722项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-TIMED-ROSTER.md#简体中文) |
| **原生驱动开路定时Event（N5b2d）** | 统一真实定时轨迹、同刻切换及BE重启，真实十万节点，1,667/1,705项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-TIMED-EVENT.md#简体中文) |
| **原生驱动开路同刻Event（N5b2c）** | 一次真实右程序采样及共享MNA，电容电感连续、BE重启。真实十万器件Event，1,657/1,695项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-EVENT.md#简体中文) |
| **原生驱动开路接受（N5b2b）** | 统一开路MNA实际Initial/BE/BDF2，真实十万选定器件，1,649/1,687项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-ACCEPTANCE.md#简体中文) |
| **原生V3零电导驱动诊断（N5b2a）** | 真实带类型正负零、精确/PWL采样与共享物理有效G0/G2，旧接受严格拒绝字面schema3。真实十万选定器件及1,638/1,676项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-OPEN-DRIVE.md#简体中文) |
| **原生真实开路统一接受（N5b1b2）** | 显式开路权限，实际初始足够及校正终态统一Initial/BE/BDF2，真实电压参考、终态CSC秩证明、严格物理审计、原子发表。真实十万连通节点完成接受，1,626/1,664项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-OPEN-ACCEPTANCE.md#简体中文) |
| **真实零电导及浮动参考诊断（N5b1b1）** | V3真实开路零电流/功率、不补假导纳，按真实方程模式判断电压依赖。92组独立参考、两项真实十万节点V规模，1,615/1,653项本地测试零失败。零电导接受状态仍明确拒绝待下一轮。[接口及证据](docs/NV-NATIVE-MNA-VOLTAGE-GAUGE.md#简体中文) |
| **通用原生稀疏CSC非奇异证书（N5b1a）** | 真实认证CSC的单例精确消元与严格有向弱链式对角占优；证明/真实奇异/不可证明明确区分。118组独立精确秩参考、三项真实十万阶规模实测，1,600/1,638项本地测试零失败。[接口及证据](docs/NV-NATIVE-CSC-RANK.md#简体中文) |
| **离线定时事件波形查看（N5a3b2d）** | 同一Rust/WASM schema6解码、普通/Event有界采样、真实事件前后见证。真实49状态24事件，1,592/1,630项本地测试和新ABI通过，真实离线Chromium 18项场景通过。[查看器及证据](docs/NV-NATIVE-MNA-TIMED-PLAN-VIEWER.md#简体中文) |
| **原生schema6真实记录流式解码（N5a3b2c）** | 统一Rust有界解析，完整选择点交付及真实同刻事件/BE/BDF2谱系和失败。七份真实记录与十万节点12,510帧完整流。1,583/1,621项测试零失败。[记录接口与证据](docs/NV-NATIVE-MNA-TIMED-PLAN-RECORDED.md#简体中文) |
| **直接运行时间事件工程：原生CLI及schema6（N5a3b2b）** | 实际命令及有界真实提交状态；实际十万连通节点、三十万器件、四十万个逐值验证观测及33点真实范围。1,564/1,602项本地测试零失败。[命令与实际结果](docs/NV-NATIVE-MNA-TIMED-PLAN-CLI.md#简体中文) |
| **可编辑Text4时间事件工程宿主（N5a3b2a）** | 版本化原生文件服务，独立程序集合无固定数量，真实有界解析与EOF，同一MNA及真实当前状态预测。实际四程序/三事件RC与十万计划行，1,553/1,591项测试零失败。[格式及证据](docs/NV-NATIVE-MNA-TEXT-TIMED-PLAN.md#简体中文) |
| **不可变稀疏事件程序表（N5a3b1）** | 一次绑定真实稀疏程序表，单次选择，Event才执行实际有界查询，统一求解器及真实程序代次。实际十万计划行仅三条稀疏事件（仅前几步真实执行）。1,539/1,577项本地测试零失败。[原生接口和证据](docs/NV-NATIVE-MNA-TIMED-ROSTER.md#简体中文) |
| **精确时间事件计划（N5a3a）** | 原生不可变计划schema 2，真实单次选择与统一Event/BE/BDF2；储能连续、真实历史和跨上下文认证。实际扫描十万计划行（执行前几次真实步进，不是十万步仿真）。1,524/1,562项本地测试零失败。[接口及证据](docs/NV-NATIVE-MNA-TIMED-EVENT.md#简体中文) |
| **正电导驱动与真实同刻Event（N5a2）** | 不可变V/I/G驱动V2、已有精确/PWL采样、真实右程序认证，复用MNA及物理Event/BE/BDF2；真实十万连通节点/35万器件/15万未知量，同刻源47.5万W、储能2.5万J保持。1,510/1,548项本地测试，173组历史原始结果及长记录，离线产物不变。[驱动接口与证据](docs/NV-NATIVE-MNA-CONDUCTANCE-DRIVE.md#简体中文) |
| **统一原生直接电导（N5a1）** | 正有限G10共用实际MNA残差、雅可比、Initial/BE/BDF2/Event、物理功率/能量审计；真实十万连通节点、30万器件和稀疏非零项，源/无源30万W平衡。1,497/1,535项本地测试及173组历史生产输出/长事件记录通过，当前电导恒定非开关；[Linux/Windows标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53051003973)均通过。[原生接口与证据](docs/NV-NATIVE-MNA-CONDUCTANCE.md#简体中文) |
| **事件计划波形查看器（N4d3d）** | 统一 Rust/WASM 离线查看器显式支持 schema5，已提交、保留候选、事件独立标记与精确序号检查；实测24次交替事件、73状态组、十万零三个数学采样压力点；1,485/1,523项本地测试、32项真实WASM接口、173组旧生产输出和长记录回放通过；[真实离线Chromium专项](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53047426219)通过，完整Linux/Windows标准CI均成功。[查看器与证据](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-VIEWER.md#简体中文) |
| **有界事件记录读取器（N4d3c）** | 统一Rust解析器、事务帧、固定4096字节schema5增量读取，完整/候选/报告/交付独立计数，精确位型。八份真实记录及全部选择坐标、16项独立测试、1,474/1,512项本地测试、162+11组生产者输出完全一致；[Linux/Windows标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53039845370)通过，扩展CI取消。[Rust接口与证据](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-RECORDED.md#简体中文) |
| **可编辑事件工程命令行（N4d3b）** | 原生 NVMNATEXT3 命令与有界schema5，真实已提交/候选/已输出前缀分离，真实待重启和部分输出。两次真实Event、全量/范围和96未知量分块；1,458/1,496项本地测试、162组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53034845374)通过，扩展CI取消。[命令、示例与证据](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md#简体中文) |
| **可编辑事件计划文件服务（N4d3a）** | 原生 NVMNATEXT3 文本、双驱动实际绑定和作用域Rust消费者，共用单一序列步进核心。真实十万条文本计划与首个Event/Begin、标准栈、实际分配器超额和取消清理通过；1,445/1,483项本地测试、162组历史输出逐字节通过。[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53029132096)通过，扩展CI取消。[格式与证据](docs/NV-NATIVE-PHYSICS-TEXT-EVENT-PLAN.md#中文说明) |
| **不可变多段事件计划（N4d2）** | 显式单动作推进，真实双提交后才增加序号，待重启不重复选行或计算。实际十万条借用计划扫描和首个真实转换（非十万次仿真切换）；1,428/1,466项本地测试、162组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53021627772) Linux/Windows通过，扩展CI取消。[接口与证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-ROSTER.md#中文说明) |
| **声明式双提交事件切换（N4d1）** | Event 未发布失败返回原游标；Event 已发布但新段失败保留实际Event、完整回执和不可变计划；重试只执行Begin。11类真实取消，十万连通节点、404,054个真实元件、15万未知量及真实后续宏步；1,414/1,452项本地测试、162组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53014662056)通过，扩展CI取消。[接口与证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-TRANSITION.md#中文说明) |
| **事件后的显式自适应续算（N4c2c）** | 独立验证既有共享接口：真实清除宏步、新第二段跨越、第二次真实事件、估计拒绝与缩步重试、实际256工作额度启动及15处真实取消。无生产求解器改动，原生发布二进制逐字节一致；1,405/1,443项本地测试、162组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53008940188)通过，扩展CI取消。[Rust接口及证据](docs/NV-NATIVE-MNA-ADAPTIVE-POST-EVENT.md#中文说明) |
| **原生真实细步终点接续事件（N4c2b）** | 真实保留细步状态接续同刻共享 MNA Event，失败完整返回原游标、成功后显式 BE/BDF2 重启。十万连通节点、404,054个器件、15万未知量、四次真实校正与严格物理及所有权审计；1,396/1,434项本地测试、162组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53004500996)通过。[Rust接口及独立证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT-EVENT.md#中文说明) |
| **原生真实细步越阈终点保留（N4c2a）** | 同一真实求解、误差估计和守卫边界，仅保留实际通过宏步误差审计且满足区间宽度的第二段越阈中点/细步终点；第一段窄跨越必须真实重算，旧跨越可消失。十万连通节点、404,054真实元件、15万未知量及三次真实校正，真实物理/所有权验收；1,389/1,427项本地测试、162组旧输出逐字节一致；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52996506589)通过，扩展CI取消。[Rust接口与独立证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT.md#中文说明) |
| **原生直接驱动事件（N4c1）** | 同一已接受时刻切换真实驱动程序，保持电容差分电压和电感电流连续；共享MNA求解与独立瞬时物理审计，真实BE/BDF2重启，拒绝不相容理想源/储能约束；十万真实连通节点/25万未知量、1380/1418项测试、162组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52992402953)通过。[Rust接口、精确案例与限制](docs/NV-NATIVE-MNA-DRIVEN-EVENT.md#中文说明) |
| **原生离散守卫定位器（N4b）** | 基于真实保留历史重新缩步试算，提供受限实际样本区间及细化窗口清除状态；10组独立数值（含真实十万节点）、7组资源、1373/1411项本地测试、162组输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52987665794)通过；不插值伪造连续根或接受事件重置。[Rust接口、精确案例与限制](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-LOCALIZER.md#中文说明) |

<details>
<summary>展开完整研发验收记录与历史阶段</summary>

| 事项 | 已核验的情况 |
| --- | --- |
| **原生自适应状态守卫（N4a）** | 真实私有中间/终点执行一个电压或电流方向性阈值检查；首次离散跨越在游标提交前停止，保留真实历史；13组数值（含真实十万节点）、7组资源、1357/1395项本地测试和162组旧输出逐字节通过。[Rust接口与独立案例](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD.md#中文说明) |
| **原生自适应文件与命令行（N3e）** | 明确 `native-physics-adaptive`、六段二进制/文本载体，共用原生控制与输出服务；82组真实CLI（含双载体十万节点）、7组资源验收、1338/1376本地测试、80组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52968849471)通过。[实际示例与格式](docs/NV-NATIVE-PHYSICS-ADAPTIVE-FILE.md#中文说明) |
| **原生自适应真实轨迹输出（N3d）** | schema4真实初始、试算、半步与终点；提交/输出前缀分离，十万节点/60万观测有界输出，修复标准调试栈；1331/1369本地测试和80组旧输出逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52963014937)成功，opt-in取消。[证据](docs/NV-NATIVE-PHYSICS-ADAPTIVE-HOST.md#中文说明) |
| **真实自适应驱动节点对齐（N3c）** | 实测短脉冲不再漏过；共享按实际读取计费的二分节点查询、十万时间节点及严格边界/取消；1316/1354本地测试，80组旧输出逐字节一致；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52957965745)通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-KNOT.md#中文说明) |
| **原生驱动BE自适应滚动控制器（N3b）** | 真实缩步、增步和相邻历史；六次尝试达到精确终点，十万节点/二十万坐标、1300/1338本地测试和80项旧记录逐字节通过；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52955036536)通过，扩展CI被取消。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-BE-CONTROLLER.md#中文说明) |
| **原生驱动BE自适应试算（N3a）** | 三次真实共享BE求解、严格V/A估计、真实相邻历史；8项数值、3项资源、十万节点/二十万坐标优化版实测、1285/1323本地测试与80项旧记录逐字节通过，保留真实零储能率拒绝。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-BE-TRIAL.md#中文说明) |
| **二极管原始文件与实时输出（N2d10）** | V1/V2/V3真实独立耗散、严格共享解码，208项实际专项、60项逐字节对照、1273/1311本地测试；[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52947649761)通过。[证据](docs/NV-NATIVE-MNA-DIODE-WIRE.md#中文说明) |
| **统一非线性二极管物理审核（N2d9，原生API）** | 耗散独立核算、严格补偿求和，原10万节点拒绝修复，容差不变；1265/1303本地测试通过，文件输出仍明确拒绝。[证据](docs/NV-NATIVE-MNA-DIODE-PHYSICAL.md#中文说明) |
| **统一原生CCCS/CCVS（N2d8）** | 共用通用MNA真实支路引用与物理审核；51项独立CLI、200004未知量、1250/1288本地测试通过。[证据](docs/NV-NATIVE-MNA-CURRENT-CONTROL.md#中文说明) |
| **统一原生VCVS（N2d7）** | 共享MNA支路、电压约束、带符号功率及物理审核；固定/不等步RLC真实轨迹、25项独立CLI、200002未知量及1244/1282本地测试通过。[证据](docs/NV-NATIVE-MNA-VCVS.md#中文说明) |
| **统一物理求解默认策略（N2d6c）** | 单量/原始/修正/实时、文本/二进制共用同一通用策略；168组独立检查、184次真实CLI及1238/1276本地测试通过，旧策略仅显式诊断比较。[证据](docs/NV-NATIVE-MNA-UNIFIED-DEFAULT.md#中文) |
| **通用原坐标投影缺陷修正（N2d6b）** | 共享求解器和精确约束证明，原两类变动控制量真实失败显式新策略全通过，真实100001未知量原缺陷1→0；干净门禁1234/1272通过。[命令和证据](docs/NV-NATIVE-MNA-PROJECTED-DEFECT.md#中文说明) |
| **统一VCCS物理接受（N2d6a，有界）** | 复用真实受控源运算、输出端KCL和有符号净供给，固定步/直接物理及真实10万节点百万观测平衡工况通过，默认1232/扩展1270项通过；变动控制电压BDF2当前预测仍有真实上游缺陷修正拒绝，直接独立候选通过，下一阶段补通用修正。[证据及缺口](docs/NV-NATIVE-MNA-VCCS-PHYSICAL-ACCEPTANCE.md#中文说明) |
| **实时工作台原生修正序列（N2d5e）** | 显式单次求解，复用同一有界解码器并真实提交修正数据；调试/优化版各7组资源与38/40项CLI独立通过，真实十万节点选定观测、默认1227/扩展1265项及离线质量门禁通过。[命令和证据](docs/NV-NATIVE-PHYSICS-LIVE-REFINED-SERIES.md#中文说明) |
| **双格式离线物理修正查看器（N2d5d）** | 同一有界Rust解码/预览核心，完整状态才提交真实记录摘要；调试/优化版各266项独立及6组资源验收、实际WASM142项、默认1225/扩展1263项及离线门禁通过；已在后续提交的真实Chromium门禁中通过。[说明](docs/NV-NATIVE-PHYSICS-RECORDED-REFINEMENT.md#中文说明) |
| **原生 CLI 物理修正（N2d5c）** | 显式选择 schema 3，真实RC完整18步、唯一第8步修正；真实连通十万节点、20万未知量全量100万个独立评分观测值。调试/优化独立数值与资源验收、原生继承资源116项、默认1223/扩展1261项、离线WASM/Node及旧严格记录回归通过，原严格路径与物理判定不变。[命令与证据](docs/NV-NATIVE-PHYSICS-REFINED-OBSERVATIONS.md#中文说明) |
| **统一滚动/调度物理修正（N2d5b）** | 真实RC两条路径18步全部通过；真实连通10万节点、20万未知量、399999元件平衡工况各5步，实际大规模近零纠偏通过严格物理审核；实际逐步计量及零资源残留。独立调试/优化V3/R7、旧资源109组、默认1221/扩展1259项、三项显式优化规模测试通过。[契约与证据](docs/NV-NATIVE-MNA-SCHEDULED-PHYSICAL-REFINEMENT.md#中文说明) |
| **原生有界物理方程修正（N2d5a）** | 显式直连驱动BE/BDF2接口共用统一控制器、原方程审核及原严格物理验收；真实RC第8步精确修正、符号BE和固定步长BDF2通过，变步长零残差保持拒绝。独立调试/优化各4数值/7资源，旧资源102例，默认1216/扩展1254项通过；标准Linux/Windows、30组扩展CI均通过。[契约与证据](docs/NV-NATIVE-MNA-PHYSICAL-REFINEMENT.md#中文说明) |
| **离线记录波形查看器（N2d4c）** | 独立HTML/WASM，共用Rust规范帧解码，真实视口点/容量/文件范围/取消边界，不重复求解。独立调试及优化207例、实际WASM58例、资源9/9组、默认1210/扩展1248项通过；真实离线Chromium图形V 18项、资源R 11组通过；标准Linux/Windows、扩展CI均在对应源码提交5f3ee22通过。[查看器与验收](docs/NV-NATIVE-PHYSICS-VIEWER.md#中文说明) |
| **原生工作台选定波形序列服务（N2d4b）** | 每次选定序列复用一次真实V2求解；共享Rust规范帧解码、完整组及失败前缀事务。优化版1MiB 134例，通过真实10万节点300003个观测值的流式提取；资源11/11、默认1206/扩展1244项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52859634784)、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52859634756)均通过。[运行与协议](docs/NV-NATIVE-PHYSICS-SERIES.md#中文说明) |
| **原生流式多观测量输出（N2d4a）** | 共用统一求解器，可选连续范围/全量。优化版1MiB直接接口57例、331681个独立观测值通过；真实10万节点三步平衡状态共300003个观测值。调试/优化资源8/8组，原单观测输出完全一致；默认1203/扩展1241项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52853003791)、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52853003846)均通过。[运行与协议](docs/NV-NATIVE-PHYSICS-OBSERVATIONS.md#中文说明) |
| **共享原生库宿主栈优化（N2d3a）** | Debug 2MiB直接调用56/56通过（父版22项溢出），优化版2MiB/1MiB各56/56；Debug 1MiB仍有边界。数值、输出、资源快照一致，资源5组通过；默认1201/扩展1239项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52846261172)、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52846261098)均通过。[说明](docs/NV-NATIVE-PHYSICS-DIRECT-HOST.md#中文说明) |
| **可编辑原生物理文本载体（N2d2b）** | 共用统一原生求解；真实RC/RLC、带符号零、失败前缀、单位及字节偏移；独立32个用例文件、10组资源测试，调试/优化输出一致。CLI明确工作线程栈，Linux 1/2MiB主栈对照通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52838319516) Linux/Windows均通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52838319606)通过。默认1199/扩展1237项通过。[运行与格式](docs/NV-NATIVE-PHYSICS-TEXT.md#中文说明) |
| **用户可运行原生时间计划物理CLI（N2d2a）** | 实际离线RC电压/支路电流、真实当前态预测、显式二进制模型及NDJSON凭证；独立11输入场景、10组资源实测，调试/优化输出逐字节一致；默认1197/扩展1235项通过，[标准](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52830660042)及[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52830659908)在Windows发现同一原生RC调试栈溢出，Linux通过，N2d2b修复CLI宿主栈。[运行与格式](docs/NV-NATIVE-PHYSICS-CLI.md#中文说明) |
| **原生MNA可执行显式时间计划（N2d1b）** | 真实不可变时间与方法数组、逐项计价并复用统一求解、真实结束态。实际10万项计划及连通10万节点；数值5/资源8组、默认1195/扩展1233项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52823157618)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52823157682)通过。[契约](docs/NV-NATIVE-MNA-DRIVEN-SCHEDULE.md#中文说明) |
| **原生MNA滚动时间步控制器（N2d1a）** | 显式BE/BDF2目标、真实双历史滚动、实际凭证与调用方释放旧状态。实际连通10万节点/20万未知量；数值4/资源5组、默认1194/扩展1232项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52817643682)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52817643632)通过。[契约](docs/NV-NATIVE-MNA-DRIVEN-TRAJECTORY.md#中文说明) |
| **原生MNA时变源BDF2双历史推进（N2c3）** | 真实双谱系与单次采样、统一求解及固定/变步长离散能量审计，实际连通10万节点/20万未知量；数值16/资源8组、默认1193/扩展1231项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52812197314)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52812196849)通过。[契约](docs/NV-NATIVE-MNA-DRIVEN-BDF2.md#中文说明) |
| **原生MNA时变源BE真实历史推进（N2c2）** | 真实前序状态、实际目标采样贯穿统一求解与严格物理审计、离散源功及储能。实际10万节点/20万历史未知量；数值20/资源8组、默认1192/扩展1230项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52807095594)和[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52807095758)均通过。[契约](docs/NV-NATIVE-MNA-DRIVEN-BE.md#中文说明) |
| **原生MNA时变源初始状态接受（N2c1）** | 同一真实V/I样本贯穿F/J、非线性校正与物理审计；真实10万节点初始状态、真实接受x、发布前释放暂存行。数值14/资源9组、默认1191/扩展1229项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52801828854)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52801829063)通过。尚不推进时间。[契约](docs/NV-NATIVE-MNA-DRIVEN-INITIAL.md#中文说明) |
| **认证分段线性时变源采样（N2b）** | 同一数据查找、精确节点借用、内部点精确有理数一次舍入及一个真实输出行；实际10万源，数值62/资源9组、默认1190/扩展1228项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52794466554)、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52794466475)通过。仅采样诊断，尚未接入求解。[契约](docs/NV-NATIVE-MNA-DRIVE-PWL.md#中文说明) |
| **时变独立V/I源数据底座（N2a）** | 真实不可变驱动表、精确节点零拷贝采样及资源计量。绑定24例、采样37例、旧63行一致；实际10万路源/30万数据。默认1189/扩展1227项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52788474639)、[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52788474728)通过。诊断接口，尚未插值或接入求解。[接口与证据](docs/NV-NATIVE-MNA-DRIVE-PROGRAM.md#中文说明) |
| **原生 MNA 认证双历史BDF2续步（N1d1c）** | 真实相邻历史、实际封存步长、统一终态及物理审计，双谱系收据、等/不等步长离散能量。数值17例及身份、资源9组、旧59行一致、10万连通节点/20万未知量；非自适应。默认1188、扩展1226项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52782620967)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52782622672)通过。[接口与证据](docs/NV-NATIVE-MNA-BDF2-ACCEPTANCE.md#中文说明) |
| **原生 MNA 真实历史后向欧拉续步（N1d1b）** | 认证不可变真实前驱和目标时间，共用求解和严格物理能量审计，真实分支谱系与独立子状态。数值15例及身份验证、资源8组、旧Initial31行一致，10万连通节点/20万未知量；未接入自适应或BDF2接受。默认1186、扩展1224项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52777523030)和[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52777523147)均通过。[接口与证据](docs/NV-NATIVE-MNA-BE-ACCEPTANCE.md#中文说明) |
| **原生 MNA 真实初始状态接受（N1d1a）** | 统一真实终态、严格物理审计、重用或转移所有权、不可变谱系与零步初始时间。独立数值22例、资源8组、旧55行一致、10万连通RC节点/20万未知量；不称时间推进。默认1184、扩展1222项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52772475054)通过，[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52772474915)通过。[接口与证据](docs/NV-NATIVE-MNA-ACCEPTED-STATE.md#中文说明) |
| **原生 MNA 统一物理审计（N1d0）** | R/V/I/C/L 共用 KCL、功率、储能及离散能量诊断，Initial/BE/BDF2，不称已接受时间步。独立数值34例/资源10组、旧320行一致、100,000连通RC节点/200,000未知量。默认1183、扩展1221项通过，[标准CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684500)与[扩展CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/52765684470)通过。[接口与证据](docs/NV-NATIVE-MNA-PHYSICAL-AUDIT.md#中文说明) |
| **原生 MNA 原坐标耦合残差精化（N1c2b）** | 同一 GMRES、显式原行误差界、累计迭代限内至多一次修正、严格原方程审计。独立数值11例/资源6组、131,072连通节点/393,216非零元；默认1182和扩展1220项通过，远端双门禁通过。[接口与证据](docs/NV-NATIVE-MNA-EXACT-DEFECT.md#中文说明) |
| **通用稀疏原坐标精确残差（N1c2a）** | 真正矩形 CSC/右端/候选，稳定行计划、精确有符号乘加、超出 binary64 的缩放幅值界。实际十万稀疏行及独立数学/资源 debug/O3，扩展1219项通过；远端双门禁通过。[接口与范围](docs/NV-EXACT-CSC-ROW-DEFECT.md#中文说明) |
| **原生 MNA 显式原坐标精确单例证明（N1c1）** | 同一 GMRES、显式保留原始负残差、精确证明坐标、变化后真实归一化复查、严格原方程审计。公开十万节点及微小 BE 电感锚点，独立 V4/R6 debug/O3、扩展1217项通过；远端常规及扩展通过。[接口与范围](docs/NV-NATIVE-MNA-EXACT-SINGLETON.md#中文说明) |
| **原生 MNA 统一模式修正（N1b）** | 同一真实认证模式/历史复用共同审计 GMRES 与有界迭代；实际 A/V 行单位、系数/评价费用分离、原方程审计类型化拒绝。Linux 独立 V5/R5、262,144未知量一次 BE 方向、完整默认1177和四项扩展1215项通过；保留严格混合审计拒绝，远端常规门禁通过、扩展运行取消（不算完整验收）。非时间积分。[接口与范围](docs/NV-NATIVE-MNA-MODE-CORRECTION.md#中文说明) |
| **原生 MNA 统一模式评价（N1a）** | R/V/I/VCCS/C/L/二极管共用认证目录与结构并集；Static/Initial/BE/BDF2 表示 F/J、不可变历史、模式相关行单位和独立系数费用。Linux 独立 V18/70 行、23 域控制和 R10 组、十万节点/二十万未知量、完整默认1176和四项扩展1214项通过，远端常规与扩展均通过。仅方程评价，非瞬态求解器。[接口与范围](docs/NV-NATIVE-MNA-MODE-EVALUATION.md#中文说明) |
| **原生 MNA 有界迭代控制器（D3c）** | 显式专用上下文/permit与策略；初始表示容差或同一审计方向试步，严格有界下降与阻尼回退、类型化限制和实际资源收据。Linux 独立数学、资源及十万节点优化验收通过。[接口与范围](docs/NV-NATIVE-MNA-CONTROLLER.md#中文说明) |
| **原生 MNA 保留方向底座（D3b）** | 同一候选缩放/加法，单次拥有方向行为不变，真实已审计方向短借用用于多次显式应用，固定规模真实身份认证。D3b 本身是 D3c 复用的内部底座。[架构与证据](docs/NV-NATIVE-MNA-DIRECTION-LEASE.md#中文说明) |
| **原生 MNA 评价所有权底座（D3a）** | 真实 F/误差/J 与可选紧凑 CSC 所有者、认证短借用、公开评价和修正接口不变。尚无新数值求解器或迭代控制器。[架构与证据](docs/NV-NATIVE-MNA-OWNERSHIP.md#中文说明) |
| **原生 MNA 阻尼试步（D2）** | 同一共享 GMRES 单次修正，显式阻尼与表示 A/V 容差或严格无量纲 merit 下降二选一；真实重评价、精确二进制比值比较、实际缩放/接受收据和类型化拒绝。接受继续不等于收敛，无自动重试。[接口与证据](docs/NV-NATIVE-MNA-DAMPED-TRIAL.md#中文说明) |
| **原生普通二极管评价（D1a）** | 静态 Shockley 二极管接入同一认证结构、元件 F/J 和资源账目；紧密有限正参数、缩放普通 binary64 模型和类型化表示拒绝。不宣称通用非线性收敛或精确模型认证。[接口与证据](docs/NV-NATIVE-DIODE-EVALUATION.md#中文说明) |
| **原生静态 MNA 修正（N0c）** | 同一认证源及元件残差/雅可比、共享 GMRES 单次修正、原始表示方程包络和真实重评价后的 A/V 残差检查。实际十万节点、20万器件对角修正，一次迭代、候选逐位一致且该算例 KCL 上界为零；不作秩、唯一性、非线性收敛、DAE 或性能声明。[接口与证据](docs/NV-NATIVE-MNA-CORRECTION.md#中文说明) |
| **原生静态 MNA 评价（N0b）** | 已认证 R/V/I/VCCS 源与任意合法迭代向量直接计算元件方程残差、戳累加误差及数值雅可比；非零完整时复用结构所有者，精确零抵消时独立数值紧凑化。实际 Linux O3 独立49数学、资源5/5及十万节点对角和宽单列评价通过；扩展1199项零失败，远端待核验。不代表求解、DAE 或 MATLAB 对比。[说明](docs/NV-NATIVE-MNA-EVALUATION.md#中文说明) |
| **原生静态 MNA 结构（N0a）** | 真实认证 R/V/I/VCCS 源与可复用结构CSC，独立于数值非零；保留零值/抵消坐标，严格区分参考地端子与真实电压支路。实际 Linux O3 独立54结构（1,888触及/1,535唯一）、资源7/7及真实十万阶对角/宽单列结构通过。未新增数值求解/秩/DAE，不宣称性能，扩展1197项零失败，远端待验。[接口及范围](docs/NV-NATIVE-MNA-STRUCTURE.md#中文说明) |
| **原生动态标量读取（C3d1）** | 共用类型化VM执行一基动态索引、真实数组归约循环和词法函数；精确有限整数边界、实际独立单字结果、不整数组物化。独立 Linux O3 34成功/20拒绝、3会话23记录，巨大零步长逻辑视图峰值数值驻留24 B。资源6/6、扩展1195项零失败，远端平台待验，动态赋值与范围另行开发。[范围与示例](docs/NV-C3D1-NATIVE-DYNAMIC-INDEXING.md#中文说明) |
| **原生索引赋值与写时复制（C3c2）** | 同一类型化 VM 支持 `A(2)=9`、`A(:,2)=[9;8]`、负步长范围以及多轴静态索引赋值。非空赋值只写一次新的规范逻辑目标数组；已保存的别名和视图仍指向原有所有者，合规空赋值不新建目标所有者。标量扩展，线性赋值检查元素数，多轴赋值检查确切形状。独立 Linux O3 的81/81单次用例、20条持久记录全部通过；8/8组真实资源测试及1182项扩展测试通过；C3c2 赋值仍为静态，不支持动态赋值、扩容/删除元素或直接输出非连续文件。[范围与公开复跑](docs/TYPED-CALC.md#native-indexed-assignment-and-copy-on-write-c3c2) |
| **实验性原生 GEMM（P2）** | 同一类型化 VM 明确选择 scalar-FMA 或 x86-V3 FMA，默认普通 F64 不变；Linux 独立 V133/R12 与性能门禁通过（512/1024阶全流程1.62/1.85倍）；Windows GNU 单独实际验收，其他目标明确拒绝快速模式。[范围和离线运行](docs/NV-P2-OPT-IN-GEMM.md#中文说明) |
| **原生一基索引与逻辑视图（C3c1）** | 列主序线性及多轴静态索引、`end`、冒号与正负步长范围；仿射取值共享真实所有者，非仿射才执行一次受计量聚集。JSON/REPL 直接按逻辑顺序读取视图，不需完整复制。独立 Linux O3 90/90单次用例、3持久会话17记录，真实资源8/8组含21个聚集/读取取消切点通过；索引赋值见上方 C3c2；直接非连续文件输出仍属后续阶段。[范围与复跑](docs/NV-C3C1-NATIVE-INDEXING.md) |
| **原生多维普通算术（C3b）** | 同一类型化原生 VM 支持 `+`、`-`、`.*`、`./`、标量乘法、二维矩阵乘法、首轴对齐的单例广播和括号，采用受检有限 F64。独立 Linux O3 97/97个单次用例、2个持久会话12记录通过；7/7组真实资源测试含18个取消切点、真实广播/别名/所有者校验。未宣称完整 MATLAB 兼容或性能优势。[范围与复跑](docs/NV-C3B-NATIVE-BINARY.md) |
| **原生计算与工作台（C3a）** | 默认稠密 calc、REPL 与工作台共用同一原生 VM 和真实所有者，支持源码字面量、fill/zeros/ones、别名、视图/显式物化、缩放/GEMM、结构化控制与词法调用；命名输入及选定结果流式文件仍须明确指定。独立 Linux O3 的85/85个单次用例、5个持久会话26条记录、24项资源/入口测试及真实200万元素文件输出通过；优化资源验收6/6组、18个真实构造分块取消切点通过。不回退旧稠密引擎；C3b已增加上方限定中缀算术。C3c1/C3c2 扩展上方限定索引读取和赋值；不承诺完整 MATLAB 或自动硬件准入。[范围](docs/TYPED-CALC.md) |
| **默认原生 REPL（C3a）** | 共用持久真实资源上下文，返回最后赋值描述符，明确 :get/:vars/:budget，真实别名及事务提交。当前独立原生持久会话5/5及26条记录通过；旧默认有界 REPL 验收仅为历史证据。[范围](docs/TYPED-CALC.md#stateful-primary-typed-repl) |
| **共享物理元件印章** | 将电容、电感的 Initial/BE/BDF2/Event 印章、有符号储能读数及残差收尾收口到共享实现。独立 Linux O3 有理数对拍四个合成网络、119条实际审计记录通过，V/A/W 各自绝对误差均不超过8.89e-16。现有直流路径保持静态语义。[复跑](validation/native-transient-t0/README.md) |
| **原生被动瞬态宿主（T1）** | 正值 R/C/L 与恒定独立 V/I 的真实不可变源、初始化和可复用固定步长 BE 计划；共享物理印章及唯一原生 CSC GMRES，显式精确前态/单未知量行证明，原始分量残差/KCL/构成方程/功率/BE 能量审计后才提交。实验性类型化宿主，非通用 DAE/Simulink，不宣称 MATLAB 性能优势。[范围与公开复跑](docs/NV-NATIVE-RLC-TRANSIENT.md#中文说明) |
| **共享残差/线性化底座（T2a）** | 唯一明确方法/时间/历史视图及类型化元件印章入口，共用物理残差与雅可比内核；原生 RHS 与审计共用真实借用区间，电容 BE/BDF2 隐式印章收口，不伪造能量。独立 Linux O3 的28个接口例、68条原生瞬态状态记录、92,715个实际资源标记及188个预付取消切点通过，扩展测试1186项通过、0失败。T2a 当时的公开原生瞬态仅初始化/固定步长 BE。[范围与复跑](docs/NV-NATIVE-RESIDUAL-FOUNDATION.md#中文说明) |
| **原生 RLC 单次自适应控制器（T2c2c2）** | 每次推进一个真实审计计划/试步，前两次接受BE、随后BDF2；精确表示时间步长、真实三态环及拒绝分项计费。专用资源报价与唯一许可，无隐藏重试或降级。Linux O3 独立29场景/7资源组通过，扩展1195项零失败。[范围与复跑](docs/NV-NATIVE-ADAPTIVE-RLC.md#中文说明) |
| **原生真实分项预付计费（T2c2c1）** | 真实成功 CSC 校验及 B 行修正辅助预付收据，不重复计费或伪造部分失败总账。独立接受、阈值拒绝、不确定用例通过，旧数值完全一致。[范围与复跑](docs/NV-NATIVE-DISJOINT-PREPAID.md#中文说明) |
| **原生手动储能误差指示器（T2c2b）** | 实际源绑定容差与真实历史，同一 BE/BDF2 审计试步；平方指标外包界、类型化接受/拒绝/不确定及回滚。独立279组手动试步：208接受、71阈值拒绝；默认1159/0/25、扩展1193/0/25、完整离线WASM通过。尚非自动控制器或全局误差证明。[范围与复跑](docs/NV-NATIVE-STORAGE-INDICATOR.md#中文说明) |
| **共享私有试步事务（T2c2a）** | 一次真实隐式求解与严格物理审计，提交前真实判断、取消优先、拒绝的未封账工作证据。独立 O3 44步/21拒绝重试；默认1158/0/25、扩展1192/0/25、完整离线WASM通过。没有公开回调、自动重试或自适应误差控制器。[范围与复跑](docs/NV-NATIVE-PRIVATE-TRIAL.md#中文说明) |
| **原生指定非等步长 BDF2（T2c1）** | 真实前一步长认证、共享求解器、带符号的变步长能量审计；电容电压历史精确有界证明，不放宽物理误差门槛。独立 Linux O3：117 个接受状态、105 个隐式计划；默认1,157/0/25、扩展1,191/0/25、完整离线 WASM 通过。尚不支持自动步长或通用 DAE。[范围与复跑](docs/NV-NATIVE-NONUNIFORM-BDF2.md#中文说明) |
| **原生固定 BE/BDF2 与方程修正（T2b）** | 认证的真实相邻历史、可复用固定步长计划，共享物理残差/雅可比与 CSC GMRES；有界源残差修正及确定性认证稀疏行建议，提交前真实物理及对应方法能量审计。独立 Linux O3：94 个接受物理状态、78 次实际隐式决策、99 次释放后的 A 探针、15 个私有选择器控制；A/B 资源各5/5。默认1,155/0/25、扩展1,189/0/25；该提交 GitHub 标准和扩展 CI 均通过。仅恒定独立V/I线性RLC，不宣称通用DAE或性能。[范围与复跑](docs/NV-NATIVE-EQUATION-REFINEMENT.md#中文说明) |
| **原生词法自定义函数** | 同一类型化程序、编译器及VM支持 `function R=f(X); …; end; Y=call(f,A);`，真实局部词法帧、显式参数和返回、每个函数只编译一次、原生数组所有者真实共享。独立O3的62个单次用例和6个持久会话29记录通过，包括10,001次实际调用及100,003字流式输出。实际独立资源/取消5/5组，包括12个调用生命周期取消切点；首阶段1–8参数、固定类型布局，无递归或跨请求函数注册。[范围](docs/TYPED-CALC.md#native-lexical-user-functions) |
| **原生结构化控制流** | `if lt(a,b); …; else; …; end` 与 `repeat(N,MAX); …; end` 通过同一受检数值区域 VM 在原生计算/持久会话中执行。编译先检查分支签名、循环携带布局；次数仅读取一次，未选分支/零次循环不执行数值工作，失败不提交部分绑定。独立优化执行文件55个单次用例及4个会话19记录通过；实际资源与取消8/8，含10,001次循环及流式文件。[当前语言范围](docs/TYPED-CALC.md#native-structured-control-flow) |
| **统一原生程序入口** | 单次原生计算与持久原生会话现在编译到同一不可变受检数值区域，共用暂存绑定和 VM 执行路径，重新核对实际输入签名，不引入另一解释器。Linux 默认全量1,124项通过、0失败；优化执行文件150个用例/会话组通过，含23个持久会话109条记录。上方范围内的原生结构化控制和词法自定义函数共用该路径。[范围](docs/TYPED-CALC.md#unified-native-program-boundary) |
| **真实原生持久 REPL 会话** | `ruat repl --native-session` 在各请求间保留唯一真实资源上下文与不可变 N-D 所有者；支持零复制别名/视图、显式物化、规范文件 `:load`/`:get`/`:save`、累计预算及逐行原子回滚。独立优化 CLI23会话109记录、资源8/8通过，含失效寄存器释放与实际峰值区别、12个状态取消切点、2个预付读取切点及4个文件发布控制。先前183计算/REPL/N-D投影仍通过。无旧运行时回退，不声称完整工作区文件持久化。[范围和复跑](docs/TYPED-CALC.md#tracked-native-persistent-repl) |
| **真实原生 N-D 仿射宿主** | 0–8秩检查布局、置换/负步长/单元广播/同元素规范重塑共享不可变资源所有者，显式资源托管物化。独立 V13例/35状态及真实400,012字秩3物化，冻结宿主独立 R6/6及26真实取消点准确。当前默认原生 CLI 已复用同一布局及所有者，提供显式 NVARRAY1 载体和物化；独立真实秩4输出400,012原始字全部准确，无隐式物化。[宿主证据](docs/NV-RES-NATIVE-ARRAY-HOST.md#中文说明) · [脚本/文件范围](docs/TYPED-CALC.md#native-n-d-arrays-zero-copy-views-and-explicit-materialization) |
| **默认 CLI 真实千万元素文件往返** | 有限 F64 原生载体，原子不覆盖文件发布；独立监管千万非恒定元素全部原始字及文件摘要往返准确，两次实际结果各80,000,024字节、数值逻辑峰各160,000,000字节，实际耗时1.115/0.911秒。不声称断电持久性或 MATLAB 比较。[证据](docs/NV-RES-NATIVE-STREAM-GEMM.md#中文说明) |
| **普通 GEMM 性能实测基线** | 同机单 CPU 单线程与 NumPy/OpenBLAS 对照，选定精确网格全部输出一致；体积优化 Rust 耗时为其14.7–16.5倍，便携 O3 改善1.79–3.05倍但仍落后。不是 MATLAB 或整机跑分。[原始计时与复跑](validation/native-gemm-performance-baseline/README.md) |
| **共享普通资源托管 GEMM** | 既有普通类型化 VM 与原生资源所有者共用分块算术，按内积升序逐次 binary64 乘加，不融合。独立19小例和真实100,003×3乘3×2（200,006输出字），原生容量/工作/取消门禁。内部旧算术内核比较1.92–2.46倍，不是 MATLAB。[证据](docs/NV-RES-NATIVE-STREAM-GEMM.md#中文说明) |
| **可复用原生稀疏 LLᵀ 求解** | NV-A04-SPARSE-01c 正式独立数值 62/62、资源 4/4；两组真实 10 万阶对角单 RHS，逻辑峰值约 7.25 MiB。仅原生正定实验接口。[范围、证据与接口](docs/NV-A04-SPARSE-01C-SOLVE.md#中文说明) |
| **通用 CSC 千万阶矩阵–向量计算** | NV-RES-01b.1：真实百万/千万阶规范稀疏 A=2I 与非恒定 x 通用内核逐位匹配、残差0；千万逻辑峰值400MB、计算461.538ms，另有非对角验证。不是线性求解或 MATLAB 对比。[证据](docs/NV-RES-01B1-NATIVE-CSC-SPMV.md#中文说明) |
| **原生 F64 千万元素实际计算** | NV-RES-01b.0a：真实百万、千万元素非恒定运算，独立流式逐位核对残差 0；千万逻辑峰值160MB，云端缩放35.141ms。不是 MATLAB 对比或千万阶求解。[证据](docs/NV-RES-01B0A-NATIVE-F64.md#中文说明) |
| **原生重启稀疏 GMRES** | 通用资源托管宿主接口，支持非对称/不定 CSC，真实残差验收；独立小例11成功/3拒绝、资源7/7通过。监管真实100,003阶非对称带状与千万阶对角例；千万阶残差0、逻辑峰640,000,064字节、求解2.419秒。不代表任意系统收敛或 MATLAB 对比。[证据](docs/NV-RES-NATIVE-GMRES.md#中文说明) |
| **真实原生线性 DC 方程编译** | 宿主接口 R/V/I/VCCS 同一元件印章、原生 CSC/RHS、动态资源准入，无固定节点/元件数。独立实际编译100,003节点、300,008元件、300,007非零项，所有输出字一致；峰值52,001,264 B、编译372 ms。仅方程编译。[证据](docs/NV-NATIVE-DC-CANDIDATE.md#中文说明) |
| **原生动态线性 DC 物理解算** | 宿主接口复用相同真实源/方程所有者与统一 GMRES；已表示矩阵充分唯一性及原始物理残差/KCL/功率审计通过才提交输出。实际100,003节点非对称网络、400,010元件、26次迭代，相对残差8.49e−16、最大解误差3.55e−15、峰值62,401,472 B、编译611 ms/求解744 ms。特定合成网络，不代表任意 MNA/DAE 收敛或 MATLAB 对比。[证据](docs/NV-NATIVE-DC-CANDIDATE.md#中文说明) |
| **真实资源托管稀疏 LLᵀ 求解** | 复用真实因子，单原生输出所有者，两位宽统一三角计算、多右端与原坐标结果；独立48次真实请求（22成功/26拒绝）。监督真实百万/千万阶完整对角求解及非对角带状例；千万阶求解2.002秒、子进程18.6105秒、逻辑峰680,000,016字节、独立残差0。仅 SPD，不代表任意不定或密集填充、非 MATLAB 比较。[证据](docs/NV-RES-S4-NATIVE-SPARSE-LLT-SOLVE.md#中文说明) |
| **真实资源托管稀疏数值 LLᵀ** | 通用归一化单纯形 SPD 分解，两位宽共用数值计算，真实因子所有权和结构校验；独立69次分解请求。监管真实百万/千万阶对角数值分解，逐项结构与因子原始位精确校验，千万阶逻辑峰640,000,016字节，分解5.185秒（子进程16.796秒）。不代表大型求解或不定 MNA。[证据](docs/NV-RES-S3-NATIVE-SPARSE-LLT.md#中文说明) |
| **真实资源托管稀疏符号计划** | Compact/Wide 共用遍历、原生分阶段所有者原子发布及真实重新 Pin。监督实测百万/千万阶规范对角阵，结构字与摘要全部相符；千万逻辑峰值520,000,012字节，隔离 Linux 分析10.862秒。通用图及原子拒绝门禁通过。仅结构，非数值分解或求解。[证据](docs/NV-RES-S2B-NATIVE-SYMBOLIC.md#中文说明) |
| **原生资源托管 Dense 宿主桥** | 二维规范 F64 按值宿主载体、真实 Pin、同元素数零复制重塑及既有原生缩放。独立实际100,003轴输入；尚非任意步幅/N维。上方默认 CLI 显式原生计算使用此桥接。[范围](docs/NV-RES-NATIVE-DENSE-BRIDGE.md#中文说明) |
| **结构源与计划原子 Pin 及有界工作预付** | S1c 私有所有权/Pin 门禁与 WorkPrepay 独立通过。真实百万/千万有界动作分别仅245/2,442次补充锁及一次屏障；真实百万阶共享符号遍历7,569次补充锁及9次屏障，规范输入真实，**临时数组仅属测试局部**。尚非资源托管符号计划、数值分解、求解或 MATLAB 比较。[范围与证据](docs/NV-RES-S1C-WORK-PREPAY.md#中文说明) |
| **分阶段内存组与统一符号遍历** | S1b/S2a 组合 Linux 975/0/8，优化定向48/48；两种索引宽度和独立图参考。固定角色演练尚未接为真实动态资源符号计划。[证据](docs/NV-RES-S1B-S2A-INTEGRATION.md#中文说明) |
| **原子原生内存组及 Linux 层级探测** | NV-RES-01c.1a：真实临时缓冲及双所有者原子提交，独立 V/R 验证。01a3a1：87个可见完整层级合成用例及203个读取取消点；云端实际层级不完整，无自动硬件准入结论。[范围及证据](docs/NV-RES-01C1A-GROUP-AND-HIERARCHY.md#中文说明) |
| **Linux 实际部分资源观察** | NV-RES-01a3a0：43项模拟解析、2项实际只读探测通过，未完成的组/磁盘/线程事实明确 Unknown。[范围](docs/NV-RES-01A3A0-LINUX-PARTIAL-PROBE.md#中文说明) |
| **受保护复制与资源观察刷新** | NV-RES-01a2a/b：真实非零字节复制、逐块精确计价、静止状态模拟资源刷新不重复扣减已有所有者；新增公开 5+6、资源 7+6 组独立通过。[证据与范围](docs/NV-RES-01A2-COPY-AND-OBSERVATION.md#中文说明) |
| **共享资源租约账本** | NV-RES-01a1：真实不可变字节分配、共享所有者去重与任务预算；公开 7+2 组、独立优化资源 8/8，46+2 组控制。尚非数值载体迁移或硬件探测。[证据与范围](docs/NV-RES-01A1-RESOURCE-LEDGER.md#中文说明) |
| **统一资源策略解析器** | NV-RES-01a0：可选类型化有限项目总预算与额外资源余量独立；3,416 次真实解析调用独立核对，无硬件探测或分配声明。[接口及证据](docs/NV-RES-01A0-POLICY-RESOLVER.md#中文说明) |
| **硬件自适应规模架构** | 下一阶段：统一版本化资源账本、受检宽索引、按实际填充与计算量准入及流式运算；百万/千万阶通用 CSC 乘法和真实正定稀疏对角完整求解已实测；同规模复杂填充、非对称及不定系统仍待验证。[详细中英文设计](docs/NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md#中文架构设计) |
| **可复用稀疏数值 LLᵀ 因子** | NV-A04-SPARSE-01b 正式优化独立验证 69 组（27 成功、42 正确拒绝），真实两组 10 万阶稀疏对角矩阵数值分解；峰值逻辑容量约 6.87 MiB。仅正定稀疏分解，后续多 RHS。[说明](docs/NV-A04-SPARSE-01B-LLT.md#中文说明) |
| **可复用 CSC 稀疏符号计划** | NV-A04-SPARSE-01a 正式优化独立验证 91 组，真实两组 10 万阶稀疏对角矩阵符号分析，21,805,082 工作额度、自然顺序逻辑峰值 5.72 MiB；4/4 资源验证。仅结构，不是数值分解。[说明](docs/NV-A04-SPARSE-01A-SYMBOLIC.md#中文说明) |
| **通用 LU 一范数条件数估计** | A04-04c2 与 SPD 共用同一估计算法，独立正式优化验收 28 个成功估计、4 个明确拒绝、133 次逆作用与 2,619 次取消；资源 4/4。启发式非证书，C2 已公开提交跨平台 CI 26/26。[说明](docs/NV-A04-04C2-LU-CONDITION.md#中文说明) |
| **统一 LU 逆与转置逆作用** | A04-04c1 可选私有基础层：共用旧 LU 算术，正确逆序重放后缀主元历史实现转置逆。102 次独立操作、510 准入控制、859 次取消，旧多 RHS 与原始因子完全一致。[证据与范围](docs/NV-A04-04C1-LU-ACTIONS.md#中文说明)。不宣称已完成通用条件数。 |
| **原生 SPD 一范数条件数启发式估计** | A04-04b 可选显式 Cholesky 复用、规格化大小及标量视图，不构造逆矩阵或回退。25 成功、3 数值拒绝、142 次内核探针、3693 次取消。[证据与范围](docs/NV-A04-04B-CONDITION.md#中文说明)。并非严格认证。 |
| **共享归一化三角作用** | A04-04a 私有可选条件估计基础层：复用唯一 Cholesky 三角内核、调用者原地工作向量及显式有限性/资源准入。97 组探针、956 次取消、38 项边界，55 个旧原始文件及 286 条记录完全一致。[证据及复跑](docs/NV-A04-04A-NORMALIZED-CHOLESKY.md#中文说明)。 |
| **统一显式分解调度** | A04-03b 可选强类型 Rust 主机接口：LU、CPQR、Cholesky 共用显式选择、资源准入、不可变因子及带类型输出，无自动回退或重复数值工作。Linux 851/0/2；45 组分解、79 次求解、408 条原始后端记录完全一致，151 次真实取消检查；Windows 850/0/2，22 项 CI 全通过。[证据及复跑](docs/NV-A04-03B-DISPATCH.md#中文说明)。 |
| **可复用原生 SPD Cholesky** | A04-03a：单份下三角打包、单一原地多右端输出、原始对称和正主元门禁。Linux 846/0/2；113 组独立数值、461 次真实取消、260 阶与 10 万 RHS 合成规模、六组 SciPy 对照最大缩放差异 6.66×10⁻¹⁶。[证据及复跑](docs/NV-A04-03A-CHOLESKY.md#中文说明)。Windows 845/0/2，双平台 CI 已通过。非计时或 MATLAB 对照。 |
| **可复用原生最小二乘 QR** | A04-02 可选列主元 Householder QR：数值满列秩、原生 F64 数组、紧凑可复用分解、多右端与 X/残差原子输出。Linux 844/0/2；101 组独立数值、10 万行合成拟合及 NIST Longley 汇总对照；648 次取消、12 项旧制品精确回归。[范围和复跑](docs/NV-A04-02-QR.md#中文说明)。Windows 843/0/2，双平台 CI 已通过，非 MATLAB 性能对照。 |
| **实测 LU 分解复用** | A04-01b：同一普通 F64 内核、单核、31 组配对。128 阶/8 右端 **7.56 倍**、256 阶/16 右端 **14.89 倍**中位配对加速，相对于重复分解，输出逐位一致。非 MATLAB 对比。[实际证据及复跑](docs/NV-A04-01b-LU-PERFORMANCE.md#中文说明)。 |
| **最新可复用原生 LU 因子** | A04-01a 可选 Rust 接口：分解一次，使用不可变因子及已有原生数组 Handle 进行多个右端求解。受检仿射输入、资源准入、事务恢复。Linux 842 项通过、0 失败、2 忽略，独立原始数值及规模对照已完成。[实现、证据与复跑](docs/NV-A04-01-LU.md#中文说明)。[分解复用实测](docs/NV-A04-01b-LU-PERFORMANCE.md#中文说明)。Windows 原生 841/0/2；可移植校验修复经 Linux/Windows CI 双平台验证。 |
| **最新统一 N 维数组运行时** | A01-02 可选 Rust 宿主：1～8 维有限 F64 原生数组、有符号步幅借用切片与置换、严格重塑及显式物化，共用类型编译器、虚拟机、分支/循环/函数调度。Linux 838 项通过、0 失败、2 忽略，独立验证原始数值、布局、拥有者及回滚；Linux/Windows CI 已通过。[实现、证据与复跑](docs/NV-A01-02-ARRAY-MIXED.md#中文说明)。 |
| **最新统一稀疏运行时** | A02-02 可选 Rust 宿主：规范 CSC 直接进入同一类型化分支、循环、函数及原生 SpMV，支持共享底层和连续右端列视图。Linux 827 项通过、零失败、两项忽略；独立原始数值位、所有权、拒绝和回滚验证通过。新增 Linux/Windows CI，未改变 RC 或宣称通用稀疏求解。[实现、证据与复跑](docs/NV-A02-02-MIXED-CSC.md#中文说明)。 |
| 最新实验源码能力 | NV-A01-01 显式 `--plan cow-v1`：有限二维 F64 写时复制，整矩阵别名零载荷复制，独立列写入只复制该列；旧 `calc` 与 v4 保持。Linux 及 Windows 独立 CLI 对照与八项 CI 均通过。[实验契约](docs/NV-A01-COW.md) |
| 新增原生稀疏实验 | NV-A02-01 显式 `--plan sparse-replay-v1`，COO→CSC 后进行稀疏乘向量、同一计划两次重绑。独立 Linux 合成对照已验证 100,000×100,000 逻辑稀疏对角矩阵（仅 10 万非零项）和逐位输出，未扩大原工作量预算；Linux 和 Windows CI 的原生发行构建逐位对照均通过；[适用范围与复跑](docs/NV-A02-SPARSE.md#中文说明)。 |
| 原生结构化分支实验 | NV-A03-01a 显式 `--plan branch-v1`：共用编译器和虚拟机、双臂静态校验、只执行选中分支并原子提交。独立 Linux 合成验证 101 次 CLI 调用、4 项内部独立检查；双平台运行时门禁通过。[范围及复跑](docs/NV-A03-BRANCH.md#中文说明)。 |
| 原生强类型宿主重绑实验 | NV-A03-01b 可选 Rust 接口：声明输入类型，复用两份计划，稀疏结果无数值载荷复制进入分支，两个案例整体原子提交，有界计费。独立 Linux 核验 7 组/14 案例、5 项内部验证组通过；双平台实际示例输出逐字节一致。[契约与复跑](docs/NV-A03B-HOST.md#中文说明)。 |
| 有界循环实验 | NV-A03-01c 可选 Rust 接口：单一结构化循环、外部整数次数及声明上界，同计划重绑、循环传值及 backing 闭包、真实旧数据释放。[契约及复跑](docs/NV-A03C-REPEAT.md#中文说明)。 |
| 原生函数调用帧实验 | NV-A03-01d 可选 Rust 宿主接口：静态命名调用，复用数值 VM，作用域隔离、局部 COW、函数帧及返回不复制数值载荷。[契约及复跑](docs/NV-A03D-FUNCTIONS.md#中文说明)。 |
| 统一区域执行重构 | NV-A03e0a：分支、循环、函数共用一个私有数值区域执行入口，显式区分保留与滑动释放；旧能力和协议保持。[架构记录](docs/NV-A03E0A-REGION-EXECUTION.md#中文说明)。 |
| 共享不可变源码 | NV-A03e0b1：每次编译的全部静态区段共用一份原始源码，保留原始字节、位置、计划 ID 和旧协议。[架构记录](docs/NV-A03E0B1-SOURCE-OWNERSHIP.md#中文说明)。 |
| 编译器签发数值凭据 | NV-A03e0b2a：启动计算核前核对原始数值区域摘要，覆盖未执行区段及组合任务的两个计划。[设计与复跑](docs/NV-A03E0B2A-COMPILER-WITNESS.md#中文说明)。 |
| 编译器签发外层控制凭据 | NV-A03e0b2b1：分支、视图、宿主、循环、函数保留首次外层摘要；完整原预检和数值凭据检查后、计算前核验。[设计与复跑](docs/NV-A03E0B2B1-CONTROL-WITNESS.md#中文说明)。 |
| 可信源码精确对照（测试专用） | NV-A03e0b2b2：从独立提供的源码与编译规格正常编译，逐字段对照类型化 IR、字面量原始位和控制结构；不进入生产执行。[设计与复跑](docs/NV-A03E0B2B2-TRUSTED-SOURCE.md#中文说明)。 |
| **真实规模与计划复用性能** | C7c：16,384 元素六次实际调用、100,000 元素一次调用，独立逐位核对和原有资源上限拒绝。31 组同构建配对复用编译计划中位速度比 2.0102×、1.2039×，两组通过冻结门禁。非 MATLAB 比较、非方阵求解。[实测、复跑和原始证据](docs/NV-A03E0C-C7C-SCALE-AND-REUSE.md#中文说明)。 |
| 可选公开 Rust 混合宿主 | C7b2：有界类型构建、不可变复用计划、独立生产逻辑报价及真实稀疏→混合→重复计算 Handle 直通。[示例与验证范围](docs/NV-A03E0C-C7B2-PUBLIC-MIXED-HOST.md#中文说明)。 |
| 可选混合执行记录（仅测试） | C7b1：共享数值、容量核算和取消执行路径；独立 24 例、210 组取消恢复；静默模式不进入可选记录方法。[证据](docs/NV-A03E0C-C7B1-OPTIONAL-RECORDING.md#中文说明)。 |
| 不可变封存混合计划（仅测试） | C7a2：一次静态验证、真实底层共享预算、重放不重建；73 次独立旧新运行、11 个封存摘要相符。[证据](docs/NV-A03E0C-C7A2-SEALED-REPLAY.md#中文说明)。未新增公共接口。 |
| 类型化混合请求构建（仅测试） | C7a1：消费式构建、精确源码映射和规范摘要；独立 44 例、439 条有序记录全相符。[证据](docs/NV-A03E0C-C7A1-TYPED-REQUEST.md#中文说明)。未新增公共执行能力。 |
| 混合控制全取消序位验收（仅测试） | C6c：6,317 次独立实际合成任务，3,130 个取消位置及同计划立即恢复全部符合，157 份完整原始轨迹。[证据](docs/NV-A03E0C-C6C-EXHAUSTIVE-CANCEL.md#中文说明)。 |
| 混合类型控制实际执行（仅测试） | C6b：分支、循环、函数在同一既有调度器实际运行；实测旧 VM 双探针，修正静态预算，805 次独立实际尝试相符，含选定取消与恢复。[证据](docs/NV-A03E0C-C6B-MIXED-EXECUTION.md#中文说明)。 |
| 混合类型控制静态验证（仅测试） | C6a：分支、循环、函数调用组合的实际编译器签发静态图，冷路径检查、精确抽象资源预算及独立拒绝验证；尚未执行混合程序，不增加公开功能。[契约及复现](docs/NV-A03E0C-C6A-STATIC-MIXED.md#中文说明)。 |
| 存活容量统计性能研究（未合入） | C5L 借用式统计可消除主用例 2,057 次临时外层引用克隆，808 条语义对照一致；主用例及尾部延迟未通过冻结性能门槛，保留原 C5。[实测及判定](docs/NV-A03E0C-C5L-PERFORMANCE.md#中文说明)。 |
| 调度性能研究（未合入） | C5p 借用帧缓存专项正确性通过，但 64 调用用例中位耗时仅降低 1.74%，未达到预先冻结的 3% 门槛；保留 C5 生产实现。[实测及判定](docs/NV-A03E0C-C5P-PERFORMANCE.md#中文说明)。 |
| 有界函数调用统一调度迁移（可选功能） | NV-A03e0c C5：原 typed-host 函数与分支、循环共用一个生产控制调度器；独立对照 244 个实际函数任务，保留调用发生点报价、返回续点、引用寿命及回滚。[契约及复跑](docs/NV-A03E0C-C5-FUNCTION-SWITCH.md#中文说明)。 |
| 有界循环统一调度迁移（可选功能） | NV-A03e0c C4：原 typed-host 循环与原生分支共用执行调度，保持 MAX 资源、次数语义、寄存器寿命、取消及回滚。[契约及复跑](docs/NV-A03E0C-C4-REPEAT-SWITCH.md#中文说明)。 |
| 原生分支统一调度迁移（可选功能） | NV-A03e0c C3：原 CLI/API 与宿主分支切换到同一实际生产控制驱动器，保持原数值、错误与事务契约。[契约及复跑](docs/NV-A03E0C-C3-BRANCH-SWITCH.md#中文说明)。 |
| 统一结构化步进（测试专用） | NV-A03e0c C2：已准入分支采用一个实际执行游标，隔离事务核验原取消、保留及回滚行为；未切换生产入口。[契约及复跑](docs/NV-A03E0C-C2-COMMON-STEP.md#中文说明)。 |
| 类型化控制图静态投影（测试专用） | NV-A03e0c C1：分支、循环和函数共用内部控制图验证表示，保留原计划、逐区域报价、引用与控制边；未改变生产调度。[契约及复跑](docs/NV-A03E0C-C1-STATIC-PROJECTION.md#中文说明)。 |
| 下一阶段：统一混合运行时的一等 CSC（仅设计） | 将规范 CSC 作为不可变输入、循环携带和函数形参，原生 SpMV 在同一调度执行器复用，不稠密化；容量、矩形稀疏模式、原生所有者与事务回滚独立验收。未验收不宣称新计算能力。 |
| 最新总体规划 | [全功能域架构与研发门禁](docs/NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md)：18 个功能域、12 个优先工程场景、P0–P4 五阶段。 |
| 统一结构化控制调度专项规划（仅设计） | [E0c 类型化控制图与调度器](docs/NV-A03E0C-CONTROL-GRAPH.zh-CN.md)：基线冻结后七个逐层门禁，分支、循环、函数依次迁入同一调度器，严格保持旧行为；文档不代表功能已实现。 |
| 性能研究 | [独立计时证据](docs/NUMVERIS-NV00-EVIDENCE.zh-CN.md)：固定的三组小型方阵 CLI 算例，同机新旧版本配对中位速度比的几何均值 2.055463×；不是 MATLAB 对比。 |

</details>

**新增可选 Rust 宿主示例（C7b2）：** `cargo run --locked --offline --release --features runtime-mixed-host-experimental --example typed_mixed_host`。[公开接口与验收](docs/NV-A03E0C-C7B2-PUBLIC-MIXED-HOST.md#中文说明)。 **新增 C7c 规模与计时验证：** `cargo run --locked --offline --release --features runtime-mixed-host-experimental --example typed_mixed_scale -- check --tier core`。[独立复跑和证据](docs/NV-A03E0C-C7C-SCALE-AND-REUSE.md#中文说明)。

**当前研发重心：** 统一原生值模型、可复用执行计划、写时复制、稀疏数据、结构化控制流、有界循环与函数调用帧、阶段间强类型数据绑定和受控数值后端，逐步合并图与物理求解契约。未合入、未验收的候选不列作已实现能力。首页按已验证的源码阶段更新；详见[研发记录](docs/PROGRESS.md)、[主线提交](https://github.com/yuchenmax88-wq/rust-matlab/commits/main/)和[实时 CI](https://github.com/yuchenmax88-wq/rust-matlab/actions)。

![实测 LU 分解复用与重复分解对比，非 MATLAB 对比](docs/assets/numveris-lu-reuse-proof.svg)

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

**[离线运行历史演示](docs/demo/README.md)**，或[下载其单文件 HTML](docs/demo/RUAT.html?raw=1) 后本地打开。[截图来源](docs/demo/PROVENANCE.md)记录对应的公开源码和演示文件。旧 RC 发行包仍可从 Releases 获取作为历史参考；体验新内核请构建当前 main。

## 历史子系统与剩余整合工作

下表横跨旧 RC 与后续研发。新一代主线能力以首页上方概览为准，相关界面和子系统尚未全部迁移到新内核。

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

共享 Rust 编译/执行链接通列优先稠密数据、受检视图和普通 F64 矩阵后端。当前 C3a 默认稠密 `calc` 与 `repl` 共用原生真实资源账本；显式 NVCOO 有界稀疏路径仍是单独迁移范围，另命名实验命令不作回退；历史 RC 发行包保持原状。

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
./target/release/ruat runtime-experimental --profile ordinary-f64-v1 examples/runtime_ordinary.rscript --result P
```

合成算例返回带类型、形状与原始 binary64 位值的列优先结果，以及限定范围的计算收据。[实验运行时说明](docs/runtime-foundation-experimental.md) · [独立 CLI 验收](validation/runtime-foundation-experimental.py)。这是有限原生语法的预览，不代表任意 MATLAB 脚本兼容、速度优势或稳定 API。

[原生执行计划架构与实际性能记录](docs/RUNTIME-NATIVE-PLAN.md)（固定合成算例的新旧版本对拍，不是 MATLAB 性能对拍）。

## 技术架构

![Numveris 架构概念示意：原生命令行、Windows 工作台和离线 WASM，Rust 数值内核、工程数据、结果和独立限定交换](docs/assets/numveris-architecture.svg)

计算核心与使用界面解耦，模型与工作区格式有明确的契约、资源限制和诊断，可选文件交换适配器保持隔离。上图是架构概览，并不代表所有子系统或平台功能已达到完整对等。

## 快速开始

### 1. 历史便携发行包（不再维护）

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

当前源码的标准发行命令行与桌面计算后端采用便携的三级编译优化，不假定特定本机 CPU；离线 WASM 库仍采用体积优化（`release-size`），对外 HTML 与模块路径保持不变。实际 Linux 原生 CLI 矩阵文件读入、编译、资源账本、运算及文件写出完整流程同机对照，三个规模改善1.63–2.14倍，全部结果逐字节一致。原生程序5,092,616字节，离线WASM777,479字节。[证据](validation/native-gemm-performance-baseline/README.md#current-native-release-profile-actual-end-to-end-cli-comparison)。非 MATLAB 或普遍速度结论。

若要构建单文件离线工作台，首次安装 WASM 目标可能需要联网下载，随后执行：

```sh
rustup target add wasm32-unknown-unknown
cargo run --locked --offline --example offline
```

打开 `target/RUAT.html`，构建后的文件可以离线使用。

### 3. 复算两个工程示例

```sh
# 原生源码稠密计算（不需二进制输入），选择结果 Y
./target/release/ruat calc examples/typed-calc.rscript --result Y

# 运行自包含 RC 工程及工程检查
./target/release/ruat project projects/filter.ruat
```

Windows 原生命令行为 `target\release\ruat.exe`。也可参照[公开 RLC 电路演示](docs/demo/README.md#2-复算串联-rlc)。

**Rust 原生同一时刻驱动切换：**[直接事件连续性事务与真实重启证据](docs/NV-NATIVE-MNA-DRIVEN-EVENT.md#中文说明)。不伪造连续根、储能重置、经过时间或命令行事件。

**Rust 原生自适应阈值检测：**[状态守卫接口与真实离散跨越证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD.md#中文说明)。复用同一求解器和回滚边界，不插值虚构事件状态。

**直接运行原生自适应电路：**[二进制/文本命令、示例及显式控制策略](docs/NV-NATIVE-PHYSICS-ADAPTIVE-FILE.md#中文说明)。复用真实驱动节点对齐控制器和 schema4 输出，不生成固定时间计划。

**Rust 直接嵌入原生求解：**[库宿主架构及真实低栈验证](docs/NV-NATIVE-PHYSICS-DIRECT-HOST.md#中文说明)。调用者自己的线程、输出对象，统一数值内核。

**直接编辑原生电路：**[文本格式、运行命令及真实RC/RLC验证](docs/NV-NATIVE-PHYSICS-TEXT.md#中文说明)。与二进制载体共享同一原生求解器。

**运行新原生时间推进求解器**（非历史工程引擎）：参照[完整离线命令与二进制模型格式](docs/NV-NATIVE-PHYSICS-CLI.md#run)。仓库提供真实合成时变RC电路，命令逐行输出真实接受的节点电压或支路电流、显式时间方法及类型化失败凭证，不回退旧求解器。

仓库同时提供[示例](examples/)、[工程](projects/)、[格式文档](docs/FORMAT.md)和[验证用例](validation/)。

## 如何检验项目的能力？

| 证据范围 | 结果 |
| --- | --- |
| **公开 RC：Linux x86-64** | 默认 623 项通过、0 失败、2 忽略；49/49 独立数值验收。独立可选 MAT5 配置 627/0/2。原同机搬移调用通过，22 项固定 Node/WASM 检查通过。 |
| **公开 RC：Windows x64** | 原 12 套原生便携测试通过；同一主机两次独立冷构建及 ZIP 组装逐字节一致。实际 5 V RC 工作流显示 501 个样点、5 ms 末值约 4.96631 V；工作台点值检查通过，固定参考未核验。 |
| **RC 后历史已核验代码（2026-12-28）** | [`09d1811`](https://github.com/yuchenmax88-wq/rust-matlab/commit/09d18114ce29ba1245cab3fbb2b0859e53a62fee)：原生 SPD 条件数启发式估计，Linux/Windows 24 项 CI 全通过。[历史 C7c 实测](docs/NV-A03E0C-C7C-SCALE-AND-REUSE.md#中文说明)仍限定原始源码。 |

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

长期目标是覆盖 MATLAB、Simulink、Simscape 的完整工程工作流，包括原生语言、独立兼容前端、数值库、工具箱、建模图、物理网络、数据交换、桌面以及部署生态。以下是推进顺序，而不是完成百分比。

| 阶段 | 建设重点 | 当前状态 |
| --- | --- | --- |
| P0 | 统一 Value、N 维布局、稀疏表示、可验证 IR 与原生运行计划 | 推进中；已有有限稠密和原生稀疏实验入口 |
| P1 | 写时复制、类型输入、控制流/函数、取消、工程持久化、后端接口 | 待逐项验收；第一项有界 COW 切片 Linux 已核验 |
| P2 | 通用数值算法、可复用分解、FFT、可选高性能后端、规模和资源基线 | 规划 |
| P3 | 统一 MNA/DAE、分层图、多速率/混合事件、通用物理网络 | 规划；保留既有受限场景 |
| P4 | 分版本语言及文件兼容、工具箱、桌面、生态、部署 | 规划；逐场景对照 |

各阶段以[独立门禁与覆盖台账](docs/NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md)为准；任何必选行或依赖缺证均不宣称完整替代。

- [架构底座与可测验收门槛](docs/ARCHITECTURE-GATES.md)
- [长期研发路线图](docs/ROADMAP.md)
- [完整替代目标与验收](docs/REPLACEMENT-ROADMAP.md)
- [总体架构、全功能域和研发监管门禁](docs/NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md)
- [MATLAB 能力覆盖清单](docs/MATLAB-COVERAGE.md)
- 如果发现问题，欢迎[提交 Issue](https://github.com/yuchenmax88-wq/rust-matlab/issues)，附最小复现工程、预期输出、系统及源码或发行版本。

## 许可证

采用 [MIT 许可证](LICENSE)，发行包包含适用的第三方通知。Numveris 为独立项目，与 MathWorks 无从属关系；MATLAB、Simulink 与 Simscape 仅作为文件交换和能力对照的参考。

[外部架构参考：SciRS2 v0.6.7](docs/REFERENCE-SCIRS2-v0.6.7.md)
[稀疏直接求解架构借鉴与分阶段方案](docs/REFERENCE-SPARSE-DIRECT.md#中文说明)
