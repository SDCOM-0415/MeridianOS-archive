# FAT32 空文件删除刷盘回归

2026-12-25 UTC。主仓 `1e726a0d2b9a16a7e52144fcf753712ca831715f`，树 `44aa43eb95ebabc0d9e66f7b85c9eabf78cc8858`，父提交 `2ad623b304160f6d2959d64eb7e7f8174da32990`。云端 Linux x86-64；Rust 1.85.1、Clang/LLD 19.1.7、固定构建工具版本 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。两份源与最终发布前后 FAT32 blob 相同。

- 和父树各用实际 FAT32 代码编译 `rustc --edition=2021 --crate-type=rlib -D warnings -C panic=abort -C opt-level=2 -C no-vectorize-loops -C no-vectorize-slp`。连接启用溢出检查的独立合成内存盘夹具。第一次直接编译脱离模块树，缺少相邻模块，未运行；因为测试启动器的错误退出传播设置，初始日志末行虽写了 PASS，**首轮不算通过**。补齐源树相邻模块并在严格退出模式重跑，两侧均通过。
- 零簇普通文件：目录项写入、一次实际刷盘保留；免去提交后又做一次无数据的刷盘。内存夹具关键对照：
  - 原树：`case=0 ops=[Write(2080), Flush, Flush] failed-callback checks=8`。
  - 候选：`case=0 ops=[Write(2080), Flush] failed-callback checks=7`。
  - 各 5 条路径：零簇、1 簇、2 簇、空目录和普通子树；后 4 条字节位置、写入和刷盘顺序不变，错误注入对照 56→55 项。内存夹具不是实盘刷盘保证。
- `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 从独立干净检出构建通过；紧凑组另加 `RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1` 也通过。Live PE 1,019,904 / 1,031,680 B，后者仍恰到上限。
- QEMU 启动回归首轮未进入客机：工具未载入 `libcapstone.so.5`，进程退出 127、QMP 没有 greeting。用同一固定包补齐宿主工具库路径后重新预检。05:29:21–27 UTC 重试，SeaBIOS 与 OVMF 各 1 次通过；q35 TCG，1 CPU，256 MiB，无网络，无数据盘，只读 Live ISO。两链串口可见 `version`、`whoami → kernel-shell`、`hostname → meridian`、`Shutting down...`；客机退出 0，光盘写字节、写操作与 flush 均为 0。仅验证 Live 启动和维护 Shell，不在客机执行 FAT32 删除。

```sh
qemu-system-x86_64 -machine q35,accel=tcg -m 256M -smp 1 -nic none \
  -monitor none -display none -S -qmp stdio -boot strict=on \
  -drive if=none,id=meridianboot,format=raw,readonly=on,file=MeridianOS-x86_64.iso \
  -device ide-cd,bus=ide.0,drive=meridianboot,bootindex=1
```

OVMF 另用只读固件和临时变量文件；QMP `screendump` 转为 PNG 并删除中间帧。[SeaBIOS](seabios.png) / [OVMF](ovmf.png)。无真机、真实磁盘、根卷或普通登录验收，也不改变路线图勾选。

## SHA-256

全量日志只留摘要。Live ISO：`22b3b4c284f1edb0d0ca13243541356318c9a7fbf7e821f7da34dfb90397ffdf`。

```text
48b73d56fbf99273ea4de3fb18993e8110377e3c2bd82e51a2ef6e14b9e34cb7  old.log
f8aa41097d6d18a22fe82df9610319e76ac6baa0954480a0f15a28c1fa66fbd1  new.log
a1e59af239bd94f35694f60651e08d4ffecefc58b735edb0e06b70400cf7988b  old-retry.log
1a5dae5f211f8c029954029a6fa121bc0d15f6a5c5ff5dce1455efdfd33eece0  new-retry.log
a9c5a741d24e4d700ea85861e6d698d16fe25a3230e0b4a1465e6144f4e80439  default.log
dc57fc54aaae01ceac1327af63e001f730fc9de36c7cf02342ec4422db874766  tight.log
657e45cb10098eb9b68be6ef7e00c23fb068ab7d12f88d667ab7ded4d35abefe  preflight.log
657e45cb10098eb9b68be6ef7e00c23fb068ab7d12f88d667ab7ded4d35abefe  preflight-retry.log
3226adb9ff30b7c5878ca133a5dae7f95f0819f3552bd5766a84311ea2c2a5ba  guest-first.log
8a1ea0e38c51a775f2f1d00bcea999eb8b87e8ed81e8f5f0f823727766a09b67  live-evidence-first/bios/stderr.log
f07c1ea2db082ed5998b0c37008a13ea5738b44d8f54e6744be44a519fdaefff  guest.log
065d5e4946c0dceb69230e81726089d11bfa6df6566c3bb7f96a8f324675270b  live-evidence/bios/serial.log
1d75aa3e132b2d38cd7ffa44dda959b7076aef6f79429293c312e28874fc9fa2  live-evidence/uefi/serial.log
cd623b7765e9fd762be2e87f2d2194847125aefdbd3a615a972849c81032474a  seabios.png
e4e04287ea04af74ea53fe3676290cf8c1e8ed2a3fa5550c5740daaa5aff4443  ovmf.png
```
