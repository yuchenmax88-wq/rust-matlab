# Numveris · 1.0.0-rc.1

**以 Rust 数值内核为基础的离线科学计算与工程工作台。**

[English](README.md) · [简体中文](README.zh-CN.md) · [发行版本](https://github.com/yuchenmax88-wq/rust-matlab/releases) · [研发路线图](docs/ROADMAP.md)

> 发布候选版，并非稳定正式版。Numveris 是 RUAT/rust-matlab 的预览名称；仓库和 CLI 名称保持不变。RC 是发行包标签，包内程序仍保留编译版本 1.0.0。
> rc.1 之后的开发源码可能包含新验收的能力，rc.1 下载包保持原样。详见[后续开发](docs/POST_RC_DEVELOPMENT.md)的验证范围。


## 可以做什么

- 离线运行限定范围的原生脚本、实数及复数矩阵运算和已支持的控制模型。
- 查看已支持的电路、信号流、绘图和带修订记录的工程数据。
- 使用 Windows 原生 Compact 工作台或 Linux 原生命令行；Linux 两档共用 Compact Rust/WASM 离线页面。

## 已验证范围

| 目标 | 已核验候选 |
|---|---|
| Linux x86-64 GNU | Compact/Speed 原生 CLI。默认623项通过、0失败、2忽略，49/49项独立数值验收检查通过。独立可选MAT5构建627/0/2。原相同程序载荷完成24项同主机搬移调用；22项固定 Node/WASM 检查通过，真实浏览器待补。 |
| Windows x64 | Compact CLI 和工作台。原12套便携版测试通过；同一主机两次独立冷构建及官方ZIP组装字节一致。真实5V RC工作流显示501点、5ms约4.96631V；工作台显示点值检查通过，固定参考未核验。 |

从发行版本页面获取对应包，核对 SHA-256，解压并按包内 README 使用。Windows 打开 RUAT.Workbench.exe。Speed 为另一套构建配置，不表示已测得速度优势。

## 当前边界
原生脚本为限定子集，并非通用 MATLAB 解释器。默认 MAT4 支持有限值二维稠密 binary64 实/复数，默认 MAT5 仅限未压缩有限实数 double。独立扩展MAT5和受限压缩MAT7/SLX/FIG/MLX适配器未随包分发。矩阵、工作区、求解器及查看器资源限制不同；当前千万行压力测试仍标记忽略。MATLAB同机性能尚未测量，不宣称完整 MATLAB/Simulink/Simscape 兼容或速度优势。

详见[工作区](docs/WORKSPACE.md)、[路线图](docs/ROADMAP.md)与[许可证](LICENSE)。采用 MIT，随包附适用第三方通知。当前 RC 保持已验收的原 A78 程序载荷，新图标独立构建暂不包含于这些包。
