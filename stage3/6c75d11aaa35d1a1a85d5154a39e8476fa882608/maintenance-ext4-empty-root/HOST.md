# 维护终端只读 ext4 空卷根：宿主、跨目标复核

2026-12-28，Linux x86-64 非特权容器。基线 `a4fe3b6b81129ea9bfe21294385f227b732d5690`，主仓 `6c75d11aaa35d1a1a85d5154a39e8476fa882608`，实测源码树 `ec5c525dd2a0616bbc0e488693e82dec1bf6daaa`。Rust 1.85.1，GCC 14.2.0，Clang/LLVM 19.1.7。这里没有启动来宾，不支持由宿主结果推断真实挂载、部署、登录、写入或阶段验收。

## 复核命令

使用[同一布局 B 合成夹具](https://github.com/SDCOM-0415/MeridianOS-archive/blob/fe02e4ebb7c3461d24ac952ae8d6df6210a73e4d/stage3/ab71a8bf175e3ee402960b7749854b0ace9d9b87/layout-b-maintenance-ovmf/HOST.md)，而非实际设备。单链接 0400 普通文件 201326592 B，测试前后完整 SHA-256 均为 `172e18c590bfd7a8c5d261d844d45ab24cd5c986662c1764ecd4532e8b2ca082`。若按原制备说明重新生成，新文件的元数据可能不同，须先用原独立工具复核，另行记录该次整盘 SHA-256，再以 `EXPECTED_DIGEST` 显式提供给脚本；不取消完整性检查。

```sh
# suite 指向本目录下的 suite/，baseline、candidate 为两个独立源码目录。
(cd "$candidate" && make -j2 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798416000 all check iso usb)
INERT_B="$fixture_dir/paired/uefi.raw" bash "$suite/run.sh" "$baseline" "$candidate"
# 在同一候选树的另一干净副本里做独立目标检查。
(cd "$abi_copy" && bash "$suite/check-objects.sh")
(cd "$abi_copy" && bash "$suite/check-readers.sh")
```

`run.sh` 只在临时测试副本追加 Rust 宿主断言。测试 C 适配器把主仓 `module_services.c` 的真实 `inspect_ext4` 接到同步借页，ROOT/HOME 起始 LBA 分别为 129024、260096，每卷 131072 扇区，另一卷只借超级块。这里不查 GPT、不挂载、不调用驱动。只读借页内模拟失效，未改原文件。主仓部署读端使用原 `reader.c` 及其散列实现，不代签、不伪造部署选择。

## 结果与界限

- 基线普通档、候选普通维护、独立 Live（目录及日志诊断）、部署四档各经 GCC -O2 + UBSan 和 Clang -Oz 两种 C 编译，Rust 分别用 O2 并启用溢出/调试检查、Oz 并启用 `os_vfs_ext4_data`。八组均通过（Live、部署在此指编译条件，不是启动）。非空 ROOT 始终报告成功；空 HOME 原版与部署的通用报告仍在第六次借页返回 `Corrupt`，候选仅维护/Live 读完 inode 位图并重读超级块后报告成功。旧 `os_ext4_probe_v1` 在所有组对空 HOME 仍返回 `Corrupt`。部署专用 HOME 仍拒绝错误 FSUUID，接受指定 FSUUID。
- 逐次借页失效、末次清单失败、重号、末次换卷、损坏位图/目录校验、点项名称/长度或父 inode 错误、链接数不符均不交付报告。对规范空根逐项改变 UID、GID、模式仍拒绝；对非空根相同变化保持原报告值。这是目录记录规则，不证明记录内填充字节全零，也不证明卷角色。
- 四个文件入口（单名、路径、批量、extent）及列目录入口沿旧规则。每组核 `/sample.txt` 的逐字节正文与尾零、缺失路径及空子目录下路径的原有返回码和失败清零；非空 ROOT 列出三项，普通空目录 `/home` 仍零项，受限 `/root` 拒绝，空 HOME 卷根列零项。测试路径未授权读写。
- 六个 x86-64 实际目标对象：普通与独立 Live 的 C 对象均仅引用新报告符号，Rust 对象保留旧、新两符号；独立部署 C、Rust 对象仅引用、提供旧符号。与部署、离线事务、双盘、私有回调、离线制备各混用诊断配置时，五组均命中预期的隔离编译拒绝。
- 独立库：双盘预检、系统复核、锁定账户、保存后复核、有序事务、私有回调各在宿主与 x86_64-unknown-uefi 单独编译，另检查宿主离线制备库，共 13 次均通过。未链接、执行或写入。
- 默认构建通过，5 个 C 测试程序及 23 个 Python 测试通过。普通 EFI 476672 B，BIOS 启动文件 1048576 B（未扩容），Live EFI 1019392 B，距 1031680 B 上限 12288 B。ISO 双入口 LBA 34/541。这三件启动文件与弃用候选的相应输出 SHA-256 相同，复核仍全部以终版为准。

关键日志节选（非空 ROOT 和空卷 HOME 的 side 分别为 0、1）：

```text
Ran 23 tests in 0.771s
OK
side=0 maintenance=true pure-report-ok=true reads=8 old-status=0 file and directory contracts identical
side=1 maintenance=true pure-report-ok=true reads=8 old-status=4 file and directory contracts identical
side=1 maintenance=false pure-report-ok=false reads=6 old-status=4 file and directory contracts identical
OK expected separate-build rejection: os_home_pair_entry
OK x86_64-unknown-uefi system
OK x86_64-unknown-uefi reopen
OK host offline
```

完整日志与启动文件仅记 SHA-256：

```text
bd80f14f85d35b2abb119498b28167af2f88cd4ada3b679c3d761ae936386b49  make all check iso usb
a8481735057de94096c3fe0c46e38cb93182a3bafdd56e9a17663ebb2a6a74e7  run.sh
9135106ae29da5e64e7d532bc45bec7ac017b71dd57e044caf466cae931633b4  check-objects.sh
6f5fbd43285502b62675bae77332ff30c61996738d480ff2d63a39548b63c4ea  check-readers.sh
16ce873de64ece104d0c39ad35317af49d85285959f647f8362eae387872c6b4  esp/EFI/BOOT/BOOTX64.EFI
ead41bf996a822a1d1cdbdb661122401c577698001f03eb17378148b55dee767  meridian-bios.img
20ff8551e0db020e2b29738df35eaaf73512c9f177dd27f0e9359494714942c8  live/BOOTX64.EFI
```

## 早期失败与修正

以下早期结果不计入最终候选。首个未提交候选树 `eb55caa21757506ec0739253c6c6196afdddbc0d` 默认构建通过（完整日志 SHA-256 `0407ee929b06ea3ca41ef47fa0a35b313e074278f0aa74b9017e8add86254d6d`），另有仅编译维护 Rust 对象检查通过，无输出。首次宿主夹具链接 `undefined reference to __ubsan_handle_type_mismatch_v1_abort`，把 UBSan 库移到对象之后；第二次前三组通过后部署链接 `undefined reference to os_installed_sha256_v1`，补齐原部署依赖后八组通过。三次完整日志 SHA-256 顺序为：

```text
9b589712caac975112f53517f1ba94731dc6fc54def9dc1eb1fdbb5482c7a491
f63d9db5687366a7a10aac6ff1a06e35d462224f7f3ca1ee4586609d9373551f
f3757a830200935c53c4b234698eaa6769cbbc713527c767781a31c0abc3a016
```

源级复核又发现新内部枚举会与独立双盘系统复核档导出的 `Inspection` 重名；不是来宾失败。放弃旧候选，保持原导出名，内部枚举改为 `ProbeRequest`，重建并重测，专门补查独立双盘档。
