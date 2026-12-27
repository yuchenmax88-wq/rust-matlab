# NV-A03e0b2b1 · Original control-envelope witness

## Motivation

The preceding numeric-region witness preserves the original typed
numeric plan digest. It cannot detect moving a complete genuine
issued region to another valid control slot. This is separate from
checking each arithmetic region: correct numbers can still be
computed in the wrong branch or incorrectly composed job.

For the public synthetic example, evaluate
`if lt(N,0);Y=A;else;Y=B;end;` with N=-1, A=[3,5], B=[7,11].
The original branch returns [3,5]. Previously swapping the complete
yes/no regions and recomputing the old enclosing checksum could pass
old admission and return [7,11], because both regions keep their
original numeric witnesses. The separately authored reversed source
is valid and must still return [7,11].

## Design

Each compiler retains the original outer checksum after constructing
all of its static metadata:

- Branch: ordered pre/yes/no/post region seals, predicate registers,
  predicate span, join signature and source identity.
- View: typed numeric seal, version and ordered input guards,
  including backing and layout metadata. Both dense and sparse
  compile paths share one finalizer.
- Host: ordered declared input specs, guards, selected engine and
  nested seal.
- Repeat: source and repeat metadata, ordered region seals and
  derived entry/closure capacity signatures.
- Function: source, header and static frame/call ordering,
  count/depth and derived occurrence/region guards.

After the complete existing checks (including actual bindings,
resource limits and old semantic checks), compare the issued numeric
witnesses first and the outer checksums second. A stale original
outer checksum returns `R_IR_CONTROL_WITNESS` at root, before
numeric execution or a partial commit. A composed job checks both
numeric hierarchies, then both outer hierarchies, before its producer.
An isolated host stage passes only a fixed-size parent witness pair
through the existing actual engine admission; it does not repeat
binding or admission, and legacy entry points remain unchanged.

Existing checks, including the repeat source metadata and exact
function call-site comparisons, are still authoritative and preserve
their error precedence. The new check uses the existing checksum
algorithm without adding its data to legacy identity, wire schema
or numerical resource receipts. Normal replay and rebind do not
reissue or re-lower source.

## Reproduction

```sh
cargo test --locked --offline --lib runtime_a03e0b2b1
cargo test --locked --offline --features runtime-foundation-experimental --lib runtime_a03e0b2b1
```

Tests exercise true previously issued whole regions, new authored
sources, unissued in-memory drafts, mixed stale numeric and outer
witnesses, sparse prior-held backing, zero-repeat bodies, static
function metadata, host binding, and paired producer/consumer
admission. They use actual preflight, numerical execution and issue
and VM entry observers, not just checksum comparisons. The public
example retains the same numeric result and plan identities for
valid input; its edited envelope now refuses before any VM entry.

## Boundary

This is bounded in-process consistency, not independent compiler
correctness, a serialization format, cryptographic source
authentication, or an external executable IR importer. A completely
new legitimate compiler-issued envelope is not an error. A
coherently forged original witness, or replacing an entire
legitimately issued plan, requires a separate comparison against
explicitly trusted source and compile request. That is the next
architecture gate. The RC is unchanged; no MATLAB performance or
compatibility equivalence claimed.

## 中文说明

数值区段本身正确，不代表整个控制关系正确。例如 N=-1、A=[3,5]、B=[7,11]，
原分支应输出 [3,5]；若交换两个已正确签发的分支区段并重新生成旧外层摘要，
旧准入仍可能输出 [7,11]。真实改写源码后独立编译的反向分支则是合法程序。

本阶段分支、视图、宿主、循环和函数计划均保存首次外层摘要。运行时依次完成
原有完整预检、数值区段凭据、外层凭据；两阶段任务在首个生产者开始前先核验
双方所有数值凭据、再核验双方外层。单独宿主任务把固定长度父层凭据传入既有
实际引擎预检，不重复绑定、编译或准入。错误在首个 VM 之前返回
`R_IR_CONTROL_WITNESS`，不提交部分结果。所有现有错误优先级、公开计划 ID、
资源预算、数值结果及协议保持。

这仍是有限的内部一致性检查，不是外部源码认证、完整语义等价或可执行 IR
导入机制；完整合法新计划必须仍能执行。下一阶段以独立可信源码与编译规格
进行逐字段比较，不在正常重放中重新编译。RC 不变。
