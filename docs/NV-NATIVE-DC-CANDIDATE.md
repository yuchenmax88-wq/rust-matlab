# Native linear DC foundations — staged evidence, not a release claim

[中文说明](#中文说明)

This source-only forward merge combines the latest current resource runtime
with independently verified native physics compilation and solve gates. Current integrated Linux checks passed below; this is not a release or
a MATLAB/Simscape parity claim. New remote CI has not yet been run.

## Bounded parsed DC bridge (V1)

Ordinary parsed v2 R/V/I and sufficiently proven VCCS models use the
existing common physical stamps, original row normalization, actual native
CSC and F64 owners and the one native restarted GMRES solver. The private
checked GMRES seam allows original componentwise residual, KCL and signed
power audit **before** final native solution publication. A failure does
not expose any solution pin. The sufficient comparison-matrix and voltage
forest check concerns the represented stamped system; this is neither exact
decimal/symbolic uniqueness nor a general active circuit criterion.

The parsed models retain their existing bounds (32 nonreference nodes, 96
elements, 16 independent sources, 128 unknowns). Existing host-side parsing
and bounded assembly memory is not represented as native ledger capacity;
the actual solver ingress, workspace, result and staged work are tracked.
Isolated E tests: six public physical cases, five GMRES regression cases,
one actual private audit-before-commit check, strict Clippy. Independent
resource R actual 6/6 passed. Independent V: 8 successful physical
solutions and 6 refusals, maximum solution absolute error
1.7763568394002505e-15 and exact-reference componentwise residual
3.3306690738754736e-16. Current integrated build remains a separate gate.
Public independent fixtures are in validation/native-dc-v1; proof SHA256
(V) fa10d39991a4acbdea76ad97eb3a87148c8b5c952747f54b67978a996547a4ff,
(R) d8a2a8b718a4c71ad8952ad1ed7dc31f256c24826d798b6df2a88f5567e8c2a6.

## Dynamic native equation compilation (D1)

`JobBudgetV1::compile_linear_dc_v2` accepts actual same-job immutable native
topology and F64 SI parameters (5 words/device: kind, from, to, sense+,
sense−; kind0 R,1 V,2 I,3 VCCS; nonvoltage-sense fields are MAX/MAX).
Node indices 0..nodes−1, ground=nodes. Branch current columns follow
nonreference nodes in independent-voltage record order. It invokes the
same extracted linear-device stamp body as the parsed model, does not copy
topology or introduce another parser/physics formula. No compile-time
node/element count ceiling in this typed API; actual representation,
context/job work and resident capacities still apply.

Actual private residual/zero-state buffers and Count/Emit terms are
metered; in-place ordinal heapsort has bounded paid cancellation, actual
unique CSC nonzeros determine final admission. Shared stamp-loss check is
fixed 64*EPS relative to represented magnitude, independent of model size;
it bounds already-rounded additions, not exact primitive formulas.
Uncertain zero cancellation refuses rather than silently dropping it.
Output CSC pointer, row index, values and RHS are four atomic native pins;
scratch is released before publication and true source pins retained by
borrow. The existing canonical validation can verify the published view.

RHS is specifically b = IEEE binary64 unary negation of the represented
F(0), using the original ordered stamp arithmetic at actual +0 state.
Represented +0 becomes −0; it is not canonicalized to +0. CSC explicit zero
entries are removed only after the coordinate uncertainty check.

Isolated final E: strict Clippy, 3 public compact compilation tests, 1
actual private sort cancellation/four-pointer atomic commit, 6 parsed DC
regressions. Independent V: 9 exact compiled structures, 29 RHS values,
67 term calls and 11 invalid topology refusals, including independently
checked signed zeros. Independent R actual 6/6 and 300 real cancellation cuts passed,
including all three real group admissions, actual-capacity topup, zero-byte
owners, and actual pointer/atomic publication. An independently supervised
actual band equation compilation also passed: 100,003 nodes, 300,008 devices,
500,011 emitted terms, 300,007 canonical CSC nonzeros; every structure/value/RHS
word matched, source/outputs retained by real owners and released. Native
ledger peak 52,001,264 bytes; final source+output retained 20,800,552 bytes.
Compile elapsed 372 ms; whole child wall 0.471422 s, child max RSS 52,444 KiB,
authorized 54,283,125 / prepaid 54,283,945 work credits. Child AS limit
768 MiB, numeric cap 256 MiB, work cap 2 billion. This was a supervised
single synthetic **equation compilation**, not solve or cross-product speed
comparison, and is not a hardware-independent performance guarantee.
The case remains ignored in default automated runs. Public fixtures:
validation/native-dc-compile-v2. Complete proof SHA256 (R)
a5454003136cf1b05dffb33b2f1fc1815a65755d9d528dda2aec850b7c09d642,
(V) 2c2d45c3a19b23e528da7c4010be40f8b8f545eb402803d04b64a7b90cfb956c.
Current Linux integrated compact D1 verification also passes; cross-platform CI pending.

## D2 isolated actual small evidence

Exact isolated E freeze 45aa4972d98e43d0f3798a6bebccc257973c0ceb828c141d878fdaa323d4ce4e:
strict Clippy, 4 actual dynamic DC public tests, 14 relevant compact
D1/parsed-DC/GMRES tests, and one actual private normalized-pair
cancel/physical audit rollback/postcommit hook passed. Mixed non-diagonal
4x4 R/V/I case: node voltages 10 V and 12 V, oriented source currents
−7 A and −4 A, KCL 8.881784197001252e−16 A and signed power balance
1.7763568394002505e−15 W. Source and resistor power both 90 W.
Actual native total resident peak 1328 B; cap1327 genuinely refuses the
audit group admission, all temporary D2 owners released. Nonsymmetric
VCCS, tiny signal, singular/unknown proof and false convergence refusal
verified. Nested fixed metadata proof [3296,4560,7416] under8192.
The isolated small E gate itself did not solve a larger system; the independent V scale gate below did.

The candidate includes actual same-job source and equation ownership,
original coefficient normalization without erasure, sufficient
represented-matrix uniqueness, shared checked GMRES, and original
componentwise/KCL/power audit before physical output commit. Separate
rank/normalization, GMRES and audit work receipts remain genuine and
cumulative. The claim is restricted to represented original stamped
linear DC uniqueness, not exact-decimal symbolic or interval proof.

## Independent D2 numerical and resource evidence

Independent V R3: 8 actual solutions and 7 exact refusals (2/2 test
functions); max original exact-rational componentwise residual 3.33e-16 and
max absolute solution error 8.88e-16. The exact-zero forward-component
bound is derived independently using the exact rational inverse and source
scales, not fitted to candidate results; unchanged nonzero and signed-power
expectations and tighter residual premises apply. Independent R: 6/6
optimized tests, strict Clippy, four actual successful electrical decks
including a pure voltage source, seven rank/normalization refusals,17 cancel
cuts, true resource/pressure boundary and physical precommit rollback.
One-node peak 288 B, exact cap 12596 work units vs 12595 refusal; normalized
internal pair atomic only, no output before physical audit. Both independent
public synthetic reference suites are retained unchanged.

Supervised Linux V actual manufactured nonsymmetric dynamic DC network:
100,003 ordinary nodes,400,010 devices,600,013 Jacobian stamp calls,
300,007 CSC nonzeros. 26 GMRES iterations; independent original relative
residual 8.4925365e-16, max absolute residual 7.5495e-15, max solution
absolute error 3.5527e-15; KCL 7.9936e-15 A, signed power balance
2.2871e-14 W. Exact source delivered 667196.921875 W, resistor absorbed
600008.59375 W, controlled absorbed 67188.328125 W. All original topology,
parameter, CSC and RHS words re-read bit-exact after solution. Actual
native resident peak 62,401,472 B, work 283,234,367, equation compile
611 ms, solve 744 ms, child 1.372 s / max RSS 62,864 KiB.
Finite supervised limits: child AS1843MiB, logical numeric1GiB, work4B,
payload64MiB; a single synthetic topology, not arbitrary convergence,
a cross-device benchmark or MATLAB comparison.

Independent R complete proof SHA256
5c21091274f014a64ae94c6702fef5e2dc4ba039c97298a4d678b7af81807d71.
Independent V complete proof SHA256
4457f73e06bb7c28c3925b423242f72c89097030d8f85b87af72432a35db4f82;
actual medium log SHA256
99117c83842ff94594cc1095a3d1ba9aaa494e77c6288bee933f34332f212cba.
Portable reference paths and reruns: [D2 V](../validation/native-dc-solve-v2/README.md),
[D2 R](../validation/native-dc-solve-v2/resource-r/README.md).
The opt-in CI small gate regenerates six public reference groups with
explicit binary LF and scores serial raw actual transcripts; the optional
ignored medium run remains separately supervised.

## Next gate

Current integrated Linux gate on exact ce9e167 parent: default full
1115/0/25; explicit union (default plus runtime-lu-condition-experimental,
runtime-linux-resource-observation-experimental)1149/0/25; optimized
shared library512/0/6 plus actual physical E/V19/0/2, strict all-target
union/no-default Clippy and fmt pass. Same official default optimized ELF
SHA256 be950792276b2c130055573aea10566a3a778b92ea1f0e196ec1bda3fbb5b9b6:
current public calc projections183/183 and REPL12/12 sessions49 records.
Six public reference groups regenerate byte-exact. Exact named serial
terse physical numerical tests and separate full V2/2 ensure complete
raw independent scorer records; no expected or arithmetic changes.
Fresh cross-platform CI remains pending. Scope is the four common ordinary finite
R/V/I/VCCS stamps and sufficient represented-matrix uniqueness, true
original componentwise/KCL/power audit, not complete device coverage,
arbitrary MNA/DAE, transient/nonlinear, general rank or hardware-independent
scale.

## 中文说明

本页是源代码向当前统一资源运行时的合并候选说明，不是正式发行记录。
V1 复用原有解析电路、真实 CSC/F64 资源和同一原生 GMRES，输出提交前
必须经过原始物理方程、KCL 与带符号功率校验。原有解析器规模及宿主
组装内存边界仍在；数值求解真实账本已核验，不等于全流程无界资源。
唯一性充分条件只针对已表示的原始印章矩阵，不是精确十进制符号证明。

D1 原生接口使用真实同任务的类型化拓扑与 SI 参数，复用同一元件印章，
按真实非零数及资源准入生成四个原生 CSC/RHS 所有者；不设固定节点、
元件数上限，但仍受可表示性及用户硬件/显式工作预算限制。RHS 严格是
已表示 F(0) 的 IEEE 取反，+0 变为 −0，不擅自规范化零符号。
V1 独立数值验证 8 个正例、6 个拒绝，独立资源 6/6 通过。
D1 小型独立验证和真实资源 6/6、300 个取消切点均通过；监督下实际
编译 100,003 节点、300,008 元件、500,011 印章项、300,007 个 CSC
非零项，全部结构/数值/RHS 核对一致。真实账本峰值 52,001,264 B，
编译 372 ms、子进程 0.471 s（单次合成方程编译）；并非求解性能，
D1 本身不包含物理解算，亦不宣称优于 MATLAB。当前 Linux 集成已通过。

D2 隔离小型 E 实测已完成；独立 V 8 个解、7 项拒绝，精确原始方程
分量残差最大 3.33e−16，解绝对误差最大 8.88e−16。独立 R 6/6，
17 个实际取消切点、真实资源边界与原始物理审计前回滚通过。
监督下实际编译和求解 100,003 节点、400,010 元件、600,013 印章项、
300,007 CSC 非零项的非对称线性 DC 网络，迭代 26 次；独立原始相对
残差 8.4925e−16，最大解误差 3.5527e−15，KCL 7.9936e−15 A，
功率平衡误差 2.2871e−14 W；原始拓扑、参数及 CSC/RHS 逐字复核未变。
真实账本峰值 62,401,472 B，工作计数 283,234,367，编译 611 ms，
求解 744 ms，子进程 1.372 s、RSS 62,864 KiB。仅针对上述有限预算
合成网络，不是任意电路收敛证明、完整 MNA/DAE 或 MATLAB 性能对标。
当前 Linux 同源集成：默认1115/0/25、显式组合1149/0/25、
优化共享库512/0/6及物理 E/V19/0/2，严格组合/无默认 Clippy
及格式门禁通过；同一官方优化执行文件计算投影183/183、
REPL12/12会话49记录。六组公开参考重新生成逐字节一致，完整
V2/2 与单个精确命名测试独立原始评分均通过，无数学预期修改。
新远端跨平台门禁待实际运行。
