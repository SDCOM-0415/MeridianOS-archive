# 布局 A：制备裸 ROOT 前核对同一份 PE 内的早期镜像（宿主组件）

2026-12-28，Debian 13 x86-64 隔离容器，非 root，Rust 1.85.1，Clang/LLVM 19.1.7。无虚拟机，不适用加速、固件截图或客机串口。基线 `b7abc75a7b02636dcf9f4b75592a3fe4efe362a8`；被测候选树 `9fa0b18c26d9a9cc38b05e20b4175896facacb00`（在基线上独立重放后复核一致）。仅对 `INSTALLED_ROOT_IMAGE=1` 的严格工具 `verify-system … --root-image` 加入实际约束，不改通用工具、启动端或裸 ROOT 格式化与回读器。不是整盘制备、已封装部署核验、启动、服务、登录或写入验收。

## 构建及对照

配置好项目规定的编译器与已核验工具，`bash matrix.sh BASE_CHECKOUT CHANGED_CHECKOUT NEW_DIRECTORY` 可执行等效对照。原测试顺序：在同一路径先基线、再试验版、再最终候选，各按 00、01、11、10、00 回切，使用 `SOURCE_DATE_EPOCH=1798050328` 和下列选项，保留每次新产物的普通临时副本。两位依次是 `INSTALLED_COMMAND` 和 `INSTALLED_ROOT_IMAGE`。复核：`python3 verify.py DIRECTORY`；组件：`bash exercise.sh CHANGED_CHECKOUT NEW_TMP DIRECTORY/candidate-01 DIRECTORY/candidate-11`。

```sh
make -j3 REPRODUCIBLE=1 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_COMMAND="$c" INSTALLED_ROOT_IMAGE="$r" installed-root-programs installed-root-tool
make -j3 REPRODUCIBLE=1 all check
```

- 初稿能编译，但在通用路径加入条件分支导致关闭档二进制不再一致，故废弃。中间版只剩编译位置和构建标识等差异，仍未接受。最终候选用编译期选择，仅保留启用档需要的原缓冲区。20 次文件对照中 18 次相同；差异**仅**为 01、11 的严格工具。全部 `kernel.base`、`early.img`、通用工具以及关闭档严格工具与基线逐字节一致，包括回切。无计划的 12 种缺参、冲突或空输入 × 5 档 × 2 工具 = 120 对（240 次）均同样拒绝，标准输出为空，诊断与基线一致，未产生文件。独立 `make all check` 通过五个 C 测试程序和 23 个 Python 测试。
- `llvm-readobj --sections` 独立核对**本次本地构建的未封装模板**，两档槽均为零。早期镜像逻辑 4112 B、原始 4608 B，属性 `0x40000040`；文件偏移分别 `0x99200`、`0x9d600`，不同于 RVA `0x48d000`、`0x4a5000`。按文件偏移取逻辑区间均与本次 `early.img` 逐字节相同，SHA-256 `0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32`。
- 组件用 Rust `-C opt-level=2/z -C overflow-checks=yes -D warnings` × 两档模板，直接使用原解析器和接收函数。每档 4609 个截断视图、7 个仅在内存中改变尺寸/偏移/属性的拒绝、1 个逻辑长度不符、4 个正文/摘要或缺少缓冲区拒绝、3 个 EOF/句柄拒绝，均符合预期。普通全零文件即使对照其自身真实摘要，也不能替代 PE 内的正文。对齐填充不算早期字节，完整 PE 摘要仍由外层负责。前后模板与早期文件未变。首轮与仅改进测试临时文件独占写法的复跑结果相同。
- 此容器 `/usr/bin/sha256sum` 的可见 UID 为 65534。未改的生产工具信任检查实际拒绝，符合预期；纯组件测试独立注入固定路径的本地校验进程，未修改生产代码或放宽生产检查。未构造部署计划、PE 凭据或密封件，未运行全流程成功路径。未格式化、打开设备、挂载、加载或执行候选；无 QEMU、无登录或整盘结论。

## 关键输出与完整日志 SHA-256

