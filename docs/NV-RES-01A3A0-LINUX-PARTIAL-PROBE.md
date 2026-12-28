# NV-RES-01a3a0 — Actual Linux partial resource observation

[中文说明](#中文说明) · [Adaptive resource architecture](NUMVERIS-ADAPTIVE-RESOURCE-ARCHITECTURE.md)

Enable `runtime-linux-resource-observation-experimental` for `resource_context_v1::linux_observation_v1`. This is an offline, standard-Rust read-only Linux probe, not OS reservation or a complete automatic hardware policy. It reads fixed local proc paths for the current process, with a caller-provided 1 MiB scratch area (bounded parser control-plane workspace, not a scientific computation limit). Uses only its required scratch prefix and bounds each file body to 65,536 bytes plus one EOF probe byte; cancellation checked through bounded reads, no retry loop, external command, unsafe, network, privilege or OS writes. Non-Linux returns explicit UnsupportedPlatform (entry cancellation takes precedence).

The actual observations are soft address-space limit minus bracketed maximum VmSize, strict mode2 committed memory remaining (when applicable), bracketed minimum MemAvailable, and a standard-library available parallelism diagnostic hint. Known zero is a real exhausted estimate. Explicit unlimited soft address cap and non-strict commit mode are NotApplicable for those limits only, not an allocation guarantee. Relevant field grammar, duplicate precedence, unit conversion/overflow, mode/limit change and unavailable facts are explicit and conservative.

**Never fill an unknown dimension with an optimistic number.** Full cgroup hierarchy visibility has not yet been implemented in this slice, nor a filesystem quota-aware disk provider; group, disk and effective workers therefore remain Unknown/UnsupportedProvider even if the standard-library worker hint is positive. Actual strict adaptive policy correctly refuses incomplete required observations. A separate explicit finite budget may be selected by the caller for supervised work; no automatic fallback or conversion of an existing adaptive context. Later verified cgroup hierarchy and quiescent actual capture gate are separate.

## Verified scope

Independent 43/43 frozen synthetic cases exercised actual parser/reader behavior and exact nine-event order. Two real fixed-path public Linux probe tests passed in optimized build, including exact typed cancellation/short workspace and independently corroborated actual partial observation. On a cloud run the observed address/commit were NotApplicable, physical estimate Known(4,071,092,224 bytes, time-dependent), standard hint9, group/disk/effective workers all Unknown; strict resolver refused ProcessGroupRemaining rather than report adaptive success. The actual test prints only numeric facts/reasons, not raw proc records or private paths. No production cgroup interpretation or hardware reservations are claimed. Independent portable fixtures and generators are in `tools/nv-res-01a3a0`.

See primary documentation: [Linux proc](https://docs.kernel.org/filesystems/proc.html), [overcommit accounting](https://docs.kernel.org/mm/overcommit-accounting.html), [RLIMIT_AS](https://man7.org/linux/man-pages/man2/getrlimit.2.html), [cgroup v2 and namespaces](https://docs.kernel.org/admin-guide/cgroup-v2.html), [Rust worker hint](https://doc.rust-lang.org/std/thread/fn.available_parallelism.html). Cgroup namespaced root can hide ancestors; missing mount, partial visibility or locally unlimited values cannot establish globally unlimited resources.

Final integrated Linux strict Clippy and combined full tests passed (788 passed, 0 failed, 4 ignored; two F64 scale cases separately run). Optimized parser group and both actual public probe tests passed. The public synthetic fixture JSON and generated Rust child reproduce byte-for-byte.

## 中文说明

这是 Linux 实际只读硬件相关资源观察的第一片：用明确的调用者提供 1MiB 控制面暂存空间，有限读取当前进程与系统 proc 资料，获取软虚拟地址额度、严格提交内存估计、实际物理可用内存估计及线程参考数；不改系统，不启动外部程序。资料缺失、无法读取、异常格式、两次采样不一致均明确标注未知。

当前尚未验证完整 cgroup 层级、不具备实际磁盘容量提供器与有效线程总额度证明，故这三项保持 Unknown，不把未知当作无限。现有严格自适应档因此正确拒绝不完整观察；用户可以显式选择独立有限预算档，但不自动放宽策略。独立 43 项模拟数据解析与 2 项真实 Linux 只读探测通过；实际内存数值随时变化，并非硬件保证。后续完整 cgroup 祖先路径、命名空间与采样事务将单独验证。
