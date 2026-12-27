# NV-00 · 当前证据可以证明什么

[English](NUMVERIS-NV00-EVIDENCE.md) · [简体中文](NUMVERIS-NV00-EVIDENCE.zh-CN.md) · [架构与验收](NUMVERIS-ARCHITECTURE-AND-GATES.zh-CN.md)

**结论：有界基线 GO；替代 MATLAB、全产品提速和正式版认证仍为 HOLD。** [固定提交](https://github.com/yuchenmax88-wq/rust-matlab/tree/fa0c0aa0379f1237b763de01a59b91e15df46ea6) 的 Git 树为 `68cae1359fbd1fcd5bc2007bd36e4f9850d7c3e7`。本文只披露合成对照，不含客户工程、MATLAB 安装数据或可识别个人的主机信息。

## 1. 实际参加计时的两个程序是否算对
已取回两个归档的 Linux ELF，独立核对**文件字节**，分别用固定的外部 Python/Fraction 裁判复跑，并和各自原有的正确性回执逐字节核对标准输出。**两者均**退出 0、标准错误为空、标准输出均为 1,516 字节；历史与复跑摘要相同。

| | ELF (bytes) | ELF SHA-256 | stdout SHA-256 |
|---|---:|---|---|
| R5 | 3410896 | `62c8fa7dfb0ad1417bc09507837db35132229700baed3c8876913872534cf01d` | `a326a1a13dd46632a5876139ab8d267bcdbf4a6d93113169f06c9c9ae8b9f948` |
| R7 | 3413912 | `6b59d884e7207ead3dbca5a7db753a128b4903335f52c1090db011679069491a` | `3da987f093e02c8b3de972936c91143b232011ddad10ad3b7e225d8625712550` |

裁判 `validation/runtime-foundation-experimental.py` 的 SHA-256：`4f0289fd99b2a4d8374f54bfc775aaa3be31544d9438d92a62db16a117078147`；冻结输入 `validation/f3-ordinary/ordinary.tsv` 的 SHA-256：`78209557d12bbd8a2268b1d02548f4730de2532a60fb92287db8eb1c3b318486`。每个程序各验 18 个稠密矩阵乘法用例（14 个接纳，按串行定义核对 611 个结果位型；4 个拒绝）、36 次字面量输入，以及经过有界 JSON 的 100,000 元素全 1 用例。验证的是带有理数误差界的普通 binary64 契约，不代表任意 GEMM 都正确舍入。

两个 ELF 分别对应 R7 计时预登记中的 old=R5、new=R7。R5 来源记载基础提交 `c0734054b75c703d30596105b8f044ec9147627c`、候选预期树 `6f3de32c9ed8738b3bacb89a8a3cf421b5389945`；文首的树是**当前公开源码**，并非经过见证的 R7 历史构建树。R7 归档保留的 15 个最终源码、回执与文档文件中，13 个与该提交逐字节相同（包含全部 7 个归档 Rust 源文件和 3 个计时输入），2 份说明文档不同。归档不是完整源码树。摘要和复跑没有证明从源码、工具链、编译标志及 CPU 到二进制的完整构建来源链，也没有证明独立构建能逐字节相同。这里不发布历史二进制和原始正确性日志；计时主机的精确 CPU 型号也未记录。重新构建必须使用新的文件身份。CI 单独构建的运行时 Linux ELF 摘要为 `3076e4841294435ed1698a5c44a2455fc83ab72a0292d989f3ba989a1f94c20e`、Windows EXE 为 `d90f5b51b5ac69960b8640cb10f436a33e3b8abe2267163fdbb3250721c4bc8d`；它们均不能代替 R7 的计时文件。

## 2. 实际测了什么
固定的[计时程序](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r6-cli-bench-r2.py)、[R6 HOLD](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r6-native-storage-hold.jsonl)、[R7 PASS](https://github.com/yuchenmax88-wq/rust-matlab/blob/fa0c0aa0379f1237b763de01a59b91e15df46ea6/validation/f3-ordinary/r7-native-plan-pass.jsonl) 的精确摘要见第 5 节。分别从 380 行历史回执重新计算：7 种形状、14 次输出一致性预检、70 次预热启动、280 次计时启动。R5→R6 的计算子组配对中位数比值的几何平均为 **0.995524×，HOLD**，140 个计时对中 68 个变慢；R5→R7 为 **2.055463×，PASS**，140 对中 18 个变慢。预定计算子组仅为 32、48、60 阶方阵；范围是新进程启动到输出完整 CLI JSON。不是纯内核、磁盘冷态、内存、Windows 或 MATLAB 对拍。此次未重新计时。

## 3. 公开验收及命令
下表是该提交日志中的“通过 / 失败 / 忽略”数（8 个任务均成功，rustc 1.101.0）。不同系统及特性分别计数，不能累加。

| | Linux x86-64 GNU | Windows x86-64 GNU |
|---|---:|---:|
| default | [699 / 0 / 2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849/job/160589307466) | [698 / 0 / 2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368849/job/160589307096) |
| native MAT5 opt-in | [703 / 0 / 2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307445) | [702 / 0 / 2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307548) |
| standalone MAT7 adapter | [15 / 0 / 0](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307525) | [15 / 0 / 0](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307193) |
| runtime opt-in | [700 / 0 / 2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307602) | [699 / 0 / 2](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/51940368792/job/160589307408) |

默认完整质量门禁检查格式、Clippy、标准测试、独立的 49 项理想模型解析/集成验收、release CLI、项目与 CSV、离线 WASM/Node；显式不含计时。它不验证真实浏览器、桌面 GUI、MSVC 或 MATLAB。原生 MAT5 可选特性与独立 MAT7 适配器各有准入范围；通过命名合成样例不等于支持所有 MAT 版本、Simulink 模型或商业工具等价。先配好对应 rustfmt、Clippy、wasm32-unknown-unknown 目标、Node 和 Python。在固定检出的仓库根目录执行，输出目录新建且不复用，保留输出和错误。不同构建会覆盖 `target/release/ruat`；比较模式时，每次先复制并记下摘要。

```sh
# GNU/Linux or Git Bash; use .exe for Windows executables.
cargo run --locked --offline --example quality -- --full --no-bench
cargo run --locked --offline --example acceptance
cargo clippy --locked --offline --features mat5-mxdouble-experimental --all-targets -- -D warnings
cargo test --locked --offline --features mat5-mxdouble-experimental
cargo run --locked --offline --features mat5-mxdouble-experimental --example acceptance
cargo build --locked --offline --release --features mat5-mxdouble-experimental
cargo clippy --locked --offline --features runtime-foundation-experimental --all-targets -- -D warnings
cargo test --locked --offline --features runtime-foundation-experimental
cargo build --locked --offline --release --features runtime-foundation-experimental --bin ruat
python -I -B validation/runtime-foundation-experimental.py target/release/ruat
```

```sh
m=exchange/mat7-exact/Cargo.toml
t=exchange/mat7-exact/target
# Only if the locked adapter dependency cache is missing (network provisioning):
# cargo fetch --locked --manifest-path "$m"
cargo fmt --manifest-path "$m" --check
cargo clippy --manifest-path "$m" --target-dir "$t" --locked --offline --all-targets -- -D warnings
cargo test --manifest-path "$m" --target-dir "$t" --locked --offline
cargo build --manifest-path "$m" --target-dir "$t" --locked --offline --release
python -I -B exchange/mat7-exact/validation/synthetic_export.py "$t/release/ruat-mat7-exact" mat7-ci-evidence
python -I -B exchange/mat7-exact/validation/synthetic_mixed.py "$t/release/ruat-mat7-exact" mat7-mixed-ci-evidence
python -I -B exchange/mat7-exact/validation/synthetic_typed.py "$t/release/ruat-mat7-exact" mat5-typed-ci-evidence
```

**混合系统单独验收：**v12 在已准入的 BE/MNA/采样保持规则下允许 1–8 个原生 Shockley 结与 1–8 个预定时刻的开关组合。v13 增加有方向的电阻电流反馈，在驱动或开关改变前从已接受的左状态取值，限 2–4 个传感器及 2–4 个锁定电压驱动。不覆盖任意拓扑、异步执行或连续解收敛性。[v12](G3_SAMPLED_HYBRID_MULTIRATE.md) 和 [v13](G3_SAMPLED_BRANCH_READINGS.md) 分别记录了 Linux 的历史 Decimal80 离散对照：2 种极性 × 3 套网格、18 个工程写法、2,712 个唯一参考行。内置 Rust 测试在 CI 中执行，历史外部差分裁判**本次没有重跑**，不能由 CI 测试总数反推其通过。将以下变量设置为已核实身份的当前程序、分别会拒绝新契约的真实**旧版本**程序，以及两个尚不存在的输出目录。复跑前记录三个程序的摘要；缺少旧版本只能标未验证，不能算通过。

```sh
cargo test --locked --offline --test sampled_hybrid_ports --test sampled_multirate_ports --test feedback_branch_reading
python -I -B validation/check_hybrid_multirate.py "$NEW_CLI" "$PRE_V12_CLI" "$NEW_OUT12"
python -I -B validation/check_branch_readings.py "$NEW_CLI" "$PRE_V13_CLI" "$NEW_OUT13"
```

另以**归档 R7 可选运行时 ELF**复跑（不是新建的默认程序）：频域脚本退出 0；滤波工程 PASS，501 个样点；数字框图退出 3（unchecked），在 6 ms 读取保持值为 3 V，采样命令退出 0。合成串联 RLC（5 V、4 Ω、10 mH、100 µF；步长 10 µs、终点 30 ms）框图和物理路径均输出 3,001 点，退出 3；与闭式解核对，最大电压绝对误差 7.664e−10 V，电流绝对误差小于 7.814e−11 A。独立波形对照不是引擎给出的 PASS、能量认证或 MATLAB 对拍。

## 4. 固定源码预检和不完整计时回执的拒绝测试
该提交的 `run-demo.cmd` 在 Git 中保留 CRLF，但受文本属性影响，即使字节完全一致也可能显示已修改。Linux 上只对这一文件设窄例外：其余跟踪、暂存和未跟踪文件必须干净；该文件必须为不可执行的普通文件且原始 Git blob 一致。不要重置或重写用户文件的行尾。

```sh
set -eu
test "$(git rev-parse HEAD)" = fa0c0aa0379f1237b763de01a59b91e15df46ea6
git diff --cached --quiet HEAD --
git diff --quiet -- . ':(exclude)run-demo.cmd'
test -z "$(git ls-files --others --exclude-standard)"
test -f run-demo.cmd && test ! -L run-demo.cmd && test ! -x run-demo.cmd
test "$(git hash-object --no-filters run-demo.cmd)" = "$(git rev-parse HEAD:run-demo.cmd)"
```

两份计时回执均应**先**核对第 5 节的固定 SHA-256。以下补充测试验证，少一条预检，或用重复行补齐到 380 行，仍必须拒绝。两份原件和两类反例均已测试；不启动计时工作负载。配对样本及阈值的数值复算仍按架构文档执行。

```python
import json, hashlib, subprocess
from pathlib import Path
from collections import Counter
def check_preflight(rows):
    if len(rows) != 380 or rows[0].get('type') != 'prereg':
        raise ValueError('row count/header')
    names = [x[0] for x in rows[0]['cases']]
    if len(set(names)) != 7:
        raise ValueError('case count')
    expected = Counter((name,route) for name in names for route in ('old','new'))
    pre = [r for r in rows if r['type'] == 'preflight']
    if Counter((r['name'],r['route']) for r in pre) != expected:
        raise ValueError('preflight coverage')
    if any(r['exit'] != 0 or r['stderr_sha256'] != hashlib.sha256(b'').hexdigest() for r in pre):
        raise ValueError('preflight execution')
    if any(len({r['stdout_sha256'] for r in pre if r['name']==n}) != 1 for n in names):
        raise ValueError('preflight parity')

for stem in ('r6-native-storage-hold','r7-native-plan-pass'):
    rows=list(map(json.loads, Path('validation/f3-ordinary/'+stem+'.jsonl').read_bytes().splitlines()))
    check_preflight(rows)
    pre=next(i for i,r in enumerate(rows) if r['type']=='preflight')
    k=next(i for i,r in enumerate(rows) if r['type']=='preflight' and i!=pre)
    for bad in (rows[:pre]+rows[pre+1:], [rows[k] if i==pre else r for i,r in enumerate(rows)]):
        try: check_preflight(bad)
        except ValueError: pass
        else: raise SystemExit('missing preflight silently accepted')
print('both receipts pass; omitted and duplicated preflights rejected')
```

## 5. 机器可读的 SHA-256 清单
UTF-8 JSON。每条摘要取自 `git show <固定提交>:<路径>` 的原始字节；分组列出门禁入口、具名输入、回执和契约。其余传递性的生产与测试源码由整个 Git 树绑定。它**不是**编译器、系统库、构建环境或二进制的完整清单。

```json
{
  "default": {
    ".github/workflows/quality.yml": "61aed900b1a17a9af67605d3e91c585091c9f82e9d3adfc2ecfeadea58bff4cf",
    "Cargo.lock": "c8adabf8e58728626ca975b71a4388af56de999c19b7f68ab696cc80ab31c404",
    "Cargo.toml": "35df7cab58ec521e3ec6355921249ac87183d16b773b1f3dd4b8f8773cb84222",
    "data/catalog.tsv": "272e1067b42bb0ec02b32bbe427797e08e9d3e8502ff0f8c8aff8335b778fb44",
    "data/thermal.tsv": "b850e88f5a93ee1d1137daf43f2bb01989fe01cf8dc69f73c68b219d13a04a76",
    "examples/acceptance.rs": "a6cb3f7f62f742695d685efcd98a279363cbeff57866db2bc938f5f51492cc23",
    "examples/fit.m": "5acc6296b835a7d72f95d8c289d3a24e1899f60480e3edbddf2212062a6e1cde",
    "examples/frequency.m": "ca624c2e5d3be528e7e687d995e9279aa08bafae3448e1ad66b47d2020d7fc31",
    "examples/offline.rs": "80f6af8bdaa99f8a7c240e6b1739b2d6b0e0ed4840c9b964fcbb5b1317a13524",
    "examples/quality.rs": "80fbd9aad914c9292dfea400fe0edda38c3b7bc820073e2754fc5539ca486084",
    "examples/sparse.m": "f93c2e662b0cf63ba1880d8cabce4bec0563410af09362e10ca245fcef09f41b",
    "projects/digital.graph": "652f36aba769f6e83f7f8a8b83371035223fa3cea174889f43c49d73497d39c2",
    "projects/filter.ruat": "f369f8c77cd6856ef3e962fa3947c8b3aa1887eb64ca2b29f86fcda6683fdc8b",
    "projects/heating.ruat": "43520f83d4c19ebe3c0011999a616ded740df3f99eb655d62463c258afa6af02",
    "projects/motor.graph": "10d70fe03865a87ed76b46b122bcce02b54f6b5e0df6f4b82ae1cd65ccd22107",
    "projects/rc-locked.ruat": "0f35b66acd6e03b758e94f62b497a3b7ede01cf24e10d1313b02166793b10e30",
    "projects/rc.graph": "2c9759a300ff1ad4bf4e5eb15aaddc987cf4e6c30767ca70bf230806a7554145",
    "projects/rc.ruat": "bb97024f56aca28fb005bf32451db21c86abf926a10db26fc561065aab39533f",
    "projects/rlc.graph": "8b4538574c191efa53a93ed2395714849237913e06d184ea5dcba7386791f9ca",
    "projects/rlc.ruat": "f501090b0a6e75a2a22eaa393185793f459fc686b723d385d41d37770c479580",
    "projects/spring.graph": "858f6dfcef3ca9780648651441fe52fbf05a4c9cc5af694034d3941716376661",
    "projects/tank.graph": "e66aff518fb716944e3e536f5401151ca98aaa4a6231a29d84d6ac98abbfd9b5",
    "projects/temperature.graph": "18be26ea6b66b7b45ff3abb081fe112983eb1132485fbfddc71ebda628715fef",
    "ui/bridge.rs": "235f032d15d73a71bb61773f0bb6932614fd3b0fb64653b8eed9343c9e2c0f2c",
    "ui/workbench.html": "6c2eae2e8659d5885d61e3a91bfef6ef06813816fe22a73c0c5fd436632a1ebd",
    "validation/check_offline_axis_reduction.mjs": "69e8eb832d306e0fe484bd807dbdce48835652888375df9878c4206fccc6cf6f",
    "validation/check_offline_fft.mjs": "fa77ea59da884d52bb9dc7c902e1b45e047459c5a5d7d3862d9b86f13a2b8e2e",
    "validation/check_offline_numeric_download.mjs": "e6b3dc42f4cd8e583ad78b678a78bc9057e281754b1ceb525a705a072e5fcf12",
    "validation/check_offline_open_events.mjs": "3cb4b3aac3a35e8976a1994955759bad82b3667f5313ea1d63f583134b8822c0",
    "validation/fft-native/radix2_holdouts.tsv": "0c84a233237262e24dbb006450363127fa70eaf0f062758c6dadc42200839c85",
    "validation/fixtures/g3_offline_review/c25-verified-envelope.b64": "ec45188240f1f30200a52c4262e847a3ecad4bcaa3f8a763ddcdac04f27059ac",
    "validation/fixtures/g3_project_review_carry/intended/receipt.json": "45882dc0bd71253cf4bd34eda94c57b3d42de3a841c579a8aae2f90b61b9a796",
    "validation/heating.csv": "b06e3ab82ac5cddc37a3548275261a56f4110f2533267ddf5f1759230f1a4cd7",
    "validation/offline.mjs": "901a40622141a5b53e55b38fe93d04b3a9e9d11128b92ea650e19385faa577ba",
    "validation/offline_numeric_page.mjs": "7d9b75c7c56a56bc75b253487c353bd9d0358b77916fb4f3e869a3bef0424e51",
    "validation/v04.rs": "85e8f8592c5d1ea56c68bb7a296b243b40acfe101be00b4b4d720d30b2591608"
  },
  "ordinary": {
    ".github/workflows/opt-in-quality.yml": "7171cdefa7d23e72eb295f3f4e2292bcc6ecba057e150fa8633ce933b450fda8",
    "examples/runtime_ordinary.rscript": "fa143e97c6b30a3062f018b0d4b3ec3a77cda1897ea3974a2b15ab8989c7c2db",
    "tests/runtime_experimental_cli.rs": "312724609ff0854749729e2e808fa5c489e1b110f8d4ba278a9c4db728d06ace",
    "validation/f3-ordinary/freeze.py": "fae2041efe022451514b7c5614b0e81b231ca8d75367cec3f4b809738ecab7e8",
    "validation/f3-ordinary/ordinary.tsv": "78209557d12bbd8a2268b1d02548f4730de2532a60fb92287db8eb1c3b318486",
    "validation/runtime-foundation-experimental.py": "4f0289fd99b2a4d8374f54bfc775aaa3be31544d9438d92a62db16a117078147"
  },
  "timing": {
    "validation/f3-ordinary/r6-cli-bench-r2.py": "1f0ea3a877977dd3fe4cd78ce7bcfe4cede4a4f07676a0366c22364118b63439",
    "validation/f3-ordinary/r6-native-storage-hold.jsonl": "2405280eefae780610a10064cd63fbadef2ff969743076f12fbe131b8eabe32b",
    "validation/f3-ordinary/r7-native-plan-pass.jsonl": "2a13e8f707ec11d560fc2ac6ad0f16e64008a3584ca9990a9a92c85e5b7785af"
  },
  "mat5": {
    ".github/workflows/opt-in-quality.yml": "7171cdefa7d23e72eb295f3f4e2292bcc6ecba057e150fa8633ce933b450fda8",
    "tests/v09_mat5.rs": "8f8ea2f7c187a8cab6a7d5215e0ef02d7e7bfaf1ce863ca4cc1561b584a89355",
    "tests/v09_mat5_mxdouble_experimental.rs": "ddcba36369e67adbfdf21c6fa586970c5d3371039805c10b904ed0ac2bcf0191"
  },
  "mat7": {
    ".github/workflows/opt-in-quality.yml": "7171cdefa7d23e72eb295f3f4e2292bcc6ecba057e150fa8633ce933b450fda8",
    "exchange/mat7-exact/Cargo.lock": "aa302098993fa43a8dd36fa9af3fa9c82d614f18d0023cfb9362289d09d5ec48",
    "exchange/mat7-exact/Cargo.toml": "550e18c8a0f9a6b210efc77842bb7bfcdcf164256da4d1a62d70f17ac42b2de0",
    "exchange/mat7-exact/tests/transport.rs": "dae6be6b9b1420ff6c12b4760f7025c7a416f7741af36452683762f7ee2d2163",
    "exchange/mat7-exact/tests/typed.rs": "84254e5c64cff4c9085be3b8ee3ecf564a4c60eb412edc1842708edbf05ce1c1",
    "exchange/mat7-exact/validation/synthetic_export.py": "058e3d49ac0f0a9b3cd0e9b52cd8f1651008e2923ba85b2769af427754a8c808",
    "exchange/mat7-exact/validation/synthetic_mixed.py": "dc9e176970b2b48adf1be6c3048f1322a0da68b81ae18479f7908841e2cecb9f",
    "exchange/mat7-exact/validation/synthetic_typed.py": "9ae3d1987dc099d85253279f8b4a29b8f6a23759b32cd385304b48673eaf48e6",
    "exchange/zlib-bounded/Cargo.toml": "1e9d9c4bd1b13ec88924530b387f7b3f4844554b2229f25a4de1b54419e7d716"
  },
  "hybrid12": {
    "docs/G3_SAMPLED_HYBRID_MULTIRATE.md": "9d68bb210d54952e18ff0c4ad39fa158b2e56f1b5237cc8963a84715f3c60030",
    "tests/sampled_hybrid_ports.rs": "40513fa22f486916ae341b697b965b3f7c19aa052aba4596429f3038e7cc8e20",
    "tests/sampled_multirate_ports.rs": "f6e1fa4153fc6aac20053fb63cdce8debf43d6d852adb3a3803f90f8b58e4702",
    "validation/check_hybrid_multirate.py": "f6a200170508996a9b0dcdb37c94090aac27cf9162308f8d3a34e233deb3ef5a",
    "validation/fixtures/g3_hybrid_multirate/controller.graph": "518b2f66565fed56b5f1d13e5a19fe83bf3b87eb03fdcc99e34fa3d76ebc5d56",
    "validation/fixtures/g3_hybrid_multirate/feedback.lock": "1b15df76def4a165eb35a4fd0333276a0196174f265d49204649ca1c1d4af6d8",
    "validation/fixtures/g3_hybrid_multirate/plant.lock": "98051dbbdcdb93a58e75c31dd148bfe63a2a904bd55920338ffd926deedebd6d",
    "validation/fixtures/g3_hybrid_multirate/plant.physics": "33f0a39846c9baabb3e748a1a23dc626d8a3f41c05379a4c5b06cbdb3084e44f",
    "validation/fixtures/g3_hybrid_multirate/plant.tsv": "381026f88173b9fe44a02dd120beef7d491c7b1d843a631e84e90910359314c2",
    "validation/fixtures/g3_multiport/circuits.py": "0cc905bd0493688fd04309cfcf608d8edc29ec425b4ecfe419579fc3563d04ad",
    "validation/fixtures/g3_multirate/circuits.py": "5ee3121caf0c70da46f463317a2de95062667f38cf51d2860b1a0983e6f5beed",
    "validation/fixtures/g3_scheduled_bank/circuits.py": "54a4a8ea5c339c25d388a3a4b0127c33021bb6b937d7cfb3315b681f7a93e1a0"
  },
  "branch13": {
    "docs/G3_SAMPLED_BRANCH_READINGS.md": "7ededfa00f6399d417c53073b72e473cd87bd1232ad7cb3cc8008b6eb6c5c884",
    "tests/feedback_branch_reading.rs": "0b59e733c65f2979a2740728f9332a064cc11bd3073949d33bcb5752913c6406",
    "validation/check_branch_readings.py": "21a5b9ea8d25b6afc11d75aa9b9f1faec2e484bdca6a977dd09245bdea9055ef",
    "validation/fixtures/g3_multiport/circuits.py": "0cc905bd0493688fd04309cfcf608d8edc29ec425b4ecfe419579fc3563d04ad",
    "validation/fixtures/g3_multirate/circuits.py": "5ee3121caf0c70da46f463317a2de95062667f38cf51d2860b1a0983e6f5beed",
    "validation/fixtures/g3_scheduled_bank/circuits.py": "54a4a8ea5c339c25d388a3a4b0127c33021bb6b937d7cfb3315b681f7a93e1a0"
  }
}
```
