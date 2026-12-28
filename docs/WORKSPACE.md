# 历史数学工作区 · 0.3

> 本文记录仍由工程、交换、恢复、REPL 与离线历史工作区使用的旧载体，不再是主脚本入口的规范。开发版 `ruat calc` 和原生工作台独立脚本运行已迁移至[类型化计算](TYPED-CALC.md#中文说明)，不回退旧解析器。旧批处理示例仅为历史接口说明，不能在当前主入口运行。

## 从拟合到 RC 仿真

五组电压电流均为合成读数。拟合模型约束截距为零，求解 I × R ≈ V 的最小二乘解。I 是安培列向量，V 是伏特列向量。示例中读数对理想值的偏差与 I 正交，所以 Rfit 为 1000 Ω，电压残差均方根约 8.944 mV。

在工程根目录运行，输出目录名需要尚未使用。

```sh
cargo run --locked --offline --release -- run data/catalog.tsv projects/rc.ruat fitted-rc --bind examples/fit.m R1k Rfit
```

上述工程绑定命令仍由历史工作区执行脚本，将标量 Rfit 以条目 R1k 的单位写入本次运行的内存副本，接着求解 RC 模型。参数表文件保持不变，结果来源标为 workspace/Rfit。工作区只有实数，无法自动推断输入单位，用户须保证标量采用目标条目对应的 SI 单位。模型内仍执行量纲检查。

## 三种入口

- 开发版命令行交互 repl 已迁移至同一类型化 calc 运行时，不再使用本文旧 Workspace 解释器。参阅 [有状态类型化 REPL](TYPED-CALC.md#stateful-primary-typed-repl)。
- **历史批处理接口（已被主入口移除）**原用 `ruat calc SCRIPT.m [NEW_OUTPUT_DIR [INPUT.csv]]`。指定无表头数值 CSV 时，脚本可用 data(:,1) 访问第一列。每次都新建工作区。成功时退出码 0，标准输出 JSON 的 status 为 computed，只表示完成了计算。失败时退出码 2，status 为 error。若给了输出目录，会为每个变量生成 CSV，索引前缀防止 Windows 大小写文件名冲突。每个导出的实部/虚部 CSV 都能按同一条命令的 4 MiB 输入限制重读：若原十进制文本能放下则逐字保留，否则用可逐位还原的科学计数法，不减少精度或采样点。workspace.json 中的 data 按行存储，脚本中的线性索引按列计算。
- 离线工作区由 Rust 内核编译到 WebAssembly，HTML、CSS 和 JavaScript 负责交互及绘图。运行下面两条命令后在浏览器打开 target/RUAT.html。首次安装目标平台需要可用的 Rust 下载源。生成后可离线复制使用，不依赖后台服务。也可在单独的设备上打开文件。

```sh
rustup target add wasm32-unknown-unknown
cargo run --offline --locked --example offline
```

打开离线页面时默认展示带参数快照的 RC 工程。用“打开工程 / 工作区”读取 .ruat 工程或 .ruws 文件。在本地文件页签，每次运行从原文件保存的变量重新开始，不会回放历史。另存可得到包含更新后工作区的工程副本，模型绑定保持不变。浏览器波形导出限制为所有通道合计 25 万个数据点，更大的模型请用命令行。参阅[工程与扫描](PROJECT.md)。

打开工程、工作区或 CSV 时，先由 Rust 校验并计算候选文件，成功才替换页面内容。取消、读取失败或数据无效时，当前工程、草稿和已有结果保留。读取期间修改草稿、换页签或重新选文件，会取消旧选择。每次点击运行都从头计算当前页签。切换示例保留草稿，刷新网页会清空未导出的修改。普通脚本示例和 CSV 页签有名为 Rfit 的变量时默认绑定 5 V、1 μF 的 RC 模型。0.3.9 起页面另有 RC 频响（`H` 复数、幅值/相位曲线）与稀疏方程（`spmv`/`cg`）两个示例；含复数的变量可分开导出实部与虚部，快照使用 `ruat-workspace 2`。修改拟合值会使固定的基准点偏离，不能据此判定新参数错误。变量名、CSV、JSON 和波形均可单独查看或导出。网页导出的数值 CSV 和工作区 JSON 保留 IEEE 754 的负零。在负实轴上，复数虚部的 −0 与 +0 会使相位分别取 −π 与 +π。CSV 页签可以用下面的脚本处理两列电流、电压读数。

```matlab
I = data(:,1);
V = data(:,2);
Rfit = I \ V;
predicted = I * Rfit;
residual = V - predicted;
```

## 已实现的 MATLAB 语法子集

| 功能 | 范围 |
|---|---|
| 赋值与注释 | 每条语句写在同一行，以分号或换行分隔，百分号引入行注释 |
| 矩阵 | 非空、有限 f64。方括号内只接受数值字面量，空格或逗号分列，分号分行 |
| 索引 | 从 1 起算，支持 A(i)、A(i,j)、A(:)、A(:,j)、A(i,:) |
| 运算 | 加减、矩阵乘法、左除、标量右除、点乘、点除、逐元素幂、实数转置。矩阵幂要求方阵及绝对值至多 1024 的整数指数 |
| 函数 | sin、cos、exp、log、sqrt、abs、sum、mean、size、numel、transpose、inv、向量 norm、fft、ifft、ones、zeros、eye、三参数 linspace、常量 pi |
| 左除 | 方阵采用部分选主元的高斯消元。高矩阵采用 Householder QR，支持多个右端项。欠定、秩亏或过小主元显式报错。阈值为 16 × 行数 × f64 机器精度，作用于按最大绝对元素归一化的系数矩阵。该阈值是诊断规则，不能替代条件数估计 |

脚本和仿真模型有各自的解析器。两者共享数值扫描和基础运算优先级。脚本支持实数与复数矩阵（`complex`、`real`、`imag`、`abs`、`angle`、共轭转置 `'`）及三列坐标的 `spmv`/`cg`，但仍不支持通用稀疏变量、一般广播、任意函数、循环、图形命令或完整 .m 工程。CSV 输入仅接受无表头、无引号、无空值的矩形数值表。单个矩阵最多 10 万个元素，工作区合计最多 20 万个 f64 分量（复数占两个）和 128 个变量。每次脚本最多 128 KiB、512 个语句，单条 8192 个 ASCII 字节。求解与乘法受工作量限制。 原生脚本的 cg 对原方程逐行检查相对后向误差；原路径未满足时，在剩余工作预算内可用对称对角平衡再求解。原方程检查仍不可靠时拒绝输出。它不是一般非对称求解器，也不证明正定性或前向误差。较大的计算会占用浏览器主线程。


### 矩阵形状转换

`reshape(A,rows,cols)` 按现有一基列优先线性索引顺序重排二维矩阵（例如 `reshape([1 2 3;4 5 6],3,2)` 得到 `[1 5;4 3;2 6]`）。维度必须为正实数整数，元素总数不变；不接受自动推断维度、空数组、复数维度或高维数组。有限实数及复数的两平面逐位保留，不进行算术运算、共轭或数值归一化，原有工作区和运算预算不变。

### 原生工作区的 `sum` 和 `mean`

单参数形式保持原有行为：行向量沿行归约为一个标量；多行矩阵逐列归约为一行。显式二维维度形式 `sum(A,1)` / `mean(A,1)` 按列归约为 1×列数，`sum(A,2)` / `mean(A,2)` 按行归约为 行数×1；单元素维度保持相应形状和输入位值。维度必须是实数标量 1 或 2，不支持更高维、复数选择器或空数组；不使用隐式转置或共轭。复数的实部、虚部分别归约，结果仍保留复数类型。对**已经读入的有限 binary64 数值**按等权计数求精确和，均值再除以数量，最后舍入一次（最近值，正中取偶）。不同采样间隔不改变这个普通均值；它不是时间加权平均。

`sum([1e16 1 -1e16])` 为 1，`mean` 为 1/3 的 binary64 表示。精确和的绝对值一旦**最终**超过最大有限值即拒绝，哪怕逐项浮点相加会显示为最大值；中途越界后又抵消不构成拒绝。均值不按未除数量的和判越界。真非零均值若最终只会舍入零，拒绝整次求值；精确抵消为零则正常。这是 RUAT 的原生数值合同，不承诺与 MATLAB 的舍入逐位一致。未改变矩阵乘法、求解器或其他逐元素运算。

### 非标量矩阵乘法的内积

两个非标量数组的 `A * B` 对每个输出元素计算已读入二进制浮点数的精确乘积和。复数的实、虚部各自组成一个完整内积，最后各舍入一次（最近值，正中取偶），不是把四个实矩阵先各自舍入。例：`[1e16 1 -1e16] * [1;1;1]` 等于 1。中段乘积溢出但最终抵消可以得到有限值；最终精确分量绝对值超过最大有限值，或分量非零却只能舍入零，则整次拒绝。输入形状、输出形状和既有资源上限没有扩大。这个约定不覆盖标量缩放、逐元素点乘、稀疏矩阵或方程求解；舍入不以复刻 MATLAB 的某个 BLAS 实现为目标。

### 脚本方阵求解中的高增长报警

非标量方阵左除、实方阵的逆和负整数幂沿用部分选主元；复数左除检查原算法使用的等价实数分块系统。若归一化把非零输入变成零，或归一化后上三角因子中有元素满足 `16·n·eps·|u| ≥ 1`（实系统阶数 n，eps = 2⁻⁵²），先对原方程每行、每一右端检验：

`|bᵢ − Σ aᵢₖ xₖ| ≤ 16·n·eps·(|bᵢ| + Σ |aᵢₖ xₖ|)`。

核验对已读入的 binary64 数值用精确整数计算，过则保留原结果。未过时，在原表达式预算中使用行列交替寻找主元的 rook 策略重试一次，仍须满足同一判据。预算不足或核验不过则拒绝。已有奇异/近奇异拒绝不改。未报警的普通方阵不作额外核验，后向误差也不证明每个分量的前向精度。该策略不改变标量除法、高矩阵 QR 或物理/ODE 引擎直接调用的内部解算器。


### 矩形最小二乘：不参与拟合的观测

原生脚本 `X=A\B` 的高矩阵求解中，如果输入 A 的一整行确实为零，对应 B 的读数只增加一个与 X 无关的常数。求解器在自己的右端副本里把这一行置零，再做原有 Householder QR；不会删除原始观测。例如用电流 `[0;1]` 拟合电压 `[1e250;2]`，电阻是 2 Ω，第一行的不匹配仍在原始残差中。多右端和复数实分块遵循同一规则。零行按归一化**之前**的系数逐项判断，不把弱但非零的测量当作零。原始行数、秩阈值和工作量上限不变；这不是所有最小二乘问题的精度保证。

### 单个未知系数的拟合

原生脚本的高矩阵 `a\B` 在 **a 只有一列**时直接求列空间的正交投影。基于读入的二进制数，逐右端计算精确的 `sum(conj(a)*b)/sum(|a|²)`，复数实部、虚部分别将最终比例舍入一次（最近值，正中取偶）。中间内积超出浮点范围不代表最终比例越界；比例确实超出最大有限值，或非零却会舍入零，则整次拒绝。零设计列仍不允许。比如三次读数 `1e16, 1, -1e16` 以常数 1 为设计列，拟合值为 1/3。这个一维公式不求逆，也不以正规方程替换多列 Householder QR；不改变多列问题的秩判据或精度承诺。

#### Rectangular solves with disjoint observation supports

For a tall native real or complex script design with at least two predictors, RUAT recognizes one sufficient test of exact column orthogonality: every original nonzero design row involves only one predictor. This test is made **before** scaling; even a tiny nonzero entry in another column disables it. For a complex predictor both its real and imaginary components belong to that one predictor. The original full coefficient QR and its rank threshold still run. In a right-hand side containing mixed-sign contributions to at least one coefficient, the fit reduces to independent projections: each uses the exact original signed numerator (conjugated for complex data) and positive squared norm, and rounds their ratio once. True zero is preserved; a nonzero ratio below rounding range or outside finite range is rejected. Other right-hand sides follow their previous QR updates. This is not general detection of orthogonality by cancellation, a normal-equation solver, or certification of coupled designs. Original observations and residual data are unchanged.

The expression still charges the original real-block dimensions under the 40-million work policy. Selected right-hand sides do not also run their QR reflector updates and back substitutions. With real-block dimensions m,n, q selected right-hand sides, and t=1 (real) or 2 (complex), at most m(1+tq) original product terms are needed for these projections versus mnq omitted interactions (n≥2t). A one-owner row map records at most m/t indices; a temporary sign table uses n×p bytes and each line's inputs are copied only for that line. Limb arithmetic can cost more per term than binary64, so the operation budget is not a CPU-time guarantee.

For overlapping predictors, a separate bounded check can correct a *whole* right-hand side after the original rank gate and a finite QR result. Already-zero outputs need no change. Before probing a lane, RUAT reserves enough of the remaining expression budget for a complete check. A nonzero original first-column loading excludes that lane exactly; when it is zero, all remaining loadings must be checked. All original binary64 coefficients and observations are used in exact integer-accumulated column dot products: no coordinate is replaced unless **every** loading of Aᵀb is exactly zero (both real and imaginary conjugate loadings for complex input). Then zero minimizes the original residual; uniqueness requires mathematical full column rank, not just a floating-point rank test. Other right-hand sides and incompletely verified candidates retain their prior result. There is no error just because this optional check was inconclusive.

With expanded real dimensions m×n and p right-hand sides, let H=Σₖ(m−k)(n−k), k=0..n−1. The full original factor/update and substitution reserve is H+mnp. Only the difference from the original mn(n+p) charge is available for screening and proof. Reading the n candidate components and every inspected original matrix/observation term (including zeros, including the first column) debit that remainder. Selected columns are processed in existing index order; insufficient budget leaves unproved results unchanged. Fixed-width exact integer arithmetic can be slower per term. This does not certify nonzero projections, all coupled fits, or rank-deficient problems.

### 有界原生频谱变换 / Bounded native frequency transform

原生脚本 `fft(A)` 和 `ifft(A)` 仅接受长度 1–1024 的二次幂实数或复数行/列向量，形状保持不变，结果总为复数。正变换采用负指数、无归一化；逆变换采用正指数并除以 N。精确零统一输出 +0（不承诺 MATLAB 符号零兼容）。不接受矩阵、额外参数或自动补点；不推断采样频率、单位或非均匀时间轴。采用固定精确二进制区间、经认证的旋转因子和精确代数零点证明；只有整个频谱的每个分量均获证明时才输出，否则拒绝整次操作、无回退。严格有限范围和非零下溢拒绝仍有效。N=1024 的逻辑预收费 151,794,688，受原脚本累计 200,000,000 工作量限制；临时内存模型有 4 MiB 上限。不是所有有限输入均获证明，也并非性能优势、MATLAB 兼容或频率标签的承诺。

Native `fft(A)` / `ifft(A)` accepts only a real or complex row/column vector of power-of-two length 1–1024. Output keeps shape and is complex; forward uses negative exponent without normalization, inverse positive exponent divided by N. Exact zeros are canonical +0, not a MATLAB signed-zero compatibility promise. No matrix, padding, extra arguments, inferred sample frequency or units. Every component must pass certified dyadic interval rounding or exact algebraic zero proof; uncertainty, strict mathematical range or nonzero underflow refuses the whole transform without fallback. Existing cumulative script work policy applies (N=1024 charge 151,794,688), with a 4 MiB temporary memory model cap. No general compatibility, guaranteed admitted-input coverage or speed claim.

For the current tracked rank-N native in-memory session, see
[explicit native persistent REPL](TYPED-CALC.md#tracked-native-persistent-repl).
This uses the primary native compiler/VM and same actual context across input
lines; `:load`/`:save` exchange individual canonical array files, not the
historical `.ruws` whole-workspace format or a legacy execution fallback.
