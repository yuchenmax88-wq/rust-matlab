# NV-A01-01: finite rank-two copy-on-write (experimental source)

An opted-in plan adds one immutable update to the native experimental runtime.
It does not add MATLAB indexed assignment to the default workspace. A column
selection borrows the original matrix. A write copies the visible column, not
the entire parent. Name assignment alone copies no data.

    cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
    printf 'A=[1,-0,3;4,5,6];C=A(:,2);D=cow_set_f64(C,2,1,-0);\n' > col.rscript
    target/release/ruat runtime-experimental --profile ordinary-f64-v1 col.rscript --result D --plan cow-v1 --resident-bytes 64

For that input, C remains a two-word column with values −0 and 5. D stores
two negative zeros. The result contains plan version 5 and a storage receipt:
one detach, 16 payload bytes copied, 8 bytes written. The retained backing
bound is 64 bytes: 48 for A and 16 for D. With a 63-byte cap, admission fails
before any kernel starts. This is not a bound on parsing, JSON output,
allocator metadata, or total process memory.

This dialect supports finite real rank-two literals, name aliases, one-column
selection and writes with literal, 1-based indices and a finite literal value.
It stages and verifies the entire script before publishing bindings. It does
not implement shared in-place updates, overlapping assignment, arbitrary
strides, general N-D arrays, persistent CLI sessions, or dynamic expressions.
Omitting the plan suffix selects the old version 4 unchanged. The runtime
feature remains disabled by default. The optional resident cap is a canonical
unsigned decimal string between 0 and 8,388,608 inclusive (enter digits only).

    python -I -B validation/runtime-cow-v1.py target/release/ruat

This synthetic CLI test checks column-major words, signed zeros, ownership
receipts, exact memory limits and the old interface. Runtime tests separately
exercise rollback in a live session and re-sealed invalid instructions.


## Independent acceptance / 独立验收

The implementation and separate Linux verification rebuilt the same feature-enabled ELF (SHA-256 `d2284a6ab7e75ddab5df835be14e12c3a8c5e58e4aa82060423f196b813768cf`). The independent build passed the feature gate (704/0/2), default quality (701/0/2, 49/49 ideal numerical checks and actual offline WASM/Node), and 60/60 corrected independent CLI assertions, including eight withheld synthetic cases. The original 58/60 result is retained: two expected bits were wrong because the decimal string `9.31322574615479e-10` was incorrectly equated with exact 2⁻³⁰. Independent rational comparison against adjacent binary64 values established the uniquely nearest word `3e10000000000002`; the original expected word `3e10000000000000` was wrong. A separately versioned oracle corrected those two expectations and rechecked the frozen inputs; no product or tolerance change. Exact, short and negative decimal controls and v4 byte equality also passed. No universal accuracy, performance, general N-D, or cross-platform product claim follows.

实现者和独立验证者分别构建了相同的 Linux 实验 ELF（SHA-256 同上），实验功能门禁 704/0/2、默认完整门禁 701/0/2、49/49 理想数值验收及真实离线 WASM/Node 通过。60 项独立 CLI 断言（含 8 组留出合成算例）在纠正后的独立参考中全部通过。保留原始 58/60：两项参考错误地将实际输入的短十进制字符串视为精确 2⁻³⁰；独立有理数比较证明唯一最近二进制64 位值为 `3e10000000000002`，原预期 `3e10000000000000` 错误。单独版本化修正参考并复跑冻结输入，未修改产品或容差。额外精确、短十进制、负十进制以及 v4 字节一致性控制通过。结论仅限 Linux 的这一显式实验切片，不代表通用 N 维、速度或跨平台能力。
