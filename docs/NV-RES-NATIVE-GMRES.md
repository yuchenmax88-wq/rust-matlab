# Native resource-managed restarted GMRES

## Current scope

The current scalable host API adds ordinary binary64 restarted GMRES for a
positive-order square, finite canonical CSC matrix and one genuine pinned F64
right-hand side. Unlike LLᵀ, GMRES can operate on nonsymmetric and indefinite
matrices, but it is **not** guaranteed to converge and does not certify matrix
rank or uniqueness. It starts at +0, uses two-pass modified Gram–Schmidt,
scaled norms, Givens rotations and explicit restart/iteration/orthogonality/
breakdown/pivot policies. Success requires a freshly recomputed residual, not
merely the internal Hessenberg residual estimate. There is no automatic
fallback, dense conversion, direct-factorization claim, or default CLI solver
entrypoint in this increment.

`JobBudgetV1::gmres_csc(&matrix, &rhs, policy, &cancel)` is available with
`runtime-scalable-value-experimental`. The matrix view and RHS must be
authorized by the exact same job. One new F64 output owner and one private F64
scratch allocation are admitted together, with actual native capacities
accounted before numerical use. For order `n`, restart `m`, and stored
nonzeros `M`, scratch holds
`S=(m+2)n+m(m+1)+4m+1` words; output holds `n` words. No iteration-sized
owner creation occurs, and CSC multiplication shares the existing sparse
traversal. The initial work floor is `S+7n+8M+3`; subsequent work uses
finite, dynamically checked prepayment. Unused prepaid credits are not
refunded. Physical scratch removal precedes scalar capacity release and
final output publication. Numerical failure and cancellation before commit
discard the output and scratch while keeping already incurred work charged.

## Evidence (isolated Linux, current native GMRES implementation)

Independent R gate: seven optimized tests including actual native capacities,
same-owner aliasing, two-allocation rollback, cap and dynamic competing-work
refusal, 102 cancellation cut points, true output identity and scratch
release, native pressure admission and actual bounded refill locks. Six
portable R tests are included in the repository. The seventh was an
independent instrumentation-only proof of actual lock admission, not product
telemetry. Independent V gate: 11 expected-success and 3 expected-refusal
systems with rational manufactured data, plus independent policy/cap tests;
maximum exact-rational relative residual among successful nonzero-RHS cases
was 2.82935e-11 (test tolerance 2^-35). Small examples include nonsymmetric,
indefinite, singular-consistent and restarted cases. Neither passing a true
residual nor convergence implies a small forward error for ill-conditioned
systems.

Integrated with current shared GEMM/stream context: strict all-target union
Clippy, optimized six portable R tests, five E tests and two independent
V tests passed. The current observed metadata role bounds are 2,504 / 5,408 /
3,656 logical bytes, within the existing 8,192-byte context envelope.
Current complete Linux combined suite: 1,068 passed, 0 failed, 22 ignored;
default suite 1,059 passed, 0 failed, 22 ignored; optimized combined library
463 passed, 0 failed, 6 ignored. Ignored tests include opt-in large cases.
No GitHub CI outcome for this new integration is inferred from local runs.

Actual supervised large synthetic runs of the current independent numerical
test executable:

| Structure | order | nonzeros | restart | iterations | independent relative residual | logical numeric peak B | solve phase | child max RSS KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Nonsymmetric band | 100,003 | 300,007 | 3 | 18 | 1.2776622e-11 | 11,200,512 | 376 ms | 12,672 |
| Diagonal | 1,000,000 | 1,000,000 | 1 | 1 | 0 | 64,000,064 | 299 ms | 64,248 |
| Diagonal | 10,000,000 | 10,000,000 | 1 | 1 | 0 | 640,000,064 | 2.419 s | 626,668 |

The 10M run used a genuine 80,000,000-byte output, 240,000,056-byte scratch,
510,000,027 authorized solve credits, and 510,002,702 prepaid credits. Every
output word and independent residual matched the manufactured truth; all
native owners were reclaimed. Total child wall time was 3.208 s. The
non-diagonal case exercises repeated Krylov restart and had maximum absolute
solution error 1.57279e-11. All three had explicit 1 GiB numeric and 2B work
caps, and a separate 1,843 MiB child address limit. Observed host available
memory was checked before each child; cgroup-effective limits were unknown.
Logical numeric bytes and actual process RSS are distinct observations.
Times are single isolated observations, not comparative speed claims.

## Reproduce

See [independent validation](../validation/native-gmres-v1/README.md).
Small numerical/resource gates run in the opt-in quality workflow. The
Linux supervised scale workflow is dispatch-only and executes the three
ignored test cases serially, under separate child address-space and time
limits. Insufficient observed host headroom refuses the run.

This establishes actual generic sparse iterative solve capability, including
one structured nonsymmetric system of 100,003 unknowns and one 10M diagonal
case. It does not establish convergence for arbitrary systems, a scalable
MNA assembly/DAE engine, preconditioned GMRES, or MATLAB equivalence.

## 中文说明

新增真实资源托管的重启 GMRES 宿主接口：接受正阶方形规范 CSC 稀疏矩阵和
同一 Job 的 F64 右端；可处理非对称、不定矩阵，但不承诺任意系统收敛或唯一解。
采用双遍修正 Gram–Schmidt、Givens 旋转及显式重启/迭代/容差策略，成功必须
通过重新计算的真实残差，不能用内部估计代替。输出和临时区真实聚合准入，
按实际容量计账，临时区物理释放后原子发布输出；失败或取消不返回伪解。
不增加另一套稀疏乘法或密集回退。

独立资源 7 项（其中 6 项可移植测试）、102 个实际取消点通过；
独立数值 11 成功/3 正确拒绝通过。真实非对称带状 100,003 阶 300,007
非零项，重启3，18次迭代，独立相对残差约 1.278e-11，求解376ms。
真实百万与千万阶对角矩阵逐项解正确、残差0；千万阶数值逻辑峰
640,000,064 字节，实际进程最大 RSS 626,668 KiB，求解2.419秒，
子进程总耗时3.208秒。以上为独立 Linux 单次受监管合成验证，
不能外推为任意千万阶系统收敛、通用 MNA/DAE 或 MATLAB 性能对比。
