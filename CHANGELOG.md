# 变更记录

## 1.0.0-rc.1 (pre-release)

- Verified offline Numveris candidate; compiled executables remain 1.0.0.
- See [release notes](docs/RELEASE-1.0.0-rc.1.md) for supported packages, verification evidence, and remaining limitations.


## 1.0.0（私有源码候选，未发布）

- N7d4a：同一ranked CPQR/COD直接矩形欠定最小范数内核，真实3×10万秩2与两组右端、40万输出逐位核验，23专项三模式，2,050/2,086零失败。主脚本接入下一阶段。[接口及证据](docs/NV-NATIVE-DENSE-QR-RECT.md)。
- N7d3b：主Typed VM实际COD脚本、秩容量授权、真实认证与双输出投影；10万×3秩2、两组右端、79项真实CLI、2,027/2,063项零失败。[命令及证据](docs/NV-NATIVE-CALC-DENSE-QR-COD.md)。
- N7d3a：真实可复用直接COD最小范数底层，虚拟三角转置、同一CPQR、两真实右端及原子双输出；10万×3秩2，22专项三种模式，2,015/2,051项零失败。主计算引擎接入下一阶段。[接口与证据](docs/NV-NATIVE-DENSE-QR-COD.md)。
- N7a1：主计算引擎原生CSC输入、真实三所有者及同路径别名、共享SpMV；实际100,003阶和100,003×100,001稀疏矩阵逐值验证，48项真实CLI，1,908/1,946零失败；旧Windows Debug边界夹具收口，远端待验。[命令及证据](docs/NV-NATIVE-CALC-CSC.md)。
- N6b3：通用自适应Text7真实SI文件和schema9 CLI；100,001未知量、500,005观测值、15,667帧、28项独立实际CLI全部通过。紧凑共享错误传递修复本地标准栈问题，1,898/1,936项零失败，远端Windows仍待验。[命令与证据](docs/NV-NATIVE-PHYSICS-GENERAL-ADAPTIVE-FILE.md)。
- N6b2：共用真实自动步长控制器，真实100,001未知量三轮九次求解直到Finished，1,886/1,924零失败。[接口与证据](docs/NV-NATIVE-MNA-GENERAL-ADAPTIVE-CONTROLLER.md)。
- N6b1：共用真实通用稀疏LU和自适应BE三步试算，真实100,001未知量逐坐标比较，1,874/1,912零失败。[接口与证据](docs/NV-NATIVE-MNA-GENERAL-ADAPTIVE-BE.md)。
- N6a7d2：真实Google Chrome离线界面验收，12项完整与8项异常场景、格式切换、真实分块取消均通过。真实截图已入库。[证据](docs/NV-NATIVE-GENERAL-TIMED-PLAN-VIEWER.md)。
- N6a7d1：schema8共享预览、真实长程49状态/24事件、45项实际WASM对照与类型化诊断，1,860/1,898零失败。真实Chromium待远端CI。[接口与证据](docs/NV-NATIVE-GENERAL-TIMED-PLAN-VIEWER.md)。
- N6a7c：schema8单一Rust增量解码，真实40万观测逐索引验证与真实原子失败，1,853/1,891零失败。[接口与证据](docs/NV-NATIVE-GENERAL-TIMED-PLAN-RECORDED.md)。
- N6a7b：通用Text6命令行实际schema8证明和诊断，真实40万观测12,514帧，1,842/1,880零失败。[接口与证据](docs/NV-NATIVE-TEXT-GENERAL-TIMED-OBSERVATION.md)。
- N6a7a：真实Text6工程文件、单一共享上下文、显式线性策略及自动事件名单。独立真实十万未知量，1,827/1,865零失败。[接口及证据](docs/NV-NATIVE-TEXT-GENERAL-TIMED-PLAN.md)。
- N6a6：通用MNA自动不可变名单、真实单次查找/采样和共享历史提交。真实十万未知量及独立10万名单行，1,812/1,850零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-TIMED-ROSTER.md)。
- N6a5：通用MNA定时轨迹复用真实v2调度、单次操作、实际Event及BE重启/BDF2历史。真实十万未知量和20万右侧驱动，1,799/1,837零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-TIMED-EVENT.md)。
- N6a4：通用MNA同刻驱动Event，真实一次右侧采样、终态LU/物理连续及BE重启、BDF2历史；真实十万未知量449999器件，1,787/1,825零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-EVENT.md)。
- N6a3：统一通用MNA动态V/I/G真实单次采样、共用LU/原始物理审计、历史及所有权。真实十万未知量、100001选定I/G，1,773/1,811零失败。[接口及证据](docs/NV-NATIVE-MNA-DRIVEN-GENERAL-ACCEPTANCE.md)。
- N6a2：统一MNA无驱动Initial/BE/BDF2实际通用LU修正和终态认证，保留严格原始方程、物理审计及历史所有权。真实十万未知量35万器件，1,758/1,796零失败。[接口及证据](docs/NV-NATIVE-MNA-GENERAL-ACCEPTANCE.md)。
- N6a1：统一通用非对称稀疏CSC行主元LU，真实因子复用、原始方程审计与确定性资源拒绝，真实十万未知量及双右端，1,745/1,783零失败。尚未接入通用MNA接受。[后端及证据](docs/NV-NATIVE-CSC-LU.md)。
- N5b2g：统一Rust schema7解码与离线查看器，真实事件前态证明、全部40万观测值独立验证，1728/1766零失败；实际Node/WASM新旧接口通过，远端真实Chromium 21项验收随后通过，零外部请求及页面错误。原生构建产物9MiB明确预算（F原8MiB超1000字节），不改O3或数值门禁。 [查看器接口及证据](docs/NV-NATIVE-MNA-OPEN-TIMED-PLAN-VIEWER.md)。
- N5b2f：实际Text5文件和schema7 CLI，真实十万节点40万观测值、真实证明及错误前缀，旧schema6原始输出回归，1711/1749零失败；离线产物重新构建与ABI/Node验证，实际浏览器待远端验证。[可运行示例](docs/NV-NATIVE-TEXT-OPEN-TIMED-PLAN.md)。
- N5b2e：真实自动事件程序表复用调度选择、二分行查找、统一MNA及真实历史提交；真实十万节点，1684/1722零失败。[接口证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-TIMED-ROSTER.md)。
- N5b2d：开路定时轨迹复用真实调度和统一MNA、同刻切换、真实退役与BE重启；原半步秩拒绝留为回归、独立真实十万节点，1667/1705零失败。[接口证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-TIMED-EVENT.md)。
- N5b2c：真实左/右程序鉴权及同刻Event，仅一次右采样，通过统一开路MNA秩及严格物理审计；电容电压、电感电流连续，BE重启，真实十万器件Event，1657/1695零失败。[接口证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-EVENT.md)。
- N5b2b：显式真实驱动开路Initial/BE/BDF2共享接受；每次一次真实采样、参考约束/原始CSC/秩/物理审计，拒绝保留真实历史；真实十万选定器件，1649/1687零失败。[接口证据](docs/NV-NATIVE-MNA-DRIVEN-OPEN-ACCEPTANCE.md)。
- N5b2a：真实V3非负电导驱动，带类型cell9、真实精确/PWL正负零位型与真实Erasure，原有严格接受拒绝schema3，真实私有有效G0/G2共享诊断。实际十万选定、1638/1676零失败。[接口证据](docs/NV-NATIVE-MNA-OPEN-DRIVE.md)。
- N5b1b2：显式开路直接Initial/BE/BDF2，真实同一终态依次参考/原始CSC/秩证明/严格物理，再原有接受谱系；不可证明与奇异区别，拒绝不发表。实际十万节点接受、真实旧新原有工作量对照，1626/1664零失败。[接口证据](docs/NV-NATIVE-MNA-OPEN-ACCEPTANCE.md)。
- N5b1b1：显式源V3真实正负零电导，统一残差/雅可比及物理零分支提前返回；真实模式电压参考诊断，旧接受共用入口强制拒绝含G0源。92独立参考及两项真实十万节点、1615/1653项零失败。[接口证据](docs/NV-NATIVE-MNA-VOLTAGE-GAUGE.md)。
- N5b1a：认证真实CSC非奇异充分证书，精确单例消元与有向弱链式对角占优，真实奇异与不可证明区别；118组精确有理数参考、三项真实十万阶及严格资源/取消，1600/1638零失败，不改变既有求解接受路径。[接口证据](docs/NV-NATIVE-CSC-RANK.md)。
- N5a3b2d：现有离线查看器接入同一真实schema6 Rust/WASM解码器，按普通及Event两类有界采样并保留真实前态见证；1592/1630本地测试、实际新36组ABI及R通过，真实49状态24事件独立对照，真实离线Chromium 18场景通过、零外部请求/页面错误，实际截图已核验。[查看器及证据](docs/NV-NATIVE-MNA-TIMED-PLAN-VIEWER.md)。
- N5a3b2c：原生schema6严格有界增量解码器，逐真实原始帧、选择点完成后交付、错误保持和历史真实；七份真实记录、十万节点12510帧三次真实选中索引，1583/1621零失败；原始CLI及旧协议保持逐字节相同。[接口证据](docs/NV-NATIVE-MNA-TIMED-PLAN-RECORDED.md)。
- N5a3b2b：实际原生CLI及schema6提交状态输出，真实同刻事件、真实接受/交付前缀、实际失败和有界观测；十万连通节点30万器件、40万实际观测逐值通过，1564/1602零失败，四份实际CLI记录与历史173组及长记录独立通过。[命令证据](docs/NV-NATIVE-MNA-TIMED-PLAN-CLI.md)。
- N5a3b2a：版本化可编辑NVMNATEXT4原生文件宿主，任意独立程序、三组真实计费容器、完整EOF后真实共享MNA及当前状态预测；P4真实RC三次事件及十万计划行，1553/1591零失败，历史173组及长记录完全一致；尚未接CLI。[格式证据](docs/NV-NATIVE-MNA-TEXT-TIMED-PLAN.md)。
- N5a3b1：真实不可变稀疏事件程序表，实际逐行认证、有界二分查询与单次选择，共用Event/BE/BDF2；相同值不同真实代次及非相邻复用，失败完整保留活跃程序和历史；十万计划行/三稀疏事件真实扫描，1539/1577零失败，历史173组及长记录完全一致。[接口证据](docs/NV-NATIVE-MNA-TIMED-ROSTER.md)。
- N5a3a：原生不可变精确时间计划schema 2，与统一真实Event/BE/BDF2共享求解，严格同刻与真实历史，不相容事件保持前态；实际跨上下文同描述结构拒绝；十万实际计划行及初始真实步进、1524/1562零失败、旧173组及长记录完全一致。[接口证据](docs/NV-NATIVE-MNA-TIMED-EVENT.md)。
- N5a2：不可变V2正电导驱动与真实同刻Event，实际精确/PWL和V/I/G共享物理求解，真实十万连通节点35万设备/15万未知量，同刻源47.5万W、储能2.5万J保持；1510/1548零失败及173历史原始和长记录一致，旧载体不扩展，无G0。 [接口证据](docs/NV-NATIVE-MNA-CONDUCTANCE-DRIVE.md)。
- N5a1：共享MNA正有限直接电导G10与既有R0/主动无源/动态模式共用同一残差、雅可比与物理审计，真实十万连通节点30万设备/稀疏非零、30万W无源功率，1497/1535本地测试及173历史生产者输出和长事件记录通过。恒定G非开关；旧载体和G0拒绝。[接口与证据](docs/NV-NATIVE-MNA-CONDUCTANCE.md)。
- N4d3d：统一Rust/WASM事件结果离线波形查看，三类真实状态独立标记与有界采样，24次实际Event/Begin及73状态组；1485/1523本地测试、32项真实WASM接口、173组历史原始输出及长记录回放通过；[真实Chromium专项](https://github.com/yuchenmax88-wq/rust-matlab/actions/runs/53047426219)16项和独立资源测试通过，真实截图及证据入库，无新求解器或MATLAB性能结论。[界面与证据](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-VIEWER.md)。
- N4d3c：统一Rust有界schema5记录读取器与8实际记录/全部观察坐标、16项独立验证、完整组与交付分离；1474/1512项测试和162+11项生产器输出逐字节通过。[接口与证据](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-RECORDED.md)。
- N4d3b：可编辑事件工程原生 CLI/schema5，真实提交/候选/输出分离，双事件、96未知量分块、真实资源和取消；1458/1496项测试、162组旧输出逐字节通过。[命令行和证据](docs/NV-NATIVE-PHYSICS-EVENT-PLAN-CLI.md)。
- N4d3a：原生可编辑NVMNATEXT3有限切换计划与作用域文件服务；统一实际序列步骤与标准栈修复、真实十万文本行/首个切换、分配器超额与资源拒绝；1445/1483项本地测试及162组旧输出逐字节通过。CLI下一阶段。[证据](docs/NV-NATIVE-PHYSICS-TEXT-EVENT-PLAN.md)。
- N4d2：不可变借用有限事件计划，显式单动作和真实双提交序号，待重启不重读/收费；十万实际计划行扫描与首个转换，1428/1466项测试、162组旧输出逐字节通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-ROSTER.md)。
- N4d1：声明式真实Event与新段双提交；分别返回真实失败、真实Event待重试与完整回执，无重复Event。十万连通节点/404,054器件/15万未知量真实切换与后续宏步，1414/1452项本地测试和162组旧输出逐字节通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-TRANSITION.md)。
- N4c2c：独立确认既有真实 Event 后显式自适应续算、再次事件及真实缩步重试，15处实际取消；无生产求解器改动，二进制与父提交一致，1405/1443项本地测试及162组旧输出逐字节通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-POST-EVENT.md)。
- N4c2b：真实保留细步终点接续同刻共享 Event，失败完整原游标返回、成功后显式 BE/BDF2；十万连通节点/404,054器件/15万未知量四次真实校正，1396/1434本地测试、162组旧输出逐字节通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT-EVENT.md)。
- N4c2a：真实第二段越阈细步终点与中点原子保留；第一段窄跨越仍真实重算、清除反例及真实取消；十万连通节点/404054实际器件/15万未知量、1389/1427本地测试和162组旧输出逐字节通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-ENDPOINT.md)。
- N4c1：原生同刻驱动事件一致性交易，真实上一状态电容压差/电感电流保持、共享MNA与严格瞬时审计，实际冲突拒绝及BE/BDF2重启；真实十万节点/25万未知量、1380/1418本地测试及162组旧输出逐字节通过。[证据](docs/NV-NATIVE-MNA-DRIVEN-EVENT.md)。
- N4b：同一原生自适应守卫控制器真实缩步定位，实际区间宽度1/32秒、离散跨越消失反例；10组数值（含真实十万节点）、7组资源、162组旧输出逐字节和1373/1411本地测试通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD-LOCALIZER.md)。
- N4a：同一自适应控制器真实 V/A 方向守卫，首次真实区间、未提交状态回滚及实际相邻历史转移；13组数值（真实十万节点）、7组资源、162组旧输出逐字节及1357/1395本地测试通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-GUARD.md)。
- N3e：真实自适应 CLI 与 NVMNA002/NVMNATEXT2 六段载体，复用同一原生控制器和输出、实际取消/EOF及资源核算；82组独立CLI（两种载体十万节点）、7组资源、旧80组逐字节及1338/1376本地测试通过。[证据](docs/NV-NATIVE-PHYSICS-ADAPTIVE-FILE.md)。
- N3d：直接自适应真实轨迹schema4，提交/输出前缀分离、实际功率/能量/二极管回执、写入失败与取消；标准2MiB调试栈真实修复，十万节点60万观测有界流、80组旧输出逐字节及1331/1369本地门禁通过。[证据](docs/NV-NATIVE-PHYSICS-ADAPTIVE-HOST.md)。
- N3c：共享真实认证PWL后继节点，滚动自适应默认节点对齐；实际短脉冲漏过对照修复、12项数值/1项直接资源/5项迁移资源、4项新旧私有取消、十万时间节点、80项旧输出逐字节和1316/1354本地门禁通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-KNOT.md)。
- N3b：真实滚动自适应控制器，严格缩步/增步与终点、真实相邻历史所有权和取消保持；独立9项数值/4项资源/2项私有取消及真实十万节点、80项旧记录逐字节和1300/1338本地门禁通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-BE-CONTROLLER.md)。
- N3a：三次真实共享驱动BE试算、保守V/A表示误差比较和真实半步相邻历史，严格原RC/RL零储能率拒绝保持，独立8项数值/3项资源/1项私有取消及真实十万节点、80项既有记录逐字节和1285/1323本地门禁通过。[证据](docs/NV-NATIVE-MNA-ADAPTIVE-BE-TRIAL.md)。
- N2d10：原生二极管真实原始V1/V2/V3及实时选择协议，单独W/J与认证计数；208项实际专项、60项旧无二极管逐字节对照、1273/1311本地测试通过。[证据](docs/NV-NATIVE-MNA-DIODE-WIRE.md)。
- N2d9：原生非线性二极管真实物理吸收与端点耗能独立，从实际状态求值；严格双层补偿分类求和修复原真实10万节点Power拒绝，原容差不变，1265/1303本地测试通过，文件输出明确拒绝待协议。[证据](docs/NV-NATIVE-MNA-DIODE-PHYSICAL.md)。
- N2d8：共用原生CCCS/CCVS电流控制印章、真实直接支路引用和统一物理审核；51项独立输入/轨迹/规模验收，200004未知量真实平衡、1250/1288本地测试通过。[证据](docs/NV-NATIVE-MNA-CURRENT-CONTROL.md)。
- N2d7：统一原生VCVS tag7，复用真实带支路MNA印章、Volt行、带符号源功率与严格物理审核，二进制/文本及25项独立CLI通过，200002未知量真实平衡验证，1244/1282本地测试通过。[证据](docs/NV-NATIVE-MNA-VCVS.md)。
- N2d6c：原生V1/V2/V3及实时统一通用投影缺陷修正默认策略；旧策略仅显式诊断比较，168组/184次真实CLI、6对/12次资源对照及1238/1276本地测试通过。[证据](docs/NV-NATIVE-MNA-UNIFIED-DEFAULT.md)。
- N2d6b：共享精确约束证明与通用缺陷修正，真实私有候选/比较/采用进度，原严格审核不变；显式 --projected-defect 原真实失败BDF2全步通过，100001未知量原坐标缺陷1→0；旧默认仅作比较，待统一迁移；干净门禁1234/1272、49验收、25专项通过。[说明](docs/NV-NATIVE-MNA-PROJECTED-DEFECT.md)。
- N2d6a：现有VCCS受控电流源进入统一原生物理接受，真实输出端KCL、有符号净源供给、显式额外感测资源计费；固定暂态、独立充分候选物理、真实10万节点百万观测平衡工况、默认1232/扩展1270及离线门禁通过，变动控制电压BDF2当前预测的真实上游Defect拒绝明确未解决。[说明](docs/NV-NATIVE-MNA-VCCS-PHYSICAL-ACCEPTANCE.md)。
- N2d5e：显式实时工作台原生物理修正序列，单次真实V3求解、统一规范解码、选定点与修正证据真实写入/flush后提交；旧严格命令、原生回执及失败前缀保持；调试/优化各7组资源、38/40项CLI、默认1227/扩展1265项和离线门禁通过。[说明](docs/NV-NATIVE-PHYSICS-LIVE-REFINED-SERIES.md)。修正上一阶段真实Chromium同文件重放验收动作，原有断言不变。
- N2d5d：原生离线查看器使用统一规范 schema 2/3 recorded decoder，固定待提交/最近完成物理修正摘要，真实完整状态事务提交，Rust/WASM getter与界面显示；旧严格解码、预览和实时服务不变；调试/优化各266项独立和6组资源、WASM142、默认1225/扩展1263项通过，真实Chromium远端门禁待验。[说明](docs/NV-NATIVE-PHYSICS-RECORDED-REFINEMENT.md)。
- N2d5c：同一原生物理修正接入实际 CLI 文本/二进制范围及全量观测，显式 schema 3 修正证据、真实完整组及失败前缀；RC完整18步，十万节点百万观测实际优化验收通过，116项原生继承资源回归、默认1223/扩展1261项及WASM/Node通过，旧严格记录保持不变。[说明](docs/NV-NATIVE-PHYSICS-REFINED-OBSERVATIONS.md)。
- N2d5b：统一真实滚动双历史及时间计划接入同一原生有界物理修正；实际RC两条路径18步，真实连通10万节点/20万未知量平衡各5步及大规模近零纠偏通过。逐步实际工作量对账及零资源残留；CI显式执行三项规模用例。CLI及记录格式未变。[说明](docs/NV-NATIVE-MNA-SCHEDULED-PHYSICAL-REFINEMENT.md)。
- N2d5a：显式直连驱动BE/BDF2近零储能方程有界修正；同一原生MNA控制器、真实原方程/严格下降/完整物理审核，一次全步长额外尝试独立计费，失败不消耗真实历史。真实RC第8步与固定BDF2小储能率通过，原有CLI及失败记录不改。[说明](docs/NV-NATIVE-MNA-PHYSICAL-REFINEMENT.md)。
- N2d4c：独立离线本地记录查看器HTML/WASM，共用规范帧解码器，真实记录数据状态、范围、首末极值点和配置预算；不会调用求解器或信任记录来源。Rust/WASM及独立验收通过，真实Chrome图形V18项、资源R11组通过，公开真实截图；标准Linux/Windows及30组扩展CI均通过。[说明](docs/NV-NATIVE-PHYSICS-VIEWER.md)。
- N2d4b：共享Rust原生V2规范帧解码器与工作台选定序列实时服务；真实状态组、容量/取消/部分输出事务、真实原生回执与终端传输失败分离。真实十万节点全量流逐帧验证并提取单通道，无第二求解器。[说明](docs/NV-NATIVE-PHYSICS-SERIES.md)。
- N2d4a：统一原生物理宿主新增范围/全部未知量流式观测，真实状态提交、分块计量、失败前缀与所有者释放，无重复求解，原单观测接口不变；10万节点真实连通平衡电路三步输出300003个观测值通过独立验证。[说明](docs/NV-NATIVE-PHYSICS-OBSERVATIONS.md)。
- N2d3a：共享物理宿主内部紧凑错误传播、单一真实失败槽、初始/单步/结束分阶段释放临时回执，保留公开错误和真实资源行为；实际直接库调用 Debug 2MiB 56/56（父版22项栈溢出），优化版1MiB/2MiB均通过，增加跨平台直接低栈回归。[说明](docs/NV-NATIVE-PHYSICS-DIRECT-HOST.md)。
- N2d2b：可编辑带单位的原生物理文本载体NVMNATEXT1，流式真实计量、统一原生求解器、紧凑私有错误、真实EOF和取消；CLI单同步工作线程明确申请系统栈以处理Windows调试栈问题，直接库接口不变。[说明](docs/NV-NATIVE-PHYSICS-TEXT.md)。
- N2d2a：新增用户可直接运行的原生时变物理CLI；真实NVMNA001输入所有者、同一计划/滚动求解、单观测NDJSON、真实接受与输出前缀、显式拒绝及资源账目。含合成RC示例与真实独立数值对照。[说明](docs/NV-NATIVE-PHYSICS-CLI.md)。
- N2d1b：真实不可变时间/方法计划、实际逐项选择、统一原生推进与真实完成态。[说明](docs/NV-NATIVE-MNA-DRIVEN-SCHEDULE.md)。
- N2d1a：统一真实滚动仿真入口，显式BE/BDF2目标，实际双历史所有权轮换及旧状态返回，失败保留真实历史。[说明](docs/NV-NATIVE-MNA-DRIVEN-TRAJECTORY.md)。
- N2c3：驱动BDF2真实双历史推进，前序相邻谱系/同一驱动程序鉴权，复用同一采样、方程及严格固定/变步长离散能量审计。[说明](docs/NV-NATIVE-MNA-DRIVEN-BDF2.md)。
- N2c2：真实驱动接受状态的BE推进，前序与驱动程序真实身份检查，实际目标采样复用于同一求解及离散物理审计，子状态自身持有真实x。[说明](docs/NV-NATIVE-MNA-DRIVEN-BE.md)。
- N2c1：时变V/I源接入同一原生MNA初始方程、非线性控制器、严格物理审计与接受状态，真实样本贯穿全部试验并在发布前释放。无另造求解器或时间推进。[说明](docs/NV-NATIVE-MNA-DRIVEN-INITIAL.md)。
- N2b：同一真实 V/I 驱动表的显式分段线性采样，精确节点仍借用；内部点调用既有 dyadic 插值核并生成一个真实计费输出行，错误/取消释放未提交数据。[说明](docs/NV-NATIVE-MNA-DRIVE-PWL.md)。
- N2a：真实时变独立V/I源数据底座，认证不可变来源、时间及幅值表，精确结点借用真实行、类型化拒绝及资源计费；为统一时变驱动准备，不称插值或实际求解。[说明](docs/NV-NATIVE-MNA-DRIVE-PROGRAM.md)。

