# Current architecture decision: one engine, one forward development target
2026-12-28 · Owner-approved scope change · [中文](#中文决议)

**Decision.** The old version is abandoned as a maintenance and compatibility target. There are no users requiring a compatibility bridge to that prerelease. Do not preserve obsolete implementations, CLI/file semantics, exact artifact bytes, internal tariffs, resource receipt numbers or poll counts merely because a historical test expects them. Historical Git commits and RC remain records of previous experiments, not the development target or a supported release. Formal renaming to Numveris waits until the core foundation is fully accepted. This is a forward-only architecture decision, not a claim of complete new functionality.

## One current user-visible engine

- Make the current typed Value/array/sparse runtime the single primary execution system and route the actual user-facing calculation entry through it. Use one value, storage and diagnostic model across CLI, project/workspace, visualization and extensions. While a dependent domain still needs an old component, classify it as a tracked migration blocker, not a compatibility promise or a second maintained calculation engine.
- Remove the old implementation and its obsolete tests when the replacement is integrated and validated. Do not silently fall back to the old interpreter when the current runtime rejects an input. An unsupported capability must be explicitly diagnosed. Reusable mathematics can be retained if it serves the new engine and passes its current independent tests; legacy provenance itself neither requires retention nor forbids reuse.
- Native-language control flow, functions and engineering semantics grow through the same parser/IR/VM rather than parallel runtimes. MATLAB-style file/semantic interchange must map into this same engine where supported; no claim of arbitrary MATLAB code execution or ecosystem equivalence.

## Accuracy, resources and scale

Ordinary efficient IEEE binary64 is the default numerical target. Reproducible or certified arithmetic is an explicit profile when it supplies a useful stronger guarantee, not a global tax. Use independent numerical references, scaled error, residuals and conditioning rather than demanding old bit patterns from a different algorithm. Bitwise demands are reserved for intentionally exact contracts (serialization, reproducible profiles, specified primitive rounding), not unrelated optimization choices.

Actual capacity, shape representation, mathematical conditions, fill, memory/OS constraints, selected project limits, cancellation and work budgets define admission. No arbitrary universal legacy size ceiling. Logical work credits bound admitted computation, not process RSS or wall time; measure actual memory and performance separately. Batch bounded work admission on large loops rather than a mutex for each arithmetic action. Version the current resource policy when its algorithm changes. Unknown hardware capacity is not unlimited, and explicit finite supervised budgets remain available.

## Acceptance, not architecture freeze

- Preserve independent mathematical oracles, real-data/synthetic-reference provenance, appropriate tolerances, input invariants, resource cap safety, ownership, cancellation, rollback and transactional publication.
- Supersede exact legacy ELF/output/tariff/diagnostic ordering tests when the relevant implementation or contract is deliberately retired. Test the new contract for documented behavior; obsolete implementation-specific counts must not obstruct a correct algorithm replacement. Reproduce current work and actual capacity evidence; do not falsify tests, loosen tolerance just to pass, or silently mask numerical faults.
- Gate the actual user entry, representative combinations, and real scales. A private synthetic resource or algorithm prototype proves only its stated scope. A GUI must exercise the same shared engine and drawing model; duplicated front-end logic should be retired rather than maintained in parallel.
- A plugin/toolbox and data library may have its own versioned distribution after a stable interface is proven; GitHub is the distribution channel, not an implicit runtime ABI. No unverified dependencies, external correctness claims or same-machine performance advantage until measured fairly.
- Publish verified stages to main with honest English and Chinese documentation. No formal stable release or name change before the foundation acceptance gates.

The current measured milestone is generic native CSC matrix–vector computation at 1M and 10M order plus actual grouped-resource and Linux observation infrastructure. Full symbolic/factor/solve through the scalable context, consistent language coverage and model composition are not yet established. Further development is judged by new capabilities and reliable engineering outcomes, not preservation of old designs.

## 中文决议

**唯一开发目标是当前新版本。** 旧版全面退出维护和兼容目标，不再为了旧语法、接口、固定数值、旧制品字节、记账数字或轮询次数保留旧设计。旧 Git 历史和 RC 仅为历史证明，不维护、不作为兼容基准。暂不正式改名，等底层完整验收再启用 Numveris。

1. **统一引擎**：当前类型化值、N 维数组、稀疏存储、诊断、parser/IR/VM 作为唯一主线，实际用户 calc 接入同一内核。模型、工程、GUI、工具箱最终共用；旧解释器不是回退路径。未实现能力明确拒绝，不能拿研究接口冒充用户能力。尚未迁移的域是阻塞项，而不是延长双引擎寿命的理由。适用于新架构且独立验证的成熟算法可复用。
2. **默认高效普通浮点**：普通 IEEE F64 是默认性能目标，严格复现/认证为明确可选配置。对照独立参考，核对误差、残差、条件数；不把旧算法的逐位结果当作所有新算法的唯一标准。真正精确的规范仍逐位核对。
3. **真实资源**：只受数值表示、数学条件、复杂度、实际资源、明确项目预算及安全准入约束。不保留无关旧矩阵/FFT 固定上限。逻辑 work credit 不等于 CPU 时间和物理内存；分别测量。大循环用有界批次进行真实资源准入，不为每个动作反复加全局锁。换算法允许版本化资源定价；未知容量绝不假称无限。
4. **语义验收**：独立正确性、结构不变量、归属、真实内存容量、并发、取消、回滚、错误明确、实际用户入口与跨组合工程场景必须通过。可退休与被替换设计绑定的旧精确制品/记账断言，不退休数学、安全和现行契约。不准改预期来掩盖错误，不准用合成空壳宣称实际能力。
5. **工程收敛**：统一工作台与绘图协议，按实际用户能力逐步移除旧代码，工具箱、数据库和模型库在稳定模块接口完成后可独立更新。保持离线运行与依赖审核。验证完成后上传 main 的中英文说明；没有新核心的完整验收就不宣称正式版或 MATLAB 全面替代。

当前真实百万/千万阶 CSC 乘法和组资源机制已有证据；更大规模通用符号分析、分解、求解、工作台和物理模型仍有待底层接通。以新的真实能力和严谨结果推进，不以旧测试的形式阻挡改进。

