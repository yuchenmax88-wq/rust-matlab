# Post-RC development / RC 后续开发

This main-branch development increment does not replace or modify the `v1.0.0-rc.1` downloadable archives. It is not a new stable release.

- [Native hybrid multirate binding 12](G3_SAMPLED_HYBRID_MULTIRATE.md): one existing native solver combines a bounded set of Shockley junctions, scheduled ideal switches and independently clocked control holds; existing format 1–11 behavior remains explicit. Six independently solved Decimal80 synthetic cases, 18 package variants and 2,712 unique reference rows passed. Capture/replay and late ideal clamp refusal passed. Continuous convergence and broader topology coverage remain separate.
- [Standalone MAT7 exact exchange](../exchange/mat7-exact/README.md): explicit export and import of bounded dense 2-D finite real and split-complex binary64 matrices. Python struct/zlib and optional SciPy synthetic bidirectional bitwise checks passed. Stored blocks do not promise compression savings; the shared work cap is enforced without bypass.
- Linux default full quality with the hybrid increment passed 627/0/2 and 49 numerical acceptance checks, native CLI and Node/WASM. The combined optional MAT5 feature passed 631/0/2 and 49/49. The seven standalone exchange gates passed 51/0/15 including existing ignored cases; genuine external witnesses remain separate.
- This is not a claim of full MATLAB compatibility, performance superiority, Windows GUI qualification, or a new stable release.

---

这批主分支开发源码不修改也不替换 `v1.0.0-rc.1` 下载包，不是稳定正式版。

- [原生混合多速率绑定 v12](G3_SAMPLED_HYBRID_MULTIRATE.md)：复用同一原生求解器组合受限范围的 Shockley 二极管、预设理想开关和独立采样率控制，保持 v1–v11 明确的原行为。6 个独立 Decimal80 合成算例、18 个工程变体、2,712 个唯一参考时刻通过；结果回放及运行后期理想钳位拒绝通过。连续收敛和更广泛拓扑支持仍待验证。
- [独立 MAT7 精确数据交换](../exchange/mat7-exact/README.md)：限定二维稠密有限实数、分离实虚部复数 binary64 的明确导出和导入。Python struct/zlib 与可选 SciPy 合成双向逐位对照通过；存储 DEFLATE 块不宣称节省体积，共享工作预算不放宽。
- Linux 混合内核默认完整质量门禁 627/0/2，49 项独立数值验收及原生 CLI、Node/WASM 通过。合并候选可选 MAT5 特性 631/0/2、49/49。七个独立交换模块门禁 51/0/15，保留原声明忽略项，真实外部载体需独立验收。
- 不宣称全面 MATLAB 兼容或速度优势，不宣称 Windows GUI 已验收，也不是稳定正式版。