- N1d1c：认证真实相邻双历史后接入BDF2状态推进，沿用统一求解以及等/不等步长严格离散物理审计，保存实际双谱系；失败不消耗谱系。[说明](docs/NV-NATIVE-MNA-BDF2-ACCEPTANCE.md)。

- N1d1b：基于真实已接受历史及显式目标时间进行BE续步，复用同一终态、严格物理、实际系数费和发布事务，支持真实分支及独立子所有权。[说明](docs/NV-NATIVE-MNA-BE-ACCEPTANCE.md)。

- N1d1a：真实初始物理状态接受，复用同一非线性终态及严格物理审计；认证私有谱系、真实所有权转移或重用、分离时间与发布费用，失败不消耗谱系。不推进时间。[说明](docs/NV-NATIVE-MNA-ACCEPTED-STATE.md)。

- N1d0：共享真实认证物理诊断，统一 R/V/I/C/L 的端口、KCL、功率、储能和离散能量审计，保留旧原坐标线性行审核；不称为时间状态接受。[说明](docs/NV-NATIVE-MNA-PHYSICAL-AUDIT.md)。

- N1c2b：原坐标耦合残差精化显式策略，复用 GMRES 和精确稀疏行内核、严格区间下降及原始方程复核、真实阶段计费及收据；不新增求解器。[说明](docs/NV-NATIVE-MNA-EXACT-DEFECT.md)。

