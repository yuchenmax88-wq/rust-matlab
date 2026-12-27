# C7a1 · Typed request builder and exact source maps (test-only)

[中文说明](#中文说明) · [C7 public boundary design](NV-A03E0C-C7-PUBLIC-MIXED-DESIGN.md) · [C6c cancellation qualification](NV-A03E0C-C6C-EXHAUSTIVE-CANCEL.md)

**Status:** internal qualification of request construction; no new CLI, public API, runtime feature or language support. The C6 compiler and numerical region issuer remain the authority. This step does not execute a mixed program, seal the full control envelope or change the release candidate.

## Architectural contract

A consuming typed builder models sequences, the existing bounded repeat and conditional, direct function calls and one static function definition. Numeric text fragments are supplied as bounded borrowed text. A fragment token belongs to exactly one draft; the finish operation checks ownership, exact-once use and structural limits before assembling the tape. Unused and duplicate fragments are rejected. Numeric text is not interpolated, rewritten or parsed independently.

The tape is the ordered original fragment bytes, followed by one explicit LF after each fragment, including the final fragment. Fragment insertion order and execution order may differ. The current compiler's lexer and parser process the complete tape once. Every actual statement must map wholly into one original fragment; a span exactly on an inserted separator is explicitly synthetic, not assigned to an original character. Unmapped, empty or crossing spans are not silently moved. Existing compiler failures retain their original absolute coordinates; the builder may additionally supply the local origin.

The version-1 request identity hashes an explicit canonical little-endian encoding of ordered input specifications (including column-view policy), typed sequence and numeric-fragment ordinals, comparison direction and both arms, repeat MAX, ordered call arguments and target, ordered function formals/return, and exact fragment bytes. It includes a domain/profile/version prefix; it does not include pointer addresses, runtime values or debug formatting. Two different fragment partitions may have identical source tape bytes but different request identities. This digest identifies a request, not its authority or safety on its own.

Both the old raw-control wrapper and the new typed builder use the same parsed compilation/issuance core. The old wrapper retains its existing original outer witness. The new private issued request has numeric witnesses only; a verified immutable control envelope is the separate C7a2 gate. No alternate numerical implementation or parser is introduced.

## Independent qualification

Seven scoped implementation tests cover eleven frozen public request identities, byte fidelity, origin rules, consuming ownership, shared compile core and cold-path refusals. A separate withheld verifier ran five actual tests covering 44 cases: 17 positives and 27 refusals. Its independently computed canonical encoder, source-span rows, old compiler-issued core rows and counters matched all 439 ordered records, with no missing, extra or mismatched rows. Valid compilation uses one actual lexer entry, one actual parser entry and one immutable source owner; no numeric execution. Tests include reversed source/execution order, different structure over the same tape, CRLF and trailing comments, exact byte caps, malformed input and a cold invalid numeric region.

```sh
cargo test --locked --offline --lib --features runtime-foundation-experimental runtime_a03e0c_c7a1
cargo clippy --locked --offline --all-targets --features runtime-foundation-experimental -- -D warnings
cargo run --locked --offline --example quality -- --full --no-bench
```

Two clean-source Linux full qualification runs each passed 733 default and 801 experimental tests (zero failures, two ignored per configuration), 49/49 numerical acceptance and the actual offline WASM/Node FFT check (8,074 bit components). All seven existing release artifacts were byte-identical to the frozen C5/C6bc baseline. Seventeen old raw CLI responses, the independently rebuilt protected typed host and the full 131,072-byte public-source boundary matched their prior stdout/stderr/exit records exactly. Twenty-four isolated legacy tests replayed 1,447 jobs and matched all 7,254 normalized/trace marker rows (2,913 non-trace records).

The private independent comparison included withheld synthetic inputs, not user data. It verifies this narrow request contract, not arbitrary scripts, full source authenticity, general recursion, MATLAB compatibility or performance. C7a2 must verify and seal the immutable plan once, precompute static resource and execution metadata, and prove replay does not reconstruct the graph. C7b and C7c remain separate production-interface, pricing, interoperability and scale gates.

## 中文说明

C7a1 仅验证类型化请求构建和源码定位，不增加公开接口、脚本语法或执行能力，不改 RC。复用 C6 既有编译器和数值签发内核，而非增加另一套解析器和算法。

请求以消费式类型构造器表达既有受限顺序、条件、循环和直接函数调用。所有原始数值片段按插入顺序逐字节复制，每个片段后添加明确的 LF 分隔符（含最后一个）；编译器针对整体文本实际 lex/parse 各一次。真实语句必须完全属于原始片段，分隔符位置明确标为合成，不能伪造本地源码位置。结构、片段归属、恰好使用一次、容量和冷路径错误均检查。规范摘要保留输入定义、列视图许可、比较方向、分支结构、MAX、调用及参数顺序、原始字节与片段边界，不依赖指针或调试表示。同样文本可因片段划分或结构不同而对应不同请求身份；它不是授权凭据。

7 组实现测试覆盖 11 个预先冻结的公开请求身份；独立验证器实际 5 组、44 例（17 正例、27 拒绝），439 条有序记录全部与独立编码、旧编译器核心和实际源码映射一致，零漏项/多项/差异。正例确认实际 lex/parse 各一次、同一源码所有者、无数值执行。包含不同源码/执行顺序、同一文本不同划分、CRLF、末尾注释、精确上限及冷路径错误。

两次独立干净 Linux 完整构建：默认 733、实验 801 项测试，分别零失败、2 忽略；49/49 数值验收，实际离线 WASM/Node FFT 8,074 位分量核验。既有 7 个发行产物与 C5/C6bc 冻结基线逐字节相同；17 组历史 CLI 原始输出、独立构建的受保护宿主验证及 131,072 字节公共源码边界，stdout/stderr/退出码均完全相同。24 项独立旧回归实际完成 1,447 个任务，7,254 条规范化/轨迹记录全相同（其中 2,913 条非轨迹记录）。

下一步 C7a2：一次验证和封装不可变计划，预计算静态预算及执行索引，并用不同实际输入证明重复执行不用重建图或重新编译。C7b/C7c 再单独验证公开生产入口、价格、组合和规模证据。本阶段不构成 MATLAB 兼容、性能或通用执行的承诺。
