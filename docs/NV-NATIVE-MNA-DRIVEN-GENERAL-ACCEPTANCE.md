# Dynamic V/I/G drive on shared general MNA acceptance (N6a3)

[English](#english) | [简体中文](#简体中文)

## English

The general CSC LU correction and certified terminal acceptance introduced in [N6a2](NV-NATIVE-MNA-GENERAL-ACCEPTANCE.md) now accepts actual immutable native drive programs, including selected independent voltage/current sources and the nonnegative conductance V3 path. The driver is the existing authenticated native drive sampler, not a new numerical solver or a second interpolation implementation.

The host lane explicitly creates its context and same accepted-state authority with `quote_native_mna_driven_general_context_v1` / `create_native_mna_driven_general_context_v1`. It provides `accept_native_mna_driven_general_initial_v1`, `accept_native_mna_driven_general_be_v1`, and `accept_native_mna_driven_general_bdf2_v1`. Nineteen actual metadata roles are accounted for. Given a genuine program, time and authenticated source/history, an accepted operation consumes one exact-knot borrowed sample or one interpolation sample through the shared native sampler; it carries that same sample through correction, terminal canonical CSC certification and strict physical audit. The sample is released before final irreversible publication. The existing shared controller, original-equation audit, source model and lineage remain the same; no duplicated per-device solver or hidden fallback.

A receipt carries actual program/generation/site, sample and completed lower receipts, original source authority and authentic history. An incompatible program, insufficient allocation/work, out-of-bracket sample, floating network, singular or uncertifiable terminal factor and strict physical refusal retain typed actual cause and paid prefix without modifying the previous accepted token. Direction and ultimate terminal certification remain separate actual operations, so a terminal fill refusal can truthfully retain completed correction evidence. This is direct driven Initial/BE/BDF2 only: same-time Event, automated timed roster and a new file/wire proof lane are further integration work. Prior schema7 proof and old drive/open routes are unchanged.

### Independent evidence scope

The independent [Fraction V corpus](../validation/native-mna-driven-general-acceptance-v/README.md), [V/I/G supplement](../validation/native-mna-driven-general-acceptance-v/vig-supplement/README.md) and [R preregistration](../validation/native-mna-driven-general-acceptance-r/R-prereg.md) cover actual exact vs interpolated V/I/G programs and sparse structure changes, non-WCDD BE and BDF2, genuine foreign program identity, physical history, failure/retry, actual single sample and owner lifetime plus paid cancellation. In the one-node V/I/G test the genuine conductance changes 1→0.5→0; the original canonical Jacobian has 3→3→2 nonzeros, and voltage/source-current states [0,0]→[2,0]→[4,2]. The separate 100,000-unknown connected nonsymmetric network has 350,000 devices and 100,001 selected I/G, actual 249,999 nonzeros and 49,999 fill entries, independently scored actual physical powers. This workload is not a general capacity or speed guarantee.

### Local executed gates

Default 1,773 and expanded 1,811 tests, zero failures; 77 explicitly ignored. Fifteen new public/private focused tests passed Debug, optimized O3 and direct optimized 1 MiB (private test-harness O3 without LTO; public and canonical product retain original release LTO). Two independent genuine connected 100,000-unknown validations, including separately executed ignored V scale, and prior N6a1 LU and N6a2 actual MNA scales passed. All 49 acceptance, strict three Clippy settings, actual schema7 400,000 observations, 29 exact prior raw files, recorded WASM/Node and 173 historical raw groups plus actual long schema5/6 passed. Native canonical artifact 8,252,824 bytes under the 9 MiB packaging guard (SHA `dbfc4308b0e4791aefe04315a8f09ff4742dec00296868318462cd70c7fcd39a`). The exact N6a3 source subsequently passed [standard CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53176732633) and [opt-in CI](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53176732645), including the full-LTO private gate.

## 简体中文

本轮把已有独立电压源、电流源、非负电导 V3 的真实驱动程序接入 N6a2 同一通用 CSC 稀疏 LU、MNA 非线性控制及严格终态认证。原有原生采样器只调用一次，真实精确结点或插值样本贯穿修正、最终原始 CSC 分解及物理审计，提交前释放样本所有权。不是另写一套插值器或器件专用求解器。19 项真实资源阶段量化，继续共享既有实际历史、原始方程和物理接受规则。

显式主机入口提供直接 Initial、BE、BDF2，真程序身份及谱系必须匹配。失败区别程序身份不符、越界采样、资源不足、浮置、真实奇异、保守不可证明和严格物理拒绝；返回真实已完成及已授权前缀，不会伪造终态证明或改动上一接受态。独立 V/I/G 小算例真实电导从1→0.5→0，原CSC非零元3→3→2，状态[0,0]→[2,0]→[4,2]；两套真实十万未知量连接动态电路含35万器件、100001选定I/G、249999非零元和49999实际填充。具体规模通过不等于任意大规模或超过MATLAB的承诺。下一步保持同一后端接入同刻Event、自动计划和新的广义证明文件接口，不冒充现有schema7。

### 实测

默认1,773、扩展1,811项测试零失败，77项明确忽略。15项新增公开/私有专项通过Debug/O3/直接优化版1MiB（私有测试编译O3但不启用LTO；正式产品与公开验收保持原发布LTO配置），独立V/R两套真实十万未知量连接电路（V忽略大型单独实测），及此前独立稀疏LU和通用MNA十万规模通过。49验收、三套严格Clippy、schema7实际40万观测与29份旧原始文件逐字节、WASM/Node、173组历史原始输出及长schema5/6通过。原生构建产物8,252,824字节，符合9MiB包装限制；对应N6a3源码远端标准和扩展CI均已通过，含完整LTO私有门禁。
