# Native MNA direct positive conductance (N5a1)

[English](#english) | [简体中文](#简体中文)

## English

This foundational native Rust interface admits a direct, positive finite two-terminal conductance, expressed in siemens (S), through the same native MNA structure, residual, Jacobian, correction, transient and physical-acceptance path as other supported devices. It is not a separate solver or a circuit-specific shortcut. Conductance G10 is a passive element whose oriented current is (i=G(v_p-v_q)) and absorbed power is (P=(v_p-v_q)i). It has no current-unknown branch, storage, or control-sense port.

The new `JobBudgetV1::bind_native_mna_source_v2` reuses the actual V1 source structure and ledger, and adds packed kind **10**. As with the existing source API, each record contains five unsigned words `[kind, from, to, sense1, sense2]`. Ground uses the normal node-count sentinel, and both unused sense values are `u64::MAX`. The associated F64 parameter is one positive finite conductance. There is no reciprocal conversion into an artificial resistor, no hidden gmin, and no new source owner or branch unknown. Both signed zeros, negative values, and nonfinite ingress are refused; an actual numeric product that overflows or erases a nonzero primary current is refused rather than clamped.

The historical `bind_native_mna_source_v1`, raw legacy DC path and five native file carriers remain restricted to their existing catalogs. Existing V/I drive programs still reject G ordinals; G is constant throughout a trajectory. This layer does **not** implement a zero-conductance ideal open, time-varying conductance, topology switching, or arbitrary singular-network qualification. In particular, a zero residual alone is not a rank proof. These are later independently verified steps toward the combined electrical switching workflow.

### Shared equations and actual physical acceptance

The ordinary resistor R0 retains its original reciprocal, current, implicit residual tail, and measured-power arithmetic. R0 and G10 use the shared two-terminal contact/KCL/Jacobian path. G directly uses its actual authored coefficient, with the implicit low term correcting the true voltage subtraction and product without taking a reciprocal. Existing BE/BDF2/Event histories and strict physical tolerance remain unchanged. Instantaneous absorbed power and interval dissipative work for G are included in the established resistor/passive-dissipation category; G contributes no stored energy.

Static F/J and correction remain supported through the shared solver; the existing standalone physical audit explicitly refuses Static. A genuinely accepted Initial state, including a no-storage network, is used for physical evidence. The Event step with constant G and distinct existing V/I programs is the same true-time Event: storage remains continuous, algebraic currents and power can change, and no elapsed interval or h=0 simulation is invented. Fresh BE precedes BDF2 as before.

### Independent examples

* A 3 V source through a 2 ohm resistor to G=.5 S gives an output node of 1.5 V and source current magnitude .75 A; dissipative power 2.25 W. With G=1 S the output is 1 V and source power 3 W. The genuine accepted Initial state provides the physical receipt.
* Constant G=.5 S, C=1 F and I=2 A, with initial capacitor voltage 1 V: after two authentic equal-h=1 s BE/BDF2 steps, voltage is 2 V and then 11/4 V. The separate RL dual has the same exact dyadic progression. The independent reference verifies energy including BE and BDF2 defects.
* Mixed direct G, diode, VCCS, C and L use one actual native source and common acceptance path. The actual non-ground C/L Event keeps the capacitor difference 1 V and inductor current 2 A, while source power is 11 W, passive dissipation 4 W, capacitor absorbed 1 W and inductor absorbed 6 W; total stored energy 2.5 J. The unchanged G is not switched by that Event.

Independent preregistered references are in `validation/native-mna-conductance-v/`. The separately executed 100,000-node connected mixed G/R ring passed: 300,000 actual source records, 500,000 stamp terms, 300,000 structural nonzeros, every residual exactly zero, diagonal 2 and adjacent −.5; actual accepted Initial has 300,000 W source delivery and passive dissipation (zero storage). This is a real connected sparse witness, not a general convergence or speed claim.

Local gate: 1,497 default and 1,535 expanded tests, zero failures and 55 explicitly ignored (the large scale gate executed separately), 49 independent acceptance checks, 11 independent focused tests in Debug/O3/direct 1 MiB stack and actual private paid cancellation in Debug/O3, all three strict Clippy configurations. All 173 historical producer outputs/diagnostics/status and the 24-event long recording match byte-for-byte. Four offline artifacts are byte-identical to N4d3d, including the real-browser-validated viewer. Native CLI release SHA-256 `d2049749f2e03f57cbc879b2b782710352256485dbf128938783a0bd46cec53e`. Remote CI is separate.

## 简体中文

N5a1 在原生 Rust 的统一 MNA 内核增加直接表示正有限电导 G10，单位为西门子（S）。电流 (i=G(v_p-v_q))，吸收功率 (P=(v_p-v_q)i)；它是无储能、无需额外电流未知量、无控制感测端口的两端无源器件。共用原有拓扑、残差、雅可比、非线性校正、BE/BDF2/Event 和物理审计，不增加特化求解器。

新的 `bind_native_mna_source_v2` 在同一实际资源台账、相同五字段设备记录下新增标签10；参数为一个正有限 F64 电导，直接进入原有方程，无需转换成其倒数电阻或加入隐形电导。正负零、负值和非有限输入明确拒绝；实际主电流算术溢出或非零量消失同样拒绝。旧 V1、原始DC及五个已有文件载体保持既有范围，现阶段 V/I 驱动仍拒绝选择电导，G 沿同一工程轨迹恒定。

直接电导和原电阻共用 KCL/雅可比印章，原电阻原计算顺序不变。直接 G 来自实际参数，隐式残差修正保留真实电压差及乘积的低位。电导吸收功率与耗散功计入原有无源类别，无储能。既有 Static 求解和 F/J 支持不变，独立物理审计仍明确拒绝 Static；在同一无储能网络真实 Initial 接受时做 KCL 与功率物理验证。

具体独立算例：3 V 电源、2 Ω 电阻、.5 S 电导，节点1.5 V，源电流幅值.75 A、耗散2.25 W；1 S 时节点1 V、源功率3 W。恒定 G=.5 S、C1 F、I2 A、初值1 V，h=1 s 的 BE 和随后 BDF2 实际电压为2 V和11/4 V；RL 对偶算例及储能/数值耗散独立核验。混合 G、二极管、VCCS、C、L 的真实初值以及非接地 C/L 同刻 Event 复用同一求解器，后者实际电容压差1 V和电感电流2 A连续，源功率11 W、无源4 W、C/L吸收1/6 W、储能2.5 J、不产生时间区间。此 Event 切换既有电压/电流驱动，不改变 G。

独立 Fraction 参考和旧载体反例在 `validation/native-mna-conductance-v/`；十万连通节点混合 G/R 环网已实际优化版运行通过：30万真实设备记录、50万印章项、30万结构非零项，逐坐标残差为0、对角2、邻接−.5，真实 Initial 源/无源各30万W、无储能。默认1,497、扩展1,535项零失败（55项明确忽略，十万规模单独实跑）、49验收、11项独立Debug/O3/1MiB、实际私有付费取消、三套严格Clippy、173组旧原始输出/诊断/状态及24次事件长记录逐字节通过，4个离线产物与上次真实浏览器验收完全一致。原生CLI SHA-256 `d2049749f2e03f57cbc879b2b782710352256485dbf128938783a0bd46cec53e`。远端CI独立。本阶段不宣称零电导理想开路、时变电导、任意拓扑切换或求解速度优势；后续须补齐真实参数驱动、零电导的活动连通性/秩验收和精确时间事件，才可完成混合开关工程。