- N1c2a：原坐标稀疏精确行残差通用提供者，实际认证 CSC/右端/候选、稳定行计划、dyadic 单行累加与缩放幅值界、真实资源收据及类型化拒绝；不加入第二求解器。[说明](docs/NV-EXACT-CSC-ROW-DEFECT.md)。

- N1c1：显式原坐标精确单例证明策略，真实负残差保留、单一共享 GMRES、必要复查、严格原方程审计与实际证明收据；无隐式回退。[说明](docs/NV-NATIVE-MNA-EXACT-SINGLETON.md)。

- N1b：同一原生 MNA 审计修正及有界迭代接入 Initial/BE/BDF2 真实模式与不可变历史；物理 A/V 行容差、独立系数费用及失败收据，无时间推进。[说明](docs/NV-NATIVE-MNA-MODE-CORRECTION.md)。

- N1a：统一 R/V/I/VCCS/C/L/二极管认证目录与结构并集，真实分支类型所有者，Static/Initial/BE/BDF2 共用 F/J 方程评价、历史认证和模式相关单位；系数单独计费，静态求解拒绝非静态结果。[说明](docs/NV-NATIVE-MNA-MODE-EVALUATION.md)。

- D3c：专用资源上下文及 permit 的有界原生 MNA 迭代，初始容差检查、同一审计方向多次阻尼试步、最终表示容差优先或严格下降继续、类型化限制及实际计费；失败不返回中间候选。[说明](docs/NV-NATIVE-MNA-CONTROLLER.md)。

