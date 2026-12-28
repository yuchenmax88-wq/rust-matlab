# Actual native resource-context sparse LLᵀ solve (S4)

Default scalable feature now includes the existing sparse LLᵀ solve feature. S4 provides `JobBudgetV1::solve_sparse_llt` and typed host `PinnedNativeDenseV1::solve_sparse_llt` with original-coordinate output, one genuine native F64 output owner, shared generic triangular arithmetic for compact and wide indices, multiple RHS, explicit finite resources and cancellation. It validates same-context/job authority, actual factor/source/plan and immutable native RHS; no extra gather or n-sized scratch; no partial published output on failure. The native bridge returns the same actual owner after commit. This is a generic finite ordinary-F64 SPD path, not indefinite MNA/DAE, arbitrary fill, full source-language sparse dispatch, or MATLAB comparison. No new dependency.

Independent V: 24 synthetic cases across both index widths, 48 actual attempts (22 success, 26 explicit refusal), independent scoring of original-coordinate solution/residual/energy and digest. R independent official fat-LTO 7/7 including lock/resource instrumentation, six non-invasive portable resource tests integrated. [Reproduce](../validation/context-llt-solve-v1/README.md). Separate actual large tests remain ignored in routine CI and must be supervised with explicit finite numerical/work/address caps and sufficient observed host headroom.

| Actual complete diagonal solve | 1M | 10M |
|---|---:|---:|
| Numeric logical peak B | 68,000,016 | 680,000,016 |
| Kernel solve elapsed | 0.176 s | 2.002 s |
| Supervised child wall | 1.7621 s | 18.6105 s |
| Authorized solve actions | 5,000,000 | 50,000,000 |
| Independent residual | 0 | 0 |

10M uses actual 80,000,000-byte RHS and actual 80,000,000-byte output, no hidden n-sized gather. Total work756,674,992, 12,208 refills and two solve barriers, independent actual energy16=999,999,950. Child address cap1,932,525,568 bytes, RSS665,988 KiB, explicit numeric budget1,073,741,824 bytes/work2,000,000,000; cgroup limit unknown. This is explicit controlled admission, not positive automatic hardware capture. The separate 100,003-order band case uses two RHS, actual peak13,600,372 bytes, solve48 ms, residual1.77635683940025046e-15; checks real non-diagonal structure/solution; large diagonal evidence cannot be extrapolated to arbitrary 10M fill. No performance ratio or platform parity implied.

## 中文说明

默认可扩展功能依赖现有稀疏 LLᵀ 求解功能。S4 在真实资源账本内复用已有因子，原始坐标结果、多右端、仅一个真实 F64 输出所有者，两种索引宽度统一三角计算，不新增 n 规模 gather 或临时向量。源/结构计划/因子/RHS 与同一任务真实 Pin 权限校验，明确额度和取消，拒绝不发布结果；宿主只封装已经提交的真实输出所有者。此为普通有限 F64 SPD 通用路径，不是任意不定 MNA/DAE、任意填充或完整脚本语言稀疏分派，不声称 MATLAB 性能或等效。无新依赖。

独立 V 双位宽24种合成例，48次真实请求（22成功、26明确拒绝），独立核对原坐标解、残差、能量、摘要；独立 R 官方优化7/7，六项无侵入资源测试进入主线。真实监督完整百万/千万阶对角求解，百万逻辑峰68,000,016字节、求解0.176秒、子进程1.7621秒；千万逻辑峰680,000,016字节、求解2.002秒、子进程18.6105秒，真实 RHS 和输出各80,000,000字节、授权5000万动作，独立残差0、能量16缩放值999,999,950。千万阶RSS峰665,988 KiB，显式地址上限1,932,525,568字节，数值预算1,073,741,824字节、工作20亿，cgroup未知，不代表自动硬件准入。另有真实100,003阶非对角带状双右端例，逻辑峰13,600,372字节、求解48 ms、独立残差1.77635683940025046e-15；不可将对角实测外推至任意千万阶填充。大型监督测试不在常规 CI 自动运行。

Current integrated Linux combined actual tests: **1,035 passed, 0 failed, 19 ignored**; strict formatting and all-target Clippy passed. Current integrated independent S3 and S4 tests replayed, scoring all 35 and 22 successful raw factor/solution cases exactly. Remaining large ignored tests require separate supervision; actual scale above is from that independent proof and not routine CI. 当前联合实测1,035通过、0失败、19忽略，严格格式和Clippy通过；当前实际 S3 S4 独立重放35与22项成功原始数值词精确。无 Windows/MATLAB 验证结论。

## Current integrated acceptance

Current default full test passed 1,026 / 0 failed / 19 ignored; combined current scalable/native/sparse/observation features passed 1,035 / 0 failed / 19 ignored. Ignored are explicitly supervised large-scale tests. Strict default/combined Clippy, formatting, no-default all-target check and current actual optimized CLI 38 native + 53 typed + 3 cap checks pass; independent optimized S3 and S4 raw solution/factor scorers 35/35 and 22/22 respectively. No legacy compatibility requirement; correctness and current safety gates retained. Cross-platform CI is separate.

**当前集成验收：** 默认1,026/0/19、组合1,035/0/19，忽略项为明确独立监督的大规模测试。严格默认/组合 Clippy 与格式、无默认 all-target 检查通过，正式优化库436/0/6，资源与事务定向25/25，当前优化 CLI 原生38+类型化53+容量3、S3/S4 实际独立原始结果核对35/35与22/22通过。旧版不再作为兼容门槛，保留现行数学与真实资源安全验证。跨平台 CI 单独确认。
