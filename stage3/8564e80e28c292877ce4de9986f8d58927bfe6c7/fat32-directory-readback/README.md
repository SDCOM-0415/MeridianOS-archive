# FAT32 DATA：刷盘后的目录扇区复读

主仓 `8564e80e28c292877ce4de9986f8d58927bfe6c7`。基线 `3c9a7d592412c9f21a29d81131c8a89dc9e51e7d`，候选树 `f88185ba12401b9e90166c0971c9bb0e637beb1d`。2026-12-28 UTC，隔离 Debian 13 x86-64 容器，Rust 1.85.1、LLVM/LLD 19.1.7、NASM 2.16.03。

默认 FAT32 DATA 的目录项更新在原刷盘后通过同一分区接口复读**同一整扇区**，一致才继续。不增加写/刷请求、盘范围或 ABI。复读失败按既有 I/O 错误停用该卷并清除草稿；不重试、不回滚、不继续释放仍可能被引用的簇。跨目录 `mv` 仍是目标和源两个有序步骤，不把第二步失败等同于从未写入。设备刷盘应答和复读不证明断电耐久性。RAMFS、已安装只读 VFS 和 HOME 不改。

## 复现与结果

`$P` 为归档复现脚本目录，准备基线和候选检出，`$OUT` 是独立空输出；配置等版本工具链。

```sh
bash "$P/run.sh" "$BASE" "$CANDIDATE" "$OUT"
make tools
make -j3 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798450626 VERSION=dev \
  build/bios-mbr.bin build/bios-stage2.bin build/live/BOOTX64.EFI build/live/bios-kernel.inc check
make -j2 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798450626 VERSION=dev \
  build/bios-cd-stage2.bin build/bios-usb-stage2.bin
```

- O2/Oz 每档：通过实际 FAT32 命令 ABI 的 8 项正常操作和重开验证，包括 touch、覆盖、编辑保存、cp、同目录/跨目录 mv、mkdir、删除。正常执行的写入/刷盘事件序列与基线逐项相同。
- 每档在 9 个目录提交点验证 27 次旧故障边界（拒绝/可能已执行的写失败、flush 失败）和 36 次新增确认边界（复读失败及错读第 0、32、511 字节）。候选 63 次均停在失败处，两终端草稿取消，后续命令不发 I/O。跨目录 mv 分别对目标、源注入；旧簇未提前释放。复读数据差异不表示盘面必未改动。
- O2/Oz 目标 FAT32 COFF 均通过，text 分别 +125 / +89 B。默认 UEFI 476672 B，Live PE 1019392 B（1991 扇区），距 BIOS 1031680 B 硬上限 12288 B；Legacy 普通、光盘和 USB stage2 汇编通过。项目 check 的 5 项宿主 C 和 23 项 Python 测试通过；Python 的 QEMU 测试使用替身，不是启动验收。
- 专项夹具仅用内存稀疏页，不接真实盘、不用凭据、不运行 QEMU。未测试真实设备断电、主系统启动、新 HOME 或普通用户登录；不勾选路线图。测试源复用了同项目此前的宿主夹具，未取用第三方代码或私密资料。

## 完整日志 SHA-256（仅留摘要）

```text
237316c58c14fedba83fae771ded2d5d0ff0402d7f1457497c9ef542e59eeb8d  matrix.pass
e96eb33ce81bb82695da350419d98514318d4464fb01801a17b7accd12aa94ed  build-default.pass
da508d69ec644fc033e88df00b30c784f8c9bee9089daae2c3f88d3d711c1248  live-stage2.pass
```

根代理按同一命令独立复跑确认：

```text
PASS successful=8 fault_stops=27
PASS successful=8 fault_stops=63
unchanged write/flush sequence at -Copt-level=2
PASS successful=8 fault_stops=27
PASS successful=8 fault_stops=63
unchanged write/flush sequence at -Copt-level=z
原始复验日志 SHA-256：
ba1132d2d09b2a0c9080aaadc83e6f2547753916934d352e439284ff1bb0f274  root-check.log
```
