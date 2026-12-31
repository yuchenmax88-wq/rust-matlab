# Native positive conductance drive and same-time Event (N5a2)

[English](#english) | [简体中文](#简体中文)

## English

The native Rust `JobBudgetV1::bind_native_mna_drive_program_v2` extends the immutable drive table with the existing [positive direct conductance G10](NV-NATIVE-MNA-CONDUCTANCE.md). The selected source ordinals are strictly increasing and refer to genuine device records. A row of ordered F64 values at each authored knot now admits signed voltage and current (V, A) and strictly positive finite conductance (S). An unselected device keeps the actual base parameter. Zero (including signed negative zero), negative conductance and nonfinite ingress are refused; this is not an ideal open or short.

The same immutable program, receipt, actual pins and existing MNA source/structure are used. The explicit V2 binder sets its program descriptor schema to 2, and the normal sampling and downstream authentication paths verify the complete supported descriptor and actual pin ownership. V1 still admits only V/I and retains its original fees and descriptor schema 1. The same actual three table pins rebound with a descriptive version cannot act as a distinct right-hand Event program.

### Actual sampling and resource boundary

The V2 binder checks actual source ordinal/tag and every value in the row-major table. On the 600-value independent fixture, three real contiguous paid chunks cover up to 256 values each. For d selected ordinals, k knots and n=d*k values, metadata costs 64 and scan costs 16d+8k+9n logical credits. The 9 credits cover one actual value and the typed identity lookup; authorization precedes each complete bounded chunk, so a refusal inside a chunk records the real entire paid chunk. V1's original scan 16d+8k+n is unchanged. There is no second type map, array or owner. The actual typed raw index and bits identify the first nonpositive G; the previous work and cancellation boundary are not reconstructed.

Exact-knot sample is the existing borrowed row. Interior PWL uses the existing genuine owned interpolation result (512 work per column), with no new numerical sampler, clamp or hidden fallback. Convex interpolation of positive represented endpoints stays positive, including minimum subnormal endpoints; an actual nonzero primary current erased by multiplication still refuses through the unchanged shared stamp. Evaluation and physical audit both use the same actual authenticated effective G and the existing 8-work selection cursor.

### True Event and restart

Pass distinct authenticated immutable left/right programs into the existing native driven Event operation at the actual accepted time. The same source and structure are required. The Event preserves capacitor differential voltages and inductor currents through the shared actual MNA equations, while new algebraic currents and passive power are evaluated with the new G. It has no elapsed interval, artificial h=0 integration step or hidden reset. Real fresh BE must precede BDF2 after Event.

One independent non-ground C/L model exercised actual G1→G2 in real exact-knot and interior PWL right programs: source delivered 17 W, passive dissipation 8 W, capacitor absorbed 3 W, inductor absorbed 6 W, storage 2.5 J unchanged, KCL and power balance exactly zero. Another independent signed-current case uses a different G drop and genuine fresh BE/BDF2. The exact positive finite RC/RL/PWL arithmetic and failure alternatives are frozen separately in `validation/native-mna-conductance-drive-v/`.

A genuine connected 100,000-node model (350,000 devices, 150,000 unknowns, 50,000 non-ground capacitor pairs with two linked rings) exercises actual immutable left/right G programs and their true sampled same-time Event. Exact current/voltage coordinates and all physical terms were independently checked: 475,000 W delivered = 462,500 W dissipative + 12,500 W capacitor power, 25,000 J stored energy unchanged, no interval. This is a specific connected sparse witness and not a universal convergence or MATLAB speed comparison.

### Limits

No file/CLI or desktop G-drive carrier is admitted here; historical native carriers deliberately use V1. The new program is callable from the actual native Rust host. An explicit authored time schedule that executes these existing Event actions, and a later genuinely supported zero-conductance mode with rank/connectivity qualification, remain distinct development steps. Do not treat a small positive conductance as an exact ideal open.

### Verified local gates

1,510 default and 1,548 expanded tests passed, zero failures and 56 explicitly ignored; the actual connected 100,000-node Event case was executed separately. 11 ordinary independent V/R tests passed in Debug, optimized O3 and direct optimized 1 MiB stack, two private actual paid-chunk/seal and cell-read cancellation tests passed in Debug and O3, 49 independent acceptance checks, three strict Clippy configurations, 32 actual WASM ABI cases and all prior Node gates. All 80+82+11 old producer outputs, diagnostics and exit status, plus the actual 24-transition recording, remain byte-identical. The four standalone offline artifacts are byte-identical to the real-browser-verified N4d3d artifacts. Native release ELF SHA-256 `626d9a10481f79f287546aa79b0fdf3e1253e32004e61bd893accc5b26bcf605`. Remote CI is separate.

## 简体中文

原生 Rust 新增 `bind_native_mna_drive_program_v2`，将已验收的正有限直接电导G10加入已有不可变驱动程序。真实有序元器件编号与节点时间表对应，支持带符号的电压(V)、电流(A)以及严格正有限电导(S)。未选择器件使用其真实基础参数；正负零、负电导、非有限入参明确拒绝，不以微小正值冒充理想开路。

V2使用同一实际程序、数据所有者、源及拓扑，描述版本为2；V1原有仅V/I、版本1、费用及原载体保持不变。相同三组数据所有者重新绑定不同描述版本不构成真实事件新代次。对实际d个选定元件、k个节点时间、n=d*k个值，V2元数据64、扫描16d+8k+9n；按至多256的真实连续块先付费再读取值、元件编号和类型，域错误报告真实扁平编号、原始位型与实际授权块，不伪造逐元素退款。无额外类型数组或所有者。

精确节点沿用原借用行，内部PWL沿用同一实际插值和512/列收费；最小正次正规端点插值仍保持正值，不使用新回退或钳制。若实际非零主电流乘积消失则严格拒绝。数值 MNA 与物理审计使用同一真实认证的有效电导，既有选择费用8/元器件不变。

同一已接受真实时刻用不同真实左/右驱动程序进行 Event：源和拓扑必须一致，C压差和L电流连续，新的代数电流与无源耗散由共同求解器得到，无时间消耗或隐藏重新推进。实际新段需要真实BE再BDF2。

独立非接地C/L案例中G1→2，实际源17 W、无源8 W、C吸收3 W、L吸收6 W，储能2.5 J保持不变，KCL和功率平衡精确为0；分别验证真实节点和内部PWL样本。另一个独立带符号电流案例使用G下降及真实BE/BDF2续算。

独立十万连通节点、350,000器件、150,000未知量（50,000个非接地电容对通过两条环网连接）实测实际左到右正电导事件，逐坐标及物理参考验证：源475,000 W=无源462,500 W+C吸收12,500 W，储能25,000 J保持，非真实仿真时间区间。它是具体的连通稀疏规模证据，不是任意问题收敛或 MATLAB 性能胜出结论。

本阶段是原生Rust宿主接口，旧文件载体与界面不支持G驱动；后续才加入明确时间事件计划和零电导连通性/秩证明。独立数值参考位于 `validation/native-mna-conductance-drive-v/`，实际本地默认1,510、扩展1,548项零失败（56项明确忽略，真实十万节点Event单独实跑），11项独立Debug/O3/1MiB，2项私有实际付费/逐值读取取消Debug/O3，49项验收、三套严格Clippy、32项真实WASM接口、旧Node；80+82+11组历史原始输出/诊断/退出码及24次事件长记录完全一致。4个离线产物与真实浏览器验收版本逐字节相同。原生CLI SHA-256 `626d9a10481f79f287546aa79b0fdf3e1253e32004e61bd893accc5b26bcf605`。远端CI独立。
