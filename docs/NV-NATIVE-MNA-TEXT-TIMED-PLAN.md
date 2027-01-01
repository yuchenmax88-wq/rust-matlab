# Editable native timed-plan Text4 file host (N5a3b2a)

[English](#english) | [简体中文](#简体中文)

## English

The native Rust file service `run_native_physics_text_timed_plan_v1` admits the versioned, human-editable NVMNATEXT4 text format. The shared bounded byte/token parser and typed native initializers are extended only under this explicit format. Existing binary, Text1/2/3, CLI and wire paths retain their old range and bytes. Units are written explicitly: V, A, S, s and the existing RLC SI units. Conductance remains finite and strictly positive; a small positive value is not an ideal open.

The eight header counts are nodes, devices, parameter_words, program_count, schedule_rows, event_rows, guess_words, initial_program_index. The real sections are topology, parameters, programs, targets, methods, transitions, guess and end. Within programs each canonical ordinal declares its actual selected device count and knot count, then independent driven ordinals, knot times and amplitudes. Programs may select different actual V/I/G devices, and the initial program index need not be zero. There is no fixed number of programs or shared driven-set requirement; representation and explicit resource limits remain real constraints. Sparse transitions map an exact Event row ordinal to an already authored actual program index.

Example files are in `validation/native-text-timed-plan-v/fixtures/`. The native host uses three actual admitted typed scratch collectors: independent program pins, bound program objects/receipts, and sparse borrowed rows. Actual requested/returned capacity bytes are reported, including allocator excess; each Vec is dropped before the appropriate reservation is released, in reverse dependency order. No untracked numeric duplication or self-referential object. All authored input including true EOF is validated before actual roster admission, actual Initial solve and the scoped consumer invocation. All program blocks, including unused ones, must bind successfully.

The consumer receives one genuine scoped trajectory and may explicitly call one step at a time. Only the real initial pinned guess is authored; subsequent steps use the current genuine accepted state as the existing predictor. The exact same MNA Event/BE/BDF2 lower and sparse timed-program selector are used. Physical refusal remains a typed actual error and is not hidden by a fallback. The summary distinguishes reaching the final authored row from a genuinely confirmed Finished pull; early return, explicit consumer stop, and a pending actual failure are distinct outcomes.

Independent connected four-node RC example: four separately authored programs with selected counts/knot counts 8/3, 4/2, 4/2 and 1/1, nonzero initial index1, actual A→B→A→C and unused fourth program. Eight genuine accepted states include three true same-time Event actions and BDF2 following a real fresh BE. Fraction references score actual power [10,26,25,41,50,82,122,122] W and constant energy1 J without post-event supplied guesses. Further tests compare true direct roster with the same predictor, exercise incompatible V||C retries, malformed count/units/EOF, exact stage/offset evidence, real early return and confirmed Finished. Actual 100,000-row text file scope binds all plan rows but only executes the early real transitions, not full simulation.

This stage is a Rust host file API, not yet the user-facing shell command, NDJSON reader or GUI. Next: actual CLI with bounded committed-state output and genuine accepted/emitted prefixes.

### Verified local gates

1,553 default and 1,591 expanded tests passed, zero failures and 59 explicitly ignored. The actual 100,000-row text plan was separately run. Twelve ordinary independent V/R tests passed in Debug, optimized O3 and direct optimized 1 MiB stack, plus two private actual capacity/cleanup/cancellation groups in Debug/O3. 49 acceptance checks, three strict Clippy configurations, 32 real viewer WASM ABI cases and all previous Node gates, 80+82+11 historical producer raw/diagnostics/status and the actual 24-transition trace passed. All four offline artifacts remain byte-identical to the real-browser-verified baseline. Native release ELF SHA-256 `e9d98dc5bb1fc2676904cf009b1b38e3dbe77c9171cfc98be8877449df1d5e22`. Previous N5a3b1 standard Windows/Linux CI passed separately. New remote CI is separate.

## 简体中文

`run_native_physics_text_timed_plan_v1` 原生Rust文件服务接入可人工编辑的版本化 NVMNATEXT4 文本格式。原有有界流式字节/词法解析器及真实类型化初始化器，只在该明确版本开放新增语义；旧二进制、Text1/2/3、CLI和输出协议不变。参数及驱动按明确SI单位V、A、S、s等填写；仅正有限电导，不把小正数当成理想开路。

头部八字段：节点数、器件数、参数字数、程序数、计划行数、事件行数、初值字数、初始程序索引。段落为 topology、parameters、programs、targets、methods、transitions、guess、end。每个实际程序独立声明序号、选择器件数、节点数及真实 driven/knots/amplitudes 三组数据。没有固定程序数或共用选择器件集合的限制，仍严格受真实资源及表示能力限制。稀疏transition逐实际Event计划行映射已有真实程序索引。示例位于 `validation/native-text-timed-plan-v/fixtures/`。

实际三组受预算限制的类型化临时容器分别持有独立程序数据、已绑定程序及回执、稀疏借用行；报告真实申请及实际容量（含分配器超额），按依赖逆序真实释放，先删容器后释放保留额度，无无计费数值复制或自引用。实际完整文件及EOF通过后才绑定稀疏表、执行真实Initial并调用有作用域的消费者，包括未使用程序也必须实际绑定成功。

消费者每次显式调用一步；只在初始使用人工填写的猜测，后续直接复用真实已接受状态作为原有预测器，走同一MNA和真实Event/BE/BDF2求解及稀疏选择。失败报告真实类型化错误而不偷偷回退。真实到达末行与显式确认Finished分开；提前返回、主动停止及未处理的真实下层失败均有独立语义。

独立四节点连通RC示例四套实际不同程序，选择数/节点时间数8/3、4/2、4/2、1/1，初始索引1，真实A→B→A→C及一个未使用但已验证程序。八个实际已接受状态含三次真实同刻Event、新BE后BDF2，不提供后续猜测；分数参考的源功率[10,26,25,41,50,82,122,122] W，储能恒为1 J。另有上下文直连对拍、不相容物理事件重试、计数/单位/EOF拒绝及实际偏移、早退和终止确认。真实十万计划行文本全部绑定，只运行最初真实步进而非十万步仿真。

本阶段为Rust宿主文件服务，下一阶段才接入明确CLI命令、真实提交状态的有界输出和接受/交付前缀，暂不称GUI或完整MATLAB兼容。

默认1,553、扩展1,591项零失败，59项明确忽略，实际十万计划行Text4单独实测通过；12项独立公开V/R通过Debug/O3/直接1MiB栈，两组私有真实容量/清理/取消测试通过Debug/O3。49项验收、三套严格Clippy、32项实际查看器WASM ABI及旧Node、80+82+11组历史输出/诊断/状态与24事件真实长记录全部通过。四个离线产物和已真实浏览器验收基线逐字节相同。原生CLI SHA-256 `e9d98dc5bb1fc2676904cf009b1b38e3dbe77c9171cfc98be8877449df1d5e22`。上一轮N5a3b1标准Windows/Linux CI单独通过，新远端CI独立验证。
