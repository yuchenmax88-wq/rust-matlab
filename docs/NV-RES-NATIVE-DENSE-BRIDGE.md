# Native resource-backed Dense host bridge
[中文说明](#中文说明)

The existing Rust Value/Dense/Shape model supports an experimental by-value host carrier backed by a genuine tracked F64 owner. The host bridge accepts positive rank-two full canonical finite F64, actual same-context job pins, one-based column-major point access, same-count zero-copy reshape and ordinary native scalar scale. Actual source owner capacity, including spare capacity, is retained and charged; no numeric copy to an untracked legacy Vec, no new numerical allocator or interpreter, no composite Arc. Raw legacy views/refusals are explicit; no fallback.

Independent V three public tests including actual nonconstant 100,003-axis extent, exact numerical words and energy, same-source reshape identity, cross-job reuse and resource refusals. E public three plus private Value legacy-refusal passed; actual nonconstant 200,002 values shape [100001,2] → [2,100001], same owner/pointer, exact finite scale−2 including signed zeros; actual source/output capacities 1,600,016 bytes each, native peak 3,200,032 bytes and work800,008. This is native host proof, not evidence that default calc handles these dimensions, arbitrary rank-N, strided views, generic large linear algebra or MATLAB compatibility. The independent 1M recipe is reference data only.

Run the independent synthetic fixture with the scalable feature and see validation/native-dense-v1. No network dependency. Next integrate this same carrier into primary typed calc, not another interpreter.

## 中文说明

现有 Value/Dense/Shape 模型已支持可选原生资源托管 F64 宿主载体：仅正轴二维规范有限 F64，真实任务 Pin，一基列主序索引，同元素数零复制重塑，共用既有原生标量乘；按实际原生所有者容量计费，含备用容量。不复制为不受账本约束的旧 Vec，不建新数值分配器、解释器或组合 Arc。

独立 V 公开三组测试通过，包括真实100,003轴非恒定输入、精确数值与能量、源所有者身份、跨任务复用、资源拒绝。E 实际200,002元素 [100001,2] → [2,100001] 同所有者同指针重塑，有限缩放−2逐位核对含有符号零，源/输出实际容量各1,600,016字节、数值逻辑峰值3,200,032字节，工作800,008额度。当前证明的是原生宿主桥，不宣称默认 calc 已支持上述规模、任意N维或步幅、通用大规模矩阵求解、MATLAB 兼容；独立百万参考配方不是实测百万形状。下一阶段将同一载体接入主类型化计算入口，而不是另造解释器。

**Subsequent integration / 后续接入：** This bridge is now used by the explicit native file-backed Dense mode in the default CLI; see [typed calc](TYPED-CALC.md#native-dense-calculation-explicit-resource-context). The historical host proof above is distinct from that new CLI's independent 38-case validation. 普通旧边界不自动扩张；默认 CLI 显式原生文件模式现复用此桥接，而非另一解释器，独立38项 CLI 验证见上方链接。