- D3b：统一原生 MNA 候选方向应用，真实 Owned/Borrowed lease、原方向早释放或保留、实际 origin job/context/owner 认证，既有 D2 公开行为不变；无公开多试步控制器。[说明](docs/NV-NATIVE-MNA-DIRECTION-LEASE.md)。

- D3a：原生 MNA 评价真实结果 Parts 与短借用 View 分离，认证所有者校验、原数值/付费/错误/释放行为及公开接口保持，作为后续共享方向 lease/多试步控制器底座。[说明](docs/NV-NATIVE-MNA-OWNERSHIP.md)。

- D2：单次 MNA 修正第三参数迁移至显式阻尼及接受判据策略；共享实际缩放/加法/重评价，表示残差容差和严格有界 merit 下降分开，精确比值比较与真实拒绝/取消账目。无自动重试或全局收敛声明。[说明](docs/NV-NATIVE-MNA-DAMPED-TRIAL.md)。

- D1a：原生静态 Shockley 二极管共享认证 MNA 结构与残差/雅可比评价，紧密参数流、普通缩放 binary64 模型及类型化表示拒绝；无旧固定工程偏压上限，不宣称通用非线性收敛或精确认证。[说明](docs/NV-NATIVE-DIODE-EVALUATION.md)。

- N0c：认证静态原生评价的一次共享 GMRES 修正，原始表示中心方程包络、真实候选重评价及分单位残差验证，实际资源收据和失败前缀。十万节点实际对角修正通过，不新增器件专用求解器或声称普适收敛。[说明](docs/NV-NATIVE-MNA-CORRECTION.md)。

