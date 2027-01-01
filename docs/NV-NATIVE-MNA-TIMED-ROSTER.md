# Immutable sparse authored timed-program roster (N5a3b1)

[English](#english) | [简体中文](#简体中文)

## English

The native Rust timed-event host now binds the complete future right-program roster once through `bind_native_mna_driven_timed_event_roster_v1`. The dedicated native context permit wraps the same genuine [timed schedule schema 2](NV-NATIVE-MNA-TIMED-EVENT.md). Use arbitrary actual borrowed rows containing an authored Event row ordinal and a reference to its already bound immutable V2 drive program. Every right program is authenticated against the same actual MNA structure and job, and adjacent Event program generations must be distinct. Nonadjacent genuine program reuse is supported. Distinct actual program ownership with numerically equal values is not confused with a same-pin schema alias. An empty roster is legal when the schedule has no Event rows.

The bind performs a real scan of each authored time/method row (16 work credits) and a real authorization/read of each matching sparse right row (64 credits), plus 64 metadata. Missing, surplus, misaligned or duplicated row ordinals and foreign or same-generation programs produce typed refusal without a partially bound roster. The actual caller-owned sparse row memory extent is reported, distinct from engine-owned allocation; no second dense event vector, numerical copy or extra pin owner is created.

The actual running cursor stores one genuine timed trajectory, one active authenticated program reference and the immutable roster. The next ordinal comes only from the genuine accepted state. Ordinary BE/BDF2 uses one paid schedule selector and the existing lower solver, with no roster lookup. An actual Event uses that same single selector and a real bounded binary search over the sparse rows, 64 credits per comparison, followed by the existing actual Event lower. Its successful publication alone moves the active reference. The exact previous/older state and active reference remain unchanged on cancellation, incompatible Event, or refused lookup. Repeated Finished is authenticated but free. Work receipts distinguish actual authorized and prepaid credits and unused prefix; no synthetic refund or unrecorded extra evaluation.

Independent exact Fraction RC witness uses A (G3,I3), B (G0.5,I2), A again, and C (equal numerical values but distinct actual ownership), with real Event rows 2,4,7 on authored times [0,1,1,2,2,3,4,4]. The genuine BE restart and BDF2 states match the exact reference; terminal equal-valued Event remains a real generation transition, not an extra elapsed step. The sparse lookup compares two, one and two actual rows, respectively. A separate incompatible parallel voltage source/capacitor case genuinely fails and explicit retries retain the same immutable event row and history.

The actual 100,000-row authored schedule validates all rows with only three sparse transitions; only the initial real transitions are executed, not a 100,000-step transient simulation. See `validation/native-mna-timed-event-roster-v/` and the independent public resource tests. No zero/negative conductance, ideal open, file/CLI/GUI carrier or arbitrary MATLAB compatibility is claimed. Next: a versioned user-editable text file host with independent program sets and real scoped ownership, then CLI and truthful committed-state observations.

### Verified local gates

1,539 default and 1,577 expanded tests passed, zero failures and 58 explicitly ignored. The actual 100,000-row sparse-roster case was separately executed. Eleven public independent V/R tests passed in Debug, optimized O3 and direct optimized 1 MiB stack. Four private actual cancellation test groups (including 4 row, 8 binary-comparison and 6 seal cuts) passed Debug/O3. 49 acceptance checks, three strict Clippy configurations, 32 real viewer WASM ABI cases, previous Node gates, 80+82+11 historic producer byte/status replays and real 24-transition trace passed. Native CLI ELF and all four offline artifacts remain byte-identical (native API is not yet CLI-wired). N5a3a standard Ubuntu/Windows CI passed separately. New remote CI remains separate.

## 简体中文

原生Rust宿主通过 `bind_native_mna_driven_timed_event_roster_v1` 一次性绑定未来全部实际右程序。专用资源许可复用真实精确时间计划schema 2。借用稀疏不可变行，每行有实际Event计划序号及已绑定的真实V2程序引用。所有右程序必须认证同一真实MNA拓扑及任务，相邻程序代次必须不同；允许非相邻程序真实复用，也允许数值相同但所有者不同的真实代次，不将同一组固定数据的版本别名冒充新程序。无Event的计划允许空程序表。

真实绑定扫描逐计划行16费用，逐匹配稀疏事件行64费用，元数据64。缺失、多余、错位、重复、异源或相同所有者代次明确拒绝，不返回部分绑定。记录实际调用方借用的行内存范围，区别于引擎分配；不复制稠密事件表、数值数据或新增数值所有者。

运行游标只持真实时间轨迹、真实活跃程序引用及不可变表，下一行只由已接受的真实状态序号推导。普通BE/BDF2实际选择一次、复用下层求解，无右表查询。真实Event沿用该选择，每个实际稀疏二分比较64费用，再调用同一真实Event下层。只有实际发布后才更新活跃程序引用。失败、取消、不相容物理Event和查询拒绝均保持真实当前/历史状态及活跃程序不变；已结束认证但免费，不偷偷积分。工作回执区分授权、预付与未使用部分。

独立分数RC参考使用A(G3,I3)、B(G0.5,I2)、再次A、C(数值相同但真正独立所有者)，计划[0,1,1,2,2,3,4,4]、三次事件行2/4/7，真实的新BE与BDF2均与独立结果一致，末尾等值程序切换是真实代次改变而非有耗时积分；二分查找实际比较2/1/2行。另有真实不相容并联电压源/电容事件，反复显式重试仍保持同一不可变事件行及真实历史。

实际扫描十万条计划行，仅三条稀疏事件，运行最初若干真实步进，而非十万步仿真。参考见 `validation/native-mna-timed-event-roster-v/` 与独立公开资源测试。尚无零/负电导、理想开路、文件/CLI/GUI载体或完整MATLAB兼容。下一轮先完成带独立程序集合和真实分阶段所有权的版本化文本宿主，再接CLI与真实提交状态记录。

默认1,539项、扩展1,577项零失败，58项明确忽略；十万计划行稀疏表单独实际运行。11项公开独立V/R通过Debug/O3/直接1MiB栈；4组私有真实取消测试（含4个实际行、8个二分比较和6个seal边界）通过Debug/O3。49项验收、三套严格Clippy、32项真实查看器WASM ABI、旧Node、80+82+11组历史输出/诊断/状态和24事件真实长记录全部通过。原生CLI及四个离线产物逐字节不变（新API尚未接CLI）。上一轮N5a3a Linux/Windows标准CI单独通过，新远端CI单独验证。
