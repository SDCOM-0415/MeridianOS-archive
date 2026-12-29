# 部署首任务：GPT 复核的宿主对照

2026-12-29 UTC；基线 `be8bf52bdc7e42b3c70236ffae7e2712c63886a8`。候选取本目录所属主仓提交；本次实测的 `src/kernel/partuuid.rs` SHA-256 为 `9757121069a89d07bd2cbb56c37ef35d905350139dc9a6309ecf4d7bc63804e4`，`src/resources/resources.mk` 为 `625f26598526b16c115b650fa6188d457630604a61f1d394238136bf2e66d463`。

Linux x86-64 云容器，rustc 1.85.1、LLVM 19、GCC 14.2.0、Python 3.13.5、zlib 1.3.1。两份源码分开，脚本和生成物只放仓外的独占临时目录，进入该目录执行：

```sh
python3 build.py "$BASE_SRC" "$CANDIDATE_SRC" > build.log 2>&1
python3 scan.py > scan.log 2>&1
```

仅宿主内存中的合成 GPT；两个进程内动态库分别为基线普通译码器与候选部署专用译码器。独立校验向量使用临时副本导出私有函数；被计时的 `os_partuuid_scan_v1` 直接从主仓文件编译，不加探针。无实际磁盘、QEMU、加速或截图；不涉及已核准介质或凭据。

- 空输入、`123456789`、`abc`、0–255 顺序字节和另 1,154 个种子／分段更新用例，两版都与 zlib 一致。
- 34 对真实扫描结果、976 字节报告及请求顺序一致。6 对成功，28 对预期拒绝：无效或未命中的键、五次回调逐个拒读、保护 MBR 损坏、两头或两表各自损坏、双表同错、分区相交、重复标识。所有失败报告均清零。两表逐字节核对和 GPT 头校验保留。
- x86_64-unknown-uefi 默认对象及带 `os_gpt_copy_diag` 的对象与基线分别逐字节相同。专用对象 `.rdata` 1,024 字节，代码 5,486 → 5,236 字节，BSS 不变，外部引用仅 memcpy、memset。

每个输入各暖机 48 次，交替先后次序做 12 对 × 160 次，三次中一次按键查找。下表为含 Python 读回调的进程 CPU 中位数（ns/次）；36 对均较快，环境噪声较大，性能数值不作验收阈值。

| 输入 | 基线 | 候选 |
|---|---:|---:|
| 1 个有效分区 | 175761 | 90160 |
| 2 个有效分区 | 171945 | 100950 |
| 2 个分区、双表同错 | 237612 | 120259 |

这是 GPT 扫描组件的宿主对照，不是整次 Mounted::sample 计时，不证明首读超时根因或来宾修复，也未验收服务启动和登录。

全量日志 SHA-256：初次直接编译检查（通过，命令参数同 build.py 的 UEFI 段）`266dc952a4a08a4910f42d43d356e248817072f8806353d6857169ba18eb518d`；build.log（通过）`4a08f5acf68b5b5cbb9b2b5f1a353f02e2b736684fe9a0c75264eed8d34b666c`；scan.log（通过）`5b34f2a56616d0313868cd70c7a9faa73720780dcf8c9f996458dec9927347cd`。

## 主仓复跑及适用范围

主仓 `dea1489d2a4c23db646de3f2ef76b700d24e5eec`，树 `83894771292a8756110d98cc18e24211f9c0253a`。独立复跑上面两个脚本，同样 34 对（6 接受、28 拒绝），校验结果和读取序列完全一致；有效单／双分区的 CPU 中位数分别为 145971→94773 和 176410→96874 ns/次，坏表 140219→85120 ns/次。复跑 scan.log SHA256 `8fc1cab04b5b2a596eb93068ba329bdf8776c7533a50ad682807017832933c00`，build.log 与上面相同。另用 Python zlib 生成的 4096 个独立样本，在 Rust O0/O2 的旧算法和新算法分别核对整段与 12288 次分段更新，全部相同；independent-crc.log SHA256 `0c827e5cfc96cb09594bdd22b902b3e901435f9477eff0fc8deced873b5b53e2`。

基线与候选均通过 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 RUSTC=<目标分流包装脚本> installed-root-programs installed-root-base installed-root-tool live-resources`，且同档独立构建 `uefi build/live/BOOTX64.EFI`。普通与 Live PE（487424 / 1040384 B）、五个部署程序、早期镜像逐字节一致。候选未封装部署 PE 658944 B（基线 658432 B），SHA256 `01e5fe06f6f07e17f9d4dd3faaa7d4b3915a955296a7acffbb4e3c3a9b097928`。日志 SHA256：候选部署 `512ffbaf991102224f3542e2474f6f2b2daa5a60fd55dbeddaa779b63fb78727`，普通／Live 基线 `bc3dc729d5f16c5e8b52582ddc590b14cc3cfdda283a670f073e5a26ebadab75`，候选 `bbd9df001a8b6ab0c716c971608ba61bd0dbad6ffe60476a0162a0658c137e6d`；基线部署与参数纠正另见上一批构建记录。

没有封装启动介质或运行 QEMU；没有同版来宾证据，不勾路线图。