- N0b：已认证静态结构与真实任意迭代向量的原生 F(x)、戳累加误差及 J(x)；借用结构坐标或构建独立精确零紧凑数值 CSC，实际资源收据和原子多所有者提交。未新增数值求解、秩或 DAE。[说明](docs/NV-NATIVE-MNA-EVALUATION.md)。

- N0a：认证真实静态 R/V/I/VCCS 源、共享元件接触目录、可复用结构 CSC；零值/抵消结构保留、参考地与电压支路区分、真实容量及原子双所有者发布。仅结构，不新增数值求解、秩或 DAE。[说明](docs/NV-NATIVE-MNA-STRUCTURE.md)。

- C3d1：实际原生脚本、REPL、Workbench 共用动态标量索引，连续循环/词法函数中按变量下标计算；逐位选取真实单字，保持静态仿射零复制。实际选择器扣费、严格资源与取消、持久事务、checked u128 计数。[说明](docs/NV-C3D1-NATIVE-DYNAMIC-INDEXING.md)。

- T2c2c2：真实同源储能误差指标驱动单次推进自适应控制器，专用上下文唯一许可和三态历史、精确表示时间策略、真实分项拒绝账目与取消证据；不新增求解器或自动降级。[说明](docs/NV-NATIVE-ADAPTIVE-RLC.md)。

