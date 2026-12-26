# RAMFS 新建回执与 echo 重定向：维护 TTY 验收

测试日期：2026-12-26 UTC。
主仓提交：`ff43b5a09bf0f21fcb6995220f55596dbff0c65b`；源码树：`acdec258e891a0ed8147028cb609d9fd1c10a12a`。
环境：独占 QEMU q35 TCG，单核 256 MiB，SeaBIOS 与 OVMF，网卡禁用，仅读取 Live ISO。没有连接硬盘。OVMF 使用一次性变量副本。
使用归档固定工具集 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da；非真机、非下载的既有 Release 资产。
构建：`nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`。
来宾：用 QEMU QMP 启动独占来宾并从串口逐条发送下列命令，QMP 在终端显示时采集 PNG。
此记录只覆盖 RAMFS 上的维护 TTY，不是普通用户 Shell、磁盘持久化或阶段 3A 的整体验收。

## 结论

SeaBIOS 与 OVMF 均通过以下预期（“通过”也包括旧版缺陷可稳定复现）：
- 首次 touch、cp 分别只出现一次当前终端回执；重复 touch 无回复，cp 冲突只报错误。无需打开 watchfile。
- 普通 echo 支持覆盖和追加，读取核对实际字节顺序；显式字面量保持、重定向不会切换输入回显。
- 冷启动、version、ls、help、write/cat、pwd/cd、rm -rf / 拒绝、clear、Alt+F1/F2 两终端切换、shutdown 均通过本次双固件回归。ISO 挂载只读；两次采样的写入字节、写入操作与 flush 均为零，ISO 哈希未变。

## 构建索引

- 完整构建原始日志 SHA256：`b7696bfec131f697dc0390c691f70ab2cccc24e4f175f40e4d961bc8d55d9f77`（通过）。
- `build/live/BOOTX64.EFI 1019392`
- `build/MeridianOS-x86_64.iso 20260864`
- `build/MeridianOS-x86_64-usb.img 67108864`
- `4fbbde3e77328d48b028071d5b8009a539f7049b6567121cdd076d7d9f0a17dd  build/MeridianOS-x86_64.iso`
- `da6d3ad454573dc53da06654488fca1f3d8ac5fa9dd4e353f0878031ee39ac7a  build/MeridianOS-x86_64-usb.img`

## bios

窗口：2026-12-26T02:03:57.528288+00:00 至 2026-12-26T02:04:04.406803+00:00；退出码 0。

实际来宾截图 bios.png（不公开），SHA256 `20c0f5e5c57ec3927832b67573d08d71ca37ccbbfa45d2892c683f98b7c10277`。

块统计：`{'rd_bytes': 1046528, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1046528, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` 原始 SHA256：`561beb5fc175d86e0faa1ff70d332b22ae9b78e973d6ff608af5cc0d667a43b9`。
- `kernel.log` 原始 SHA256：`7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81`。
- `qmp.log` 原始 SHA256：`27f846f6aa7ede229efc9244ecff47a32e487bba8bfcd04519e9c03d41888bc6`。
- `stderr.log` 原始 SHA256：`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。

关键串口段：

```text
TTY1 OS:/> touch a.txt
File created in RAM.
TTY1 OS:/> touch a.txt
TTY1 OS:/> cp a.txt b.txt
File created in RAM.
TTY1 OS:/> cp a.txt b.txt
Destination exists.
TTY1 OS:/> echo hello > c.txt
Saved to RAMFS.
TTY1 OS:/> echo again >> c.txt
Saved to RAMFS.
TTY1 OS:/> cat c.txt
hello
again
```

## uefi

窗口：2026-12-26T02:04:04.410339+00:00 至 2026-12-26T02:04:14.244834+00:00；退出码 0。

实际来宾截图 uefi.png（不公开），SHA256 `61adb899adaaca54aa1a827119634d7379f4a136a4ec6c31a684be970b2fc54e`。

块统计：`{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` 原始 SHA256：`944a071fb81c8182472cbc3d870957b8f3692f57849577886cea7a16cc2e3447`。
- `kernel.log` 原始 SHA256：`f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb`。
- `qmp.log` 原始 SHA256：`17c2a7362e9d79fee95eda22e2c9f66a0ee8577520d1bfb70883368fc6e22136`。
- `stderr.log` 原始 SHA256：`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。

关键串口段：

```text
TTY1 OS:/> touch a.txt
File created in RAM.
TTY1 OS:/> touch a.txt
TTY1 OS:/> cp a.txt b.txt
File created in RAM.
TTY1 OS:/> cp a.txt b.txt
Destination exists.
TTY1 OS:/> echo hello > c.txt
Saved to RAMFS.
TTY1 OS:/> echo again >> c.txt
Saved to RAMFS.
TTY1 OS:/> cat c.txt
hello
again
```

## 补充回归

- 预发布本地提交 74920a42a8c0304bd6a805233896c8c85f24491d 的树与发布提交完全一致。
- 紧凑选项 RAMFS_PAGES=1 RAMFS_TIMES=1 SCHED_TTY_BUDGET=1 干净 all/check/iso/usb 通过，Live 1,031,168 B，较上限余 512 B。原始日志 SHA256：a38d7debb51b5d65c9710ed6697c7bfa7fc08f283bdcea64d6bfa054e931253a。
- 早期备用候选（未发布）也完成默认 all/check/iso/usb，原始日志 SHA256：bad547cc4d2635901d01776e9d2440faf21448ebcc473bf1d283b63d41a5d491。
- 同树维护 TTY 专项：GCC C ASan/UBSan（无 LSan）和 Clang 各 4,216 条命令、4 个原始拒绝向量、4,156 次快照检查（含 4,096 次模型更新）。GCC 原始日志 SHA256：a2accdb6d2f5da1a26fbbc4f79c292827cefc9eb46b8b723b022cd793df742d9；Clang 原始日志 SHA256：70aa0acf559eb70709615812f67d54ab5ad0cbf1e2ff67b0d56dfa78a8191966。第一次 LSan 因沙箱 ptrace 无法工作，其原始日志 SHA256：1f19029153563002e0c5820e8762e2c2e9a25bbecbbbcf095b5f34a34e316841。禁用 LSan 后 GCC 通过；同轮 Clang 不在 PATH，加载固定工具链后 Clang 通过。
- RAMFS 新建回执的 54 项宿主矩阵与可选四槽订阅构建见 [NOTICE-HOST.md](NOTICE-HOST.md)。没有把只开订阅的宿主结果当作来宾测试。
- 旧版对照：https://github.com/SDCOM-0415/MeridianOS-archive/blob/79cd3f2504149184a8f0da43c5a35f5765769a5c/stage3/91d2d0aa48b425426f7a978119df0b9b92e01ce2/ramfs-echo-release-baseline/REPORT.md
