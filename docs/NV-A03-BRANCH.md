# NV-A03-01a · branch-v1 experimental contract
Explicit experimental runtime-foundation-experimental build, same ordinary binary64 engine, new plan 7:

    ruat runtime-experimental --profile ordinary-f64-v1 example.rscript --result Z --plan branch-v1

    A=[1,2;3,4]; X=1;
    if lt(X,2)
      B=cow_set_f64(A,1,2,-0); C=A(:,1);
    else
      B=cow_set_f64(A,2,1,-7); C=A(:,2);
    end
    Z=gemm_f64(B,C);

Scope: one structured if with mandatory nonempty both arms, scalar finite name/number operands; both arms statically compiled and verified from the pre scope. Equal comparison (including signed zeros) selects else. Join requires same bindings and descriptors, not equal backing offsets. No nested control, loops, calls to user functions, sparse operations, scalar indexing or flatten in this explicit slice. Legacy defaults and v4/v5/v6 retain their previous gates.

Only one arm executes through the shared typed VM. Whole binding map commits only after successful post-region and cancellation check. Internal atomic flag checks are cooperative checkpoints, not an OS interrupt guarantee. Prior values and their backing stay immutable.

All regions contribute conservative admission: unique input/plan-owned dense backing, both arms' possible generated buffers, region register/assignment/literal limits, column validation work and inline comparison work. A public response uses the same bounded dense encoder; its reserved bound is included before any kernels. Optional canonical decimal --resident-bytes N is a lower-only numeric-backing cap (max 8 MiB), not RSS. Static all_plan_literal_bytes, potential_owned_output_bytes, and retained_dense_backing_bound differ from selected-path executed_literal_bytes (actual adopted literal capacity) and cow_gemm_output_bytes (actual generated capacities). One-shot created_dense_capacity combines the latter two; comparison is not a kernel. Internally shared preexisting plan literal backing is charged once to the all-region bound. No additional dependencies or unsafe.

## Independent acceptance and reproduction
The bounded experimental slice was evaluated on a fresh Linux native release build of the same source. Independent tests checked 101 actual CLI cases (including 8 withheld synthetic cases, all six named outputs, exact budget refusals, numerical overflow isolation and old raw outputs). Four additional internal test-only independent witnesses exercised unchanged session identity and every lane across cancellation, failed branch execution, rebind and differing parent backing. These are not part of the release binary.
The public reproducible, Python-standard-library gate independently generates its synthetic inputs and checks 16 exact computations, 36 diagnostic refusals, 16 corrupted-record controls and 4 unchanged v4/v5/v6 stdout digests.

```sh
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
python -I -B validation/runtime-branch-v1.py target/release/ruat
# On Windows use target/release/ruat.exe.
```

The example above uses a finite two-dimensional F64 array and both branches must expose the same signatures. The public cap-equality fixture admits 224 bytes of conservatively accounted numeric backing; 223 bytes refuses before execution. It is not a memory benchmark. The inactive arm remains statically checked and charged even though only one arm runs. A well-typed overflowing GEMM is harmless when not selected and refuses atomically when selected. 512 assignments are admitted at the tested exact bound; 513 are refused across both branches. Independent Linux evidence is scoped, and the CI workflow separately tests Windows and Linux. No stable release, arbitrary language compatibility, generic loops, full function runtime, user-visible OS interrupt or performance claim.

## 中文说明

新实验入口 `--plan branch-v1`（计划版本 7，需显式启用 `runtime-foundation-experimental`）不改变默认脚本与 v4/v5/v6。它把原有类型化编译器、区域计划和共享数值虚拟机连接为一个有界的控制流：仅支持一个 `if lt(标量,标量)`、非空 `else`、`end`；两臂先全部进行静态类型和资源检查，只执行被选择的分支，等值（含正负零）进入 else。两个出口的变量签名必须一致，允许不同列视图的 backing。执行失败或内部协作取消保持原有变量和值不变，结果仅在成功后提交。

独立 Linux 原生 release 实际核验 101 次 CLI 调用，包括 8 组预先冻结的合成盲例、各变量逐位结果、资源边界、溢出拒绝及旧版本原始输出；另有 4 项独立内部验证，检查同一计划重绑、全部原值与共享身份、取消/失败事务回滚。公开 Python 标准库验证器复跑 16 项计算、36 项拒绝、16 项篡改记录与 4 份旧版原始输出摘要，命令见上文。在公开算例中，224 B 保守数值 backing 准入、223 B 拒绝；512 条赋值通过、513 条跨分支赋值拒绝。该计数不代表实测 RSS、吞吐量或相对 MATLAB 性能。

这只是通用语言架构的第一条受控分支边，未完成循环、函数、嵌套控制、任意 MATLAB 语法或持久化执行计划，也不承诺真实 OS 中断。Windows/Linux 独立 CI 另行核验。
