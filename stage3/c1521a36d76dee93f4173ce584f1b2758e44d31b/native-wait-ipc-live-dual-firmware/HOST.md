# 3A-2：受控内建父子 WAIT + IPC，宿主构建

2026-12-28，隔离 Linux x86-64 容器，Debian 13；主仓干净检出 `c1521a36d76dee93f4173ce584f1b2758e44d31b`，树 `f16479997dbb5ccdb0eedd929311efd347c665f8`，无源文件变更。GNU Make 4.4.1，Clang/LLD 19.1.7，Rust 1.85.1，NASM 2.16.03，宿主 GCC 14.2.0，Python 3.13.5，dosfstools 4.2，mtools 4.0.48，xorriso 1.5.6。默认 BUILD=build，源码与产物均在临时目录。

```sh
make tools
make -j3 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798449249 VERSION=dev PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_WAIT_DIAG=1 NATIVE_HANDLES=1 NATIVE_WAIT_IPC=1 all check iso usb
```

均返回 0。沿用 Makefile 的 GitHub raw 完整 SHA 直取及 11 项 SHA-256 校验，未换工具；完整结果日志仅保留摘要：

- tools：db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597
- 构建和宿主检查：1fd2673a30912f8e33f5cb65d00d570fa9577a8330c94f7bd7743e7ec66f7081

```text
Meridian OS tools: tools-20261222-gnu-rm @ f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da
build/test-surface
build/test-boot-map
build/test-tty
build/test-console
build/test-shell
Ran 23 tests in 0.109s
OK
El Torito boot img :   1  BIOS  y   none  0x0000  0x00      4          34
El Torito boot img :   2  UEFI  y   none  0x0000  0x00  32768         546
```

Live PE 1,030,144 B，低于原容量上限 1,031,680 B，余 1,536 B；ISO 20,281,344 B，构建后设为只读。SHA-256：

```text
2f86a71ac86732c04c44da381a6d89e315e2d92cc866942fc888d19fd3e53d09  build/native-parent.elf
8de8c1dbb1621b7b5959a4fc93f8dfe7a67ca3b5ed8409b59dbc889b9068aaaf  build/native-child.elf
86aa50a74e172a81719e7ff6c578c5a004d98df0fbf95c6da1f8193a0f9f0067  build/esp/EFI/BOOT/BOOTX64.EFI
bc56218611ebd0363650f1d1d087670f8434743dc11015a33eb4557804ee14a4  build/kernel.pdb
cb0749f538ae84fb5fac9557db753a4c0e1f52e8fc425f905823fb607cb765b2  build/live/BOOTX64.EFI
922405342d62d12e746ba817610a0bc2ab7070b70169f1f62939d0affa6384eb  build/live/kernel.pdb
335529d8a9e6dc80fc77db282099465790327989ede622feb82d32e2714208cb  build/meridian-bios.img
7d26f4a37a776e0643b4f4fea4f58d956b7c02735f393d3ba703a57f1910f4b2  build/MeridianOS-x86_64.iso
31dcccd530b749566e9372a9feffcfd1b191beddb7c3c6f469edd346f58ac430  build/MeridianOS-x86_64-usb.img
```

范围：仅此显式组合的构建、5 项宿主 C 测试及 23 项 Python 测试。Python 的 QMP 和加速器单测使用替身，不是启动证据。未运行 make smoke、未测试 USB 引导。来宾必须另按 docs/native-process.md 的受控父子消息和同一子进程的抢占条件逐固件核对；不把构建、内建样本或本批任何一项推作一般用户应用、任意时段抢占、公平性、双向服务通信、会话登录、根卷或阶段通过。
