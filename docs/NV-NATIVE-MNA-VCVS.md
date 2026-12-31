# Native voltage-controlled voltage source (VCVS, N2d7)

One additional canonical native device is now supported in the existing shared
MNA evaluator and accepted-state trajectory: tag 7 with packed topology
[7, output+, output-, sense+, sense-]. Its single parameter is a finite signed
dimensionless voltage gain, including positive, negative and signed zero.
The text spelling is VCVS, with unit token 1. Sense terminals are distinct
valid nodes/ground, draw no current, and may overlap the output terminals.
The existing source binding and sorted CSC union deduplicate actual contacts.

The device introduces one branch current unknown (A) and one equation (V):
output voltage minus gain times sense voltage equals zero. Output KCL uses
the actual branch current with opposite signs at the two output terminals.
The implementation reuses the shared existing VCVS linear stamp; Static,
Initial, BE and BDF2 evaluation use the same residual/Jacobian machinery.
Initial/BE/BDF2 native physical acceptance reads the actual branch current,
checks the controlled voltage using outward intervals and the existing strict
relative guard, counts signed source supply/absorption, and retains the
unchanged KCL, storage, power and energy checks. No additional solver,
automatic fallback, lower tolerance or hidden drive is introduced. Static
physical audit remains unsupported, and no new public Event API is claimed.

Binary NVMNA001 and SI text use the same actual shared runner. A VCVS gain
is not an independently driven V/I supply; a gain drive is explicitly refused
in both carriers. Legacy native DC-only route keeps its established whitelist.

## Logical resource contract

The 5-word source record keeps the existing source scan tariff. Added real
controlled-branch work is separately paid: Count +8, Emit +16, evaluator +64,
physical +64 per VCVS record. Count-derived admission accounts for the extra
emit credits. All old tag0..6 tariffs retain the existing terms. Additional
role accounting records actual checked controlled-law scalar scratch, not
new matrix owners. The independent resource regression checks real overlapping
contacts (7 emitted / 6 CSC unique), signed zero, one-short caps, invalid
endpoints, checked overflow, unsupported gain drive, and actual cancellation
at four paid boundaries with no published owner or leak.

## Actual independent verification

The optimized Linux executable SHA256
74010cbaf80b82eba181e71cbafcdcb741d61f450e277c143760ac3dc310f695
passed 25 independently authored CLI outcomes, including 16 complete small
binary/text calls, seven genuine typed malformed refusals, and two genuine
selected scale calls. Both fixed-step mixed R/C/L BDF2 decks complete all four
states; both unequal-step decks complete all three states with the actual
current predictor, strict independent Fraction voltage/KCL, signed power and
energy checks. The genuine large equilibrium deck has 100,001 electrical
nodes, 200,002 unknowns, 300,000 records and three complete accepted states.
The two selected ranges independently verify 12 boundary observations and
three last-branch observations, with actual logical peak resident 56,800,240
bytes. No wall-clock or general convergence claim.

Five public Rust tests and one private paid-boundary test passed: direct
Static/Initial/BE/BDF2 exact F/Fsum/J, correct Volt/Ampere rows, overlapping
CSC dedup, actual wrong-voltage audit rejection, mixed storage derivatives,
ownership/fees and actual cancellation. Reproduce the independent CLI oracle:

    python -B validation/native-vcvs/verify_vcvs.py target/release/ruat --logs /tmp/native-vcvs --scale range

See [independent authored fixtures and oracle](../validation/native-vcvs/).

## Final local gate

Default 1,244 and expanded 1,282 tests passed, zero failed (41 ignored in
each configuration). Strict fmt/Clippy (default, no-default CLI, expanded),
release, 49 independent acceptance checks, offline WASM/Node and CLI smoke
all passed. The first complete gate detected the test-only Rust source was
missing from the portable Windows roster; the inventory was corrected and
the full gate rerun, without changing the product or test assertion.
Previously published exact RC6 and genuine RC18 refusal streams match the
explicit original comparator byte-for-byte; all 168 prior independent unified
default groups re-ran successfully against this same Release. The 25 new
VCVS scopes also re-ran successfully. GitHub CI is a separate gate.

## 中文说明

VCVS（电压控制电压源）加入统一原生 MNA。使用无量纲有限带符号电压增益、
合法且可重叠的感测端和输出端、真实支路电流 A 与电压约束方程 V。感测端不取电流，
输出端真实 KCL，带符号源功率参与统一守恒审计。复用同一稀疏印章、求解和物理
审核，禁止隐式降级，旧器件计费与容差不变。支持二进制/文本、既有
Static/Initial/BE/BDF2 评价及 Initial/BE/BDF2 物理接受。VCVS 增益驱动不支持。
独立25项CLI（16小算例、7错误拒绝、2规模）全部通过；混合RLC固定与不等步
BDF2真实轨迹完整通过。100001电气节点、200002未知量、300000器件，真实3
步及15个选定观测通过。这是逻辑内存和真实范围验证，不宣称速度或整个 MATLAB
兼容。
