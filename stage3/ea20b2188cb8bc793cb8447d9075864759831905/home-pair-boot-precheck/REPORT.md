# 3A-3 双盘：部署入口内的只读复核和收回

主仓：`ea20b2188cb8bc793cb8447d9075864759831905`。基线 `733b04733c24b0042c12ea97b092a661849274ad`，基线树 `61cae4f25a570d51a3d0fae201fc775083d6c925`；隔离受测树 `46354d7fc68802f1f9283fa11b339bbd14c08922`。

2026-12-27 UTC，隔离 x86-64 Linux 容器，Rust 1.85.1、GCC 14.2、Clang/LLVM 19.1.7、e2fsprogs 1.47.2。宿主内存介质与双入口 PE 试链。未运行 QEMU、未使用硬件加速或真实盘、无来宾截图。固件字段的两个值只覆盖主入口日志分支，不是双固件启动。未使用账户或凭据。

**结论：** 显式独立编译的部署入口能在测试用核准和排他守卫下调用实际双盘 MRDSYS 读者、再核对并交还。未编入来源时不初始化磁盘；任一来源拒绝时没有扇区请求。每个编译档在候选源码上通过 1639 例；另有 240 例仅替换驱动时间采样的固定身份对照。无写入或刷盘。真实部署核准、物理排他、实际挂载、服务、普通登录、HOME 持久写及双固件来宾启动均未验证，不据此勾选路线图。

## 命令与范围

在独立目录检出基线并应用本批变更，按 `docs/home-pair.md` 私有档编译。以下为本次容器临时夹具执行顺序，脚本、镜像及中间物不进主仓或证据目录。

```sh
bash ../qa/fixtures
bash ../qa/build
TRACE=1 bash ../qa/host
bash ../qa/matrix
bash ../qa/preset
bash ../qa/full
bash ../qa/guards
bash ../qa/check
```

- `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4` 在匿名内存文件中生成两卷，`debugfs` 写入固定目录/合成正文，`e2fsck -fn` 复核。盘序、ESP 有无和固件枚举值各两种。盘各 131072 扇区，分区槽 5，LBA 2048，6144 块；期望清单在造盘前固定，SHA-256 `57b86c144cd3eb01332270ed408ebb0b3201bdef5bbaca11deb516154cd2f8fa`。使用合成驻留 PE 和早期映像，实际部署记录解码、GPT、ext4、MRDSYS 校验及原始读请求路径。
- Rust `--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1`。仅将 `--cfg os_installed_pair_review` 加到入口库；在有外源对照时再加 `--cfg os_pair_sources` 以及两个测试库。C17 `-Wall -Wextra -Werror -DOS_EARLY_ELF=1 -DOS_SHELL_INSTALLER=0 -DOS_AHCI=0 -DOS_INSTALLED_PAIR_REVIEW=1 -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_PAIR_WATCH=1 -DOS_INSTALLED_PAIR_ENTRY=1 -DOS_INSTALLED_PAIR_SYSTEM=1`，GCC 加 `-O2 -fsanitize=undefined -fno-sanitize-recover=all`，Clang 加 `-Oz`。
- 宿主从真实 `os_kernel_main` 进入；模拟固件、内核平台、控制器、DMA、介质和独立外源。每例独立进程，实际执行至模拟停机。原驱动的易失队列身份由宿主模型按预设角色取出，仅作为模拟绑定；绝不视为受信实机来源。额外固定身份对照只在临时驱动副本中把首次 RDTSC 采样换成固定时钟，两份测试输入各自按预置值生成，不读取驱动身份。
- 每档先跑 352 例，覆盖无库、缺独立部署或占有核准、布局 A、无效卷/PE、设备数不符、错误能力、标记、队列或介质变化、锁失败、授权字段变化、日志或正文不一致。另在成功路径 1287 个核准点逐个撤销，要求撤销后无新读取、无重试、按实际取得的锁逆序释放并最终销毁核准。逐请求检查双锁均持有、原受限窗口活动；固定身份对照 240 例中 8 例复核成功、232 例均拒绝且零读取。
- 试链用 `make -j2 -f Makefile -f ../qa/platform.mk pair-platform AHCI=0 INSTALLER=0 CONFIG_IMPORT=0 CONFIG_DATA_IMPORT=0` 编译隔离平台对象，`clang --target=x86_64-pc-win32-coff` 和 `rustc --target=x86_64-unknown-uefi`，`lld-link /nodefaultlib /subsystem:efi_application /entry:efi_main /export:os_bios_entry /opt:ref /include:os_installed_root_slot_v1`。无外部 DLL；双外源版仅链接测试方，测试查询固定拒绝，不提供实际签发方。两版均未执行。检查映射中无单盘发布、安装任务授权、账户读者、写事务或宿主 panic 依赖。
- C 三个对象各拒绝 32 种混编；Rust 宿主与 UEFI 各拒绝 15 种错误档、缺任一外源库以及超限的授权/守卫对象。关闭新档，无 ext4、默认、Live、单盘、服务和旧双盘各适用对象，Clang COFF `-O2` 与 `-Oz` 共 30 份汇编与基线逐字节一致。独立索引重放、差异空白检查和 37 处文档链接均通过。