- T2c2c1：实际成功 CSC 校验与 B 行修正辅助预付工作证据收口，严格分开已发生的真实付费、失败前缀和未来控制器累计，不改变数值算法、工作费率或普通资源容量。[说明](docs/NV-NATIVE-DISJOINT-PREPAID.md)。

- T2c2b：在同一原生审计试步上增加真实储能容差、历史认证、可证外包平方误差指示器及明确的接受、阈值拒绝、不确定和部分失败证据；尚未自动调节步长。[说明](docs/NV-NATIVE-STORAGE-INDICATOR.md)。
- 更新 Windows 便携源码清单（新指标模块），标准质量 Windows GNU 冷编译超时预算由20分钟调整为40分钟，不减少验收项目。

- T2c2a：将原生隐式真实物理审计与输出提交之间的私有试步事务收口，保留实际拒绝/取消前缀和真实回滚；普通指定步长通过同一接受路径。详见 [T2c2a](docs/NV-NATIVE-PRIVATE-TRIAL.md)。

- T2c1：在共享原生线性物理求解内核上增加真实历史步长认证的指定非等步长 BDF2、带符号的离散能量缺陷和共享电容历史四项精确区间证明。保持原有严格误差阈值；逻辑工作量显式调整，详见 [T2c1](docs/NV-NATIVE-NONUNIFORM-BDF2.md)。

