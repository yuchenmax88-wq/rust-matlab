# Native authored exact-time Event schedules (N5a3a)

[English](#english) | [简体中文](#简体中文)

## English

The native Rust host admits immutable authored schedule schema 2 through `bind_native_mna_driven_schedule_v2` with the dedicated `create_native_mna_driven_timed_event_context_v1` permit. It borrows the actual F64 time and U64 method pins. Tags are Initial (0), Backward Euler (1), BDF2 (2), Event (3). Initial is first; the first elapsed step is BE. Elapsed targets strictly increase; an Event requires an identical raw F64 time to the immediately preceding elapsed endpoint. Consecutive Events and a direct BDF2 after an Event are refused. A terminal Event and an Initial-only schedule are legal. Existing fixed schedule schema 1 keeps its original validation order, scope and fees.

Use `start_native_mna_driven_timed_event_trajectory_v1` with the actual initial program and `pull_native_mna_driven_timed_event_trajectory_v1` with the current active program. Explicit right program is required only at an actual selected Event row. The genuine same-time Event operation preserves differential capacitor voltage and inductor current; it performs no elapsed integration and no second solver. After Event only a true fresh BE establishes new history for BDF2. The actual preceding endpoint and obsolete history are returned as retired tokens. Failed or cancelled operations retain the exact genuine cursor and prior program; a right-program substitution is never a silent fallback.

All preselection operations authenticate the actual supplied structure pins, the current and older accepted states, the bound schedule and the live active program. A structurally identical receipt from another context cannot authorize either a paid selection or a terminal result. Finished uses the actual step ordinal, with no selector, sample or lower solve. Binding pays metadata64 and the actual scan16 per authored pair; one actual selection charges16 with typed raw row evidence. The existing Event and elapsed lower operations retain their independent real resource costs.

Independent exact Fraction reference cases exercise RC and RL with authored times [0,1,1,2,2,3,4], two actual right program changes, real BE restarts and BDF2; a real incompatible parallel voltage source/capacitor Event refuses, retaining authentic history until explicit compatible retry. The 100,000-row real schedule is scanned and the first actual transitions are executed. That is input scale, not a 100,000-step transient result. See `validation/native-mna-timed-event-v/` and independent public resource tests.

This native API does not yet bind the complete future right-program roster or expose authored G-drive time events through file/CLI or desktop. Only strictly positive finite G is supported. No ideal-open or complete MATLAB-compatibility claim is made.

### Verified local gates

1,524 default and 1,562 expanded tests passed, zero failures and 57 explicitly ignored. The actual 100,000-row schedule test was separately executed. Thirteen ordinary independent public V/R tests passed in Debug, optimized O3 and direct optimized 1 MiB stack; actual paid scan and selector cancellation passed in Debug and O3. All 49 acceptance checks, three strict Clippy configurations, 32 real viewer WASM ABI cases, previous Node gates, 80+82+11 historical producer byte/status replays and the real 24-transition trace passed. Four offline artifacts remain byte-identical to real-browser-verified N4d3d. Native release ELF SHA-256 `e6f6aa6fe8091c1448434ec1191aa736321fe0bd3392e5535bab85dd4f0e212c`. Remote CI is separate.

## 简体中文

原生 Rust 宿主增加不可变精确时间计划 schema 2：实际F64时间和U64方法两组固定数据，0=Initial、1=BE、2=BDF2、3=Event。初始必须在首行，第一个真实有耗时步为BE；有耗时目标严格递增，Event必须与紧邻的实际有耗时端点时间位型完全相同。不允许连续Event或Event后直接BDF2；允许终止于Event或只有Initial。旧计划schema 1的验证顺序、范围与收费不变。

`start_native_mna_driven_timed_event_trajectory_v1` 使用真实初始程序；每次 `pull_native_mna_driven_timed_event_trajectory_v1` 传入当前实际程序，仅Event行显式传入真实右程序。共用已有真实同刻事件和MNA求解器，电容压差、电感电流连续，没有零时间积分或重复求解。事件后必须真实BE重建历史，才允许BDF2。返回真实退休前态与过时历史；失败或取消保留完整真实游标与程序，不隐式改用其他程序。

行选择之前验证实际传入结构的所有固定数据、当前及较早状态、计划和活跃程序。其他上下文即使实际所有者编号与结构描述一致也不得收费选择或返回已结束。绑定元数据64、逐实际行扫描16；每次真正行选择16，独立下层求解收费不变。已结束免费认证，不读下一行、不采样、不求解。

独立分数参考对RC、RL使用[0,1,1,2,2,3,4]真实计划，两次真实程序事件，新BE后BDF2；不相容的并联电压源/电容真实Event失败而保留前态，显式更换兼容程序后继续。实际扫描十万条计划行，真实执行最初若干步，这是输入规模证据而非十万步仿真。参考与测试见 `validation/native-mna-timed-event-v/`。

本阶段尚未把整个未来右程序表绑定到计划，也未开放文件、CLI或桌面G驱动时间事件，G仍严格为正，不声称理想开路或全面 MATLAB 兼容。

默认1,524项、扩展1,562项测试全部通过，零失败，57项明确忽略；单独实际运行十万条计划行测试。13项独立公开V/R通过Debug、O3和直接1MiB栈，真实扫描及选择取消通过Debug/O3。49项验收、三套严格Clippy、32项真实查看器WASM ABI、旧Node、80+82+11组历史结果/诊断/退出码及24事件真实长记录全部通过。四个离线产物与真实浏览器验收N4d3d逐字节相同。原生CLI SHA-256 `e6f6aa6fe8091c1448434ec1191aa736321fe0bd3392e5535bab85dd4f0e212c`。远端CI单独验证。