```text
same=18 changed=2 guard_pairs=120 guard_runs=240 unwanted_files=0
trusted_sha256sum_guard=refused uid=65534
unsealed=635392 early=4112 raw=4608 pe_offset=627200 slot=631808 truncations=4609 shape_reject=7 length_reject=1 data_or_digest_reject=4 eof_reject=3 matching=1 no_binding_controls=2 padding_excluded=1 unchanged=2
unsealed=652800 early=4112 raw=4608 pe_offset=644608 slot=649216 truncations=4609 shape_reject=7 length_reject=1 data_or_digest_reject=4 eof_reject=3 matching=1 no_binding_controls=2 padding_excluded=1 unchanged=2
Ran 23 tests in 0.094s
OK

before-00 3c3e6a675cee10516520e0de670503ef11600d4ea5f962e41a098456fc9d8502
before-00b 6b96fc58278b5920060cb09411ea7fad24615d85143be80383668c36020377bd
before-01 b3f9948645ed0c7fe5cef7f617ebcabc3c49e3ffebab66b78240e01eba2221a1
before-10 7532f2592dd15b1f14096a1f72f42b1d4bb13d052b6d628039e60aad71b75cdf
before-11 e16b6cd8d275ba95247d64fe4182097d331fbdaf28cb707443343db36776b019
trial-00 2cdac9014b377b1d58c060f3afd090f13bd0d652185cf7135a73d79e9b0da862
trial-00b 43fd0bae00e6ca41d4b83d907d6aa4744039f317c354997b002965417fd2ca0d
trial-01 e738c961aa424fa93cb5272f39ab9d295082c57dd0b0563dec867d3f796f7611
trial-10 7532f2592dd15b1f14096a1f72f42b1d4bb13d052b6d628039e60aad71b75cdf
trial-11 0f91bca6f8546b3c56c31bc922db78a726ec1a531a07f5d198025b13cbec2ab1
candidate-00 16dbe652ce04d15765a1a9f99a16b0ef7c17c04ff692b80cc9e2830f6913fadc
candidate-00b 6b96fc58278b5920060cb09411ea7fad24615d85143be80383668c36020377bd
candidate-01 9dbab7218a3a355d8116287fe81deb7b4af62511a481dcf131182285a0c0300a
candidate-10 7532f2592dd15b1f14096a1f72f42b1d4bb13d052b6d628039e60aad71b75cdf
candidate-11 0f91bca6f8546b3c56c31bc922db78a726ec1a531a07f5d198025b13cbec2ab1
07036f9ce7b16314402bb42a84067c9e52d78ad403aa6851a817afa494c1bd31  before.log
99274121be41e417753b657f5d9d7aca2497018dfed70a29eea6323cea12b433  trial.log
e25247df3a0364030ff00f755edf689c9f4f2b9762651e6f5d43c5f666a0a703  candidate.log
10f073b7bab81e270bce9ccd282cfcc99660fdb764c21799033c6781e7871310  unit.log
10f073b7bab81e270bce9ccd282cfcc99660fdb764c21799033c6781e7871310  unit2.log
52d45b026247731552fa26a908f8555eb2509b5444eb336bee279d48147da809  verify.log
089e45dc8384c23e761b97e090a274155b0ea14f822370e69aec3518fd878c93  check.log
```

## 集成侧独立复核

主仓提交 `6e241e2d7456b2129a04f7a785577a78cbc7165c` 已核对。以同一冻结树在新检出分别构建两档未封存模板及严格工具，独立复测 2 个优化档 × 2 个模板，输出与报告一致。正常的宿主受信工具检查仍明确拒绝映射成非 root 的本地摘要程序；未替换正式工具，未运行任何获批整链。集成构建日志 SHA-256：`74ed8b11af31dbd6b94a5fbbac9cf12d6e76a15b68bcb7fdea2a33a73492c732`、`1f498830e46ee73008516ffc226e5dff4fe137cd9cf9d4527225beda1a598b9f`；独立测试日志为 `10f073b7bab81e270bce9ccd282cfcc99660fdb764c21799033c6781e7871310`。