## 失败与修正

1. 首次试链误带普通 ext4 ELF 和 DATA 导入对象、缺独立 GPT 扫描器，报告 `os_ext4_nested_path_v1`、`os_config_read_installed_data_v1`、`os_partuuid_scan_v1` 未定义。修正隔离平台对象集并链接私有分区库，没有补空实现。
2. 随后无来源档试链通过，双外源档因大核准对象按值传递而引用 `__rust_probestack`，链接失败。改为借用常驻不可变 Site，令所有者与锁守卫均有编译时大小和对齐限制；没有新增栈探测桩或更改栈保护。重新执行宿主矩阵和试链通过。前次宿主矩阵未重复计数。

## 关键输出

```text
INSTALLED: independent pair sources unavailable
INSTALLED: root not bound; stopped
absent 0 0 0 0 0 0 0 0

INSTALLED: pair MRDSYS checked and retired; no mount or services
INSTALLED: root not bound; stopped
checked 635 1287 25 1 1 2 1 1
GCC + UBSan / Clang -Oz 每档：
matrix boot=1639 reads=432400 markers=18013 checks=879428 writes=0 flushes=0
preset boot=240 reads=5080 writes=0 flushes=0
PASS boot dual entry COFF link-only no execution
PASS sources dual entry COFF link-only no execution
```

成功样例数字顺序：读请求、核准次数、其中 HOME 标记读取、获取部署核准、获取设备方、锁释放、所有者销毁、设备探测次数。无来源试链 PE 107520 B，SHA-256 `6c883df34870680566954a7498edaef318a204da3f800314ac58c61d7515b571`；测试双外源 PE 187904 B，SHA-256 `428fe05ec361d15e89da5a6f04ef47c9157c60e91d4e5b65314ce268b571e3c5`。

全量日志 SHA-256（仅 full-1、full-2 失败，已按上文修正，其余通过）：

```text
feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f  build-1.log
feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f  build-2.log
de2dc49eadea273fb28d4b0a9f2a92e5d6e0e759ebdcf7353ae99a0d372994b3  check-1.log
90a1706de339d8610d471cc0491a481cfa325a2bdc881d156fb75b3df06b8dbf  fixtures-1.log
4c4feb7e0826f75bcb865f31986360444119e40c05083614b959c64b1e9b3298  full-1.log
22125585dd96c381f94124b8d98379b46ca634002257c76b0c25dca13e6621f4  full-2.log
811f45a2c79c738c3298824e350e1842267e8c25c5d290339007d9b311f64eac  full-3.log
d80b09b62541ea3101489107d04c407687135e37aace93c58740aa7ebd2a70bc  guards-1.log
b5f64207feb5436ff89416b92c6ec1a3eb2d6ca04805875001d0f1a8177b7842  host-1.log
b5f64207feb5436ff89416b92c6ec1a3eb2d6ca04805875001d0f1a8177b7842  host-2.log
60e765e2ea58b6a75eb2a7cff90e135c00ded446a3c41ea7741827774f42bfaf  matrix-1.log
60e765e2ea58b6a75eb2a7cff90e135c00ded446a3c41ea7741827774f42bfaf  matrix-2.log
9ec6fdaabe89ef5e249ae6257f441811ad0d7d595a0a877a41766e177b4af938  preset-1.log
```
