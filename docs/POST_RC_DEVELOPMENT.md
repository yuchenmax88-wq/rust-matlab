# Post-RC development / RC 后续开发

This main-branch development increment does not replace or modify the `v1.0.0-rc.1` downloadable archives. It is not a new stable release.

- [Native hybrid multirate binding 12](G3_SAMPLED_HYBRID_MULTIRATE.md): one existing native solver combines a bounded set of Shockley junctions, scheduled ideal switches and independently clocked control holds; existing format 1–11 behavior remains explicit. Six independently solved Decimal80 synthetic cases, 18 package variants and 2,712 unique reference rows passed. Capture/replay and late ideal clamp refusal passed. Continuous convergence and broader topology coverage remain separate.
- [Native sampled branch-reading binding 13](G3_SAMPLED_BRANCH_READINGS.md): type and direction checked projection from the accepted shared MNA branch ledger, initially resistor current only; samples the left point before simultaneous updates. Independent Decimal80 comparison of 18 package variants and 2,712 unique reference rows, and targeted capture/replay/admission tests passed.
- [Explicit 2-D reductions](WORKSPACE.md#原生工作区的-sum-和-mean): `sum(A,1)`, `sum(A,2)`, `mean(A,1)` and `mean(A,2)` for finite real/complex data, with the existing exact lane reduction and strict range/transaction contract. Independent rational reference bits and 23 native workspace tests passed. One-argument semantics and existing limits remain unchanged.
- [Standalone MAT7 exact exchange](../exchange/mat7-exact/README.md): explicit export and import of bounded dense 2-D finite real and split-complex binary64 matrices. Python struct/zlib and optional SciPy synthetic bidirectional bitwise checks passed. Stored blocks do not promise compression savings; the shared work cap is enforced without bypass.
- Linux default full quality with the hybrid increment passed 627/0/2 and 49 numerical acceptance checks, native CLI and Node/WASM. The combined optional MAT5 feature passed 631/0/2 and 49/49. The seven standalone exchange gates passed 51/0/15 including existing ignored cases; genuine external witnesses remain separate.
- Subsequent combined Linux development source: default 633 passed, 0 failed, 2 originally ignored; optional MAT5 build 637/0/2; both 49/49 numerical checks. The new axis test uses actual generated WASM and native CLI, comparing 9 variables bitwise and 3 rejected cases with zero network requests (Node simulated DOM, not browser UI). The combined release CLI repeated the v13 synthetic reference and produced identical raw results. The initial combined gate stopped on a test-harness error-channel assumption; the unchanged runtime correctly emitted the CLI's structured error JSON. The corrected harness and full gate passed. Windows CI is a separate verification of the new source.
- This is not a claim of full MATLAB compatibility, performance superiority, Windows GUI qualification, or a new stable release.

---

这批主分支开发源码不修改也不替换 `v1.0.0-rc.1` 下载包，不是稳定正式版。

- [原生混合多速率绑定 v12](G3_SAMPLED_HYBRID_MULTIRATE.md)：复用同一原生求解器组合受限范围的 Shockley 二极管、预设理想开关和独立采样率控制，保持 v1–v11 明确的原行为。6 个独立 Decimal80 合成算例、18 个工程变体、2,712 个唯一参考时刻通过；结果回放及运行后期理想钳位拒绝通过。连续收敛和更广泛拓扑支持仍待验证。
- [原生采样支路读数绑定 v13](G3_SAMPLED_BRANCH_READINGS.md)：复用已验收的统一 MNA 支路读数和类型/方向检查，首阶段只开放电阻电流。同步更新前采样左侧点；18 个工程变体、2,712 个独立 Decimal80 对照行及有向采样/回放/拒绝专项通过。
- [显式二维方向归约](WORKSPACE.md)：有限实数/复数的 `sum(A,1)`、`sum(A,2)`、`mean(A,1)`、`mean(A,2)` 复用原精确累加、舍入、范围拒绝与事务回滚，独立有理数位值参考和 23 项原生工作区专项通过。原单参数语义和资源上限不变。
- [独立 MAT7 精确数据交换](../exchange/mat7-exact/README.md)：限定二维稠密有限实数、分离实虚部复数 binary64 的明确导出和导入。Python struct/zlib 与可选 SciPy 合成双向逐位对照通过；存储 DEFLATE 块不宣称节省体积，共享工作预算不放宽。
- Linux 混合内核默认完整质量门禁 627/0/2，49 项独立数值验收及原生 CLI、Node/WASM 通过。合并候选可选 MAT5 特性 631/0/2、49/49。七个独立交换模块门禁 51/0/15，保留原声明忽略项，真实外部载体需独立验收。
- 后续合并的 Linux 开发源码：默认 633 项通过、0 失败、2 原声明忽略；可选 MAT5 637/0/2；两者均 49/49 数值验收通过。新增 Node 真实 WASM 与原生命令行 9 个变量逐位对照、3 个拒绝场景通过，网络请求为 0（模拟 DOM，不是实际浏览器）。合并后的 release CLI 对 v13 全量合成参考重验，原始结果一致。首次合并门禁因测试脚本错误假定命令行错误输出通道而停止；运行时未改，修正测试脚本后完整门禁通过。Windows CI 仍是独立验证。
- 不宣称全面 MATLAB 兼容或速度优势，不宣称 Windows GUI 已验收，也不是稳定正式版。