- T2b 原生固定步长 BE/BDF2：认证真实相邻历史、共用残差/雅可比与现有 CSC GMRES，对两个隐式方法统一启用有界源残差修正与通用稀疏行建议，保持原始残差、物理及方法能量门槛和真实资源/取消回滚。Linux O3 94 个实际物理状态对拍通过；默认 1,155/0/25、扩展 1,189/0/25、实际离线 WASM/Node 通过。本次为源码里程碑，远端 CI 待复核，不是正式发布。[范围与复跑](docs/NV-NATIVE-EQUATION-REFINEMENT.md)。

- 公共品牌计划为 Numveris（数理求真），继续保留 `ruat` 命令、crate/API 标识、工程扩展名、文件格式、数学与物理回执及历史证据。
- 仅暂存包版本与相关本地依赖锁、构建验收的版本身份及双语说明；不改变算法、资源门槛、求解器默认策略或许可正文。
- 计划 Linux Compact / Speed 原生核心及共用 Compact 离线页面，Windows 初期仅以 Compact 原生核心为目标；可选交换与记录观测工具独立验收。此新源码版本尚未构建、实测或发布，旧候选的验收不能代替新版。

- 修正 v2 原生 BJT 回归的跨平台工作量假设：严格区分实测 x86-64 GNU Windows（REFUTED 5449 / 259）和 Linux（5457 / 259），UNPROVEN 仍固定 3504 / 255；未验证的目标明确失败。保留旧失败记录，显式 v3 仍使用原 5457 / 259 严格契约；新建受支持工程明确选择已有 v3 声明。不修改算术、求解器、计费、容差、拒绝策略或旧封存内容，不自动迁移。

