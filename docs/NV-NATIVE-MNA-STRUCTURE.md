# Authenticated static MNA structure (N0a)

**Current extension:** N2d8 adds [native CCCS/CCVS tags 8 and 9](NV-NATIVE-MNA-CURRENT-CONTROL.md), with checked real branch-current references and the same sparse structure.

**Current extension:** N2d7 adds [native VCVS tag 7](NV-NATIVE-MNA-VCVS.md) and associated branch/contact/resource/physical scope. The historical evidence below remains unchanged.

**Current extension D1a:** the same static source and evaluation now also support tag 6 Shockley diode with two packed SI parameters. The one-parameter, linear-only scope below describes the historical N0a/N0b gate; see [current API and limits](NV-NATIVE-DIODE-EVALUATION.md).

**当前 D1a 扩展：**同一静态源和评价已新增 tag 6 Shockley 二极管及两项紧密 SI 参数。以下每元件单参数/仅线性的范围是当时的 N0a/N0b 验收口径；见[当前接口与范围](NV-NATIVE-DIODE-EVALUATION.md#中文说明)。

[English](#scope) · [简体中文](#中文说明) · [Native DC numerical path](NV-NATIVE-DC-CANDIDATE.md)

## Scope

N0a separates **physical topology / structural CSC** from numerical
nonzero CSC. It is an experimental typed native Rust host API under
the default runtime-scalable-value-experimental feature, not a new
parser, GUI, numerical factorization, solver or DAE engine. The
existing DC numerical path shares static-device validation, device
geometry and terminal contact primitives; this milestone does not
yet connect the new structural artifact to numeric assembly.

The source records and SI parameters must be authenticated, immutable,
same-job native U64/F64 pins. There are five U64 words per device:
(kind, from, to, sense+, sense−) and one finite F64 parameter. Node
indices are 0..nodes−1; terminal ground is nodes. At least one node
and one record are required; endpoints must differ.

| Tag | Device | Parameter (SI) | Sense ports | Structural contacts |
| --- | --- | --- | --- | --- |
| 0 | Resistor R | Positive resistance Ω | Both U64::MAX | Non-ground terminal × terminal |
| 1 | Independent constant V | Voltage V | Both U64::MAX | Terminal/branch and branch/terminal |
| 2 | Independent constant I | Current A | Both U64::MAX | No matrix contact (RHS-only in numeric DC) |
| 3 | Voltage-controlled current source VCCS | Transconductance S | Distinct valid sense terminals | Non-ground output × sense terminals |

The unknown order is non-ground node voltages followed by independent
voltage-source branch currents in source-record order. Ground is
excluded only as a **terminal**; the first voltage branch unknown
has the same numeric index as the ground terminal identifier and is
nevertheless a real matrix row/column. No storage state, transient
method, controlled voltage source, nonlinear device or event is
supported by this static source family.

## Actual API and result

Public types are in ruat::resource_context_v1::ledger_v1.

* JobBudgetV1::bind_native_mna_source_v1(nodes, &records, &parameters,
  cancel) -> Result<NativeMnaSourceV1, NativeMnaErrorV1>.
* JobBudgetV1::compile_native_mna_structure_v1(&source, cancel)
  -> Result<NativeMnaStructureV1, NativeMnaErrorV1>.

The bound source retains actual input pins without allocating a shadow
record vector. Its receipt identifies source owner IDs, devices,
unknowns, voltage branches, actual input capacities and paid work.
The compiled structure retains the same real source plus two distinct
immutable U64 owners: col_ptr() and row_idx(). The zero-based CSC
pointer has unknowns+1 entries; rows in each column are sorted and
unique, with no numeric value array. receipt() reports source, total
coordinate touches (terms), structural_nnz (unique coordinates),
max_col_len, output owner IDs, requested and actual role capacities,
and work. This retained artifact can be inspected/reused as structure,
but there is not yet a numeric-plan reuse or refactorization API.

Illustrative host snippet, inside an admitted job with cancellation:

    let na = u64::MAX;
    let (records, _) = job.import_u64(
        &[1,0,2,na,na, 3,1,2,0,2, 2,1,2,na,na], &cancel)?;
    let (parameters, _) = job.import_f64(&[1.,-0.,2.], &cancel)?;
    let source = job.bind_native_mna_source_v1(2, &records, &parameters, &cancel)?;
    let structure = job.compile_native_mna_structure_v1(&source, &cancel)?;
    assert_eq!(structure.col_ptr().as_slice(), &[0,2,2,3]);
    assert_eq!(structure.row_idx().as_slice(), &[1,2,0]);

Here the branch coordinate 2 survives the terminal-ground rule and
the signed-zero VCCS still contributes the structurally touched
coordinate. More generally a coefficient with either zero sign,
or multiple device contacts whose numeric values later cancel,
must not erase a structural coordinate. Deduplication merges only
identical coordinate pairs; no coefficient is evaluated and no
numerical rank or nonzero count can be inferred.

## Real resource boundary

The source bind pays 16 work credits per record before inspecting the
actual source words. Compilation counts and emits through the same
static device contact catalog, paying 16/32 credits per record on the
respective passes, then performs paid in-place sorting and deduplication
and actual paid CSC publication. No square dense workspace, numerical
stamp array, hidden solver or topology copy. If T is the exact number
of structural touches, the coordinate scratch requests 16*T bytes
(the actual MnaCoordinate size is statically checked); pointer and
rows request 8*(n+1) and 8*Z bytes for n unknowns and Z unique
coordinates. Actual capacity may differ from the requested amount and
is checked against the real context/job policy. Coordinate scratch
is genuinely released before atomic publication of the two owners.

If T=0 (for example current-source-only), the coordinate role is
absent, not a zero-sized scratch allocation. The pointer still has
n+1 zeros and the empty row vector still has its own genuine owner
(0 requested/actual bytes in the public smoke). Compilation never
claims rank, solvability, convergence or resource capacity merely
because a structural pattern exists. Representation, actual native
capacity, explicit/resolved resource budget, owner/pin slots and
cancellation remain limiting factors; failure publishes neither
partial owner. There is no fixed educational node/device ceiling in
this API, or promise of infinite hardware. Logical resource/work
accounting is not measured process RSS or elapsed time.

## Reproduce and qualification

Public actual Rust host smoke (source and zero-contact cases):

    cargo test --locked --offline --release --lib native_mna_structure_public_smoke -- --test-threads=1

This checks the real source bind, branch-vs-ground coordinate,
signed-zero VCCS and CSC structure, owner reclamation and genuine
empty rows. No private input is required.

**Actual optimized Linux evidence:** independent V2 groups covered all
54 static structures, with 1,888 coordinate touches and 1,535 canonical
unique coordinates. Seven independent resource/cancellation groups and
two public tests passed. Existing actual DC resource groups (12),
protected physical checks, 25 printed mathematical DC controls and the
previous 117 states/105 plans remain correct; DC control records and
physical raw records match prior independent runs exactly.

A genuine reversed 100,000-node resistor diagonal structure passed the
public regression and independent resource test, including actual
8,000,008-byte logical numeric resident peak and a one-byte-short
admission refusal; 100,000 structural nonzeros, 100,001 actual column
pointers, 100,000 row indices, and compile prepaid 6,750,208 / authorized
6,747,434. All are logical resource evidence, not process RSS or timing.
The previously existing actual synthetic 100,003-node numerical DC
compile and non-symmetric solve scale tests were separately rerun and
passed (max solution error 3.55271367880050093e-15); these do not imply
that the new structural carrier has already become a numeric solver.

<!-- ROOT FINAL EVIDENCE: actual independently verified O3 V/R, public tests,
full default / opt-in, WASM, exact remote CI. Add 100k-scale results only if
that distinct actual run is complete and independently scored. -->
Independent O3 scale verification also ran a reversed 100,000-node
one-column VCCS topology: all 100,000 rows in one column, exact 100,001
column pointers and 100,000 row indices, same three real capacities
1,600,000 / 800,008 / 800,000 bytes and same paid work 6,750,208. The
first detached V scale harness encountered a payload-limit refusal at its
undersized 1 MiB ingress cap; its corrected independent
harness budgets both actual 4.8 MB source ingresses (9.6 MB cumulative).
No structural expected value, resident cap, or product algorithm changed.
Complete default product quality passed 1,163 tests, zero failures and
25 specifically ignored tests (the new 100k regression is not ignored),
49/49 acceptance, strict default Clippy and actual offline WASM/Node
axis/reshape and FFT17/8,074 bitwise components, zero network.
Expanded quality passed 1,197 tests, zero failures and 25 explicitly
ignored; expanded and no-default strict Clippy passed. Remote qualification
for this increment is pending at publication. No new numerical solver,
rank proof, general DAE/Simulink/Simscape compatibility, MATLAB parity
or unbiased performance result is claimed here.

## 中文说明

N0a 将真实静态 MNA 源、共享元件几何和结构 CSC 与数值非零 CSC 分离。
它是默认 runtime-scalable-value-experimental 特性下的实验性 Rust
宿主接口，不新增解释器、GUI、数值分解、求解器或通用 DAE。原 DC
数值路径与本阶段共用静态元件校验、元件几何和端子接触原语，但本阶段
不把新结构工件接入数值组装，不能声称已实现数值计划复用。

源为同任务的真实不可变 U64 拓扑与 F64 SI 参数 pin，每元件五字：
(kind, from, to, sense+, sense−)，以及一个有限参数。至少一个节点及
元件；非参考节点为 0..nodes−1，端子参考地为 nodes；端点不同。
支持 0 正值 R、1 恒定独立电压 V、2 恒定独立电流 I、3 电压控制电流
源 VCCS；不用的控制端口填 U64::MAX，VCCS 的两个控制端子合法且不同。
未知量按非参考节点电压、原元件顺序的独立电压源支路电流排列。
参考地只作为端子省略；首个支路未知量数值编号等于参考地端子编号，
仍是真实矩阵行列，绝不错误删去。

公开接口为 JobBudgetV1::bind_native_mna_source_v1 与
compile_native_mna_structure_v1。源不复制真实记录，回执记录来源
所有者、节点/元件/未知量/电压支路、实际容量及工作量。结构保留同源
及两个真实独立不可变 U64 所有者：col_ptr() 和 row_idx()，
零基规范结构 CSC（列指针长度 n+1、列内行索引有序唯一，无值数组）。
上方示例所得列指针 [0,2,2,3]、行索引 [1,2,0]，真实电压支路 2
不会被当地删除，增益 −0 的 VCCS 仍触及结构。数值为 ±0 或以后贡献
互相抵消不能删除结构坐标，去重仅合并相同坐标；不预先给出数值非零数、
秩或可解性。电流源只影响以后数值右端，并不添加矩阵接触。

真实资源计量：源绑定按元件预付16工作额度；结构计数和生成按16/32
额度分别走同一接触目录，再实际付费排序、去重与发布。T 为真实触及项，
坐标暂存请求16T字节（实际类型尺寸有断言），n 个未知量及 Z 个唯一
坐标对应指针8(n+1)、行索引8Z字节，实际分配容量受真实资源政策约束。
坐标暂存在两所有者原子发布前真实释放。T=0 时不分配坐标暂存，
指针仍为 n+1 个零，空行数组仍是真实独立所有者（公开例实际容量0）。
无隐式稠密矩阵、数值印章数组或第二求解器。失败/取消不发布部分结果。
不设固定小型教学节点数；仍受数值表示、用户/解析资源预算、实际内存、
所有者/Pin 槽与取消限制，不等于无限硬件。逻辑计量不等于进程 RSS
或时间测量。

公开复跑命令见上。**实际 Linux O3 验收：** 独立 V2 的54个真实静态
结构、1,888个坐标触及项及1,535个规范唯一坐标全过；7组真实资源/取消
及2项公开 smoke 通过，原共享 DC 资源12组和既有物理保护检查通过。
公开及独立实际逆序十万阶对角结构：真实8,000,008字节逻辑数值峰值，少一字节拒绝，100,001列指针及100,000行索引，编译预付6,750,208/实际授权6,747,434。原有实际合成100,003节点非对称DC数值求解重跑通过，最大误差3.55×10^-15，不等同于新结构工件已连接求解器。独立真实宽单列VCCS十万阶补测同样通过（100000行集中一列）。原独立测试因输入payload 1MiB不足而在实际导入前拒绝，后独立修正测试已对两次真实4.8MB输入累计9.6MB计费，结构期望/驻留预算及产品均不变。完整默认1163/0/25、49/49、严格Clippy和真实离线WASM/Node通过（新十万阶公开测试非ignore）；扩展1197/0/25及严格扩展/无默认Clippy通过；本次远端待核验。
本阶段不宣称数值求解、秩证明、通用 DAE/Simulink/Simscape 或 MATLAB
等价、性能或界面。