## 0.9.0

- 新增有界 MAT Level 4/5 文件交换，以及 MDL、SLX、FIG、MLX、PRJ 的限定导入或只读检查。不执行 MATLAB 脚本或回调。
- 拓宽共用电路方程组装的可验证范围，保留各计算模式的明确拒绝边界。
- Windows 便携构建固定 Rust 和 C# 工具链，可独立重建并核验原始 EXE 与 ZIP 字节。见 [0.9.0 验收](docs/V09-ACCEPTANCE.md)。

## 0.8.0

- 新增 `ruat physics` 拓扑电路 CLI：按节点、端子和带单位元件声明生成方程，输出波形、有向物理审计和诊断，不修改旧信号画布。
- 在各自受限的分析模式下支持直流 RC/RL/RLC、单正弦源、四种受控源、理想探头、固定开关、单 Shockley 二极管和独立的接地发射极 Ebers–Moll NPN。固定开关没有事件行为，也不支持任意跨模式组合。
- 增加正则指数 1 RLC 的后向 Euler 与无源直流的稀疏正定求解。数值耗散与物理热分别记录；不声明通用 DAE 或通用稀疏电路能力。
- 质量入口增加 `--no-bench` 选项。CI 配置选择不计时的完整正确性门禁；原命令和原有计时示例仍可独立使用。
- [验收边界与公开复算](docs/V08-ACCEPTANCE.md)。

## 0.7.0

原生信号画布、同会话示波和有界一级类型化子系统。见 [v0.7.0 同包验收记录](docs/V07-ACCEPTANCE.md)。
