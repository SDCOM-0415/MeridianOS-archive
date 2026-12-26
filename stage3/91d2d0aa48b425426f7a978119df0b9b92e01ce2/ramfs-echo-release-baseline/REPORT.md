# RAMFS 新建回执与 echo 重定向：v0.2.1 对照

测试日期：2026-12-26 UTC。
主仓提交：`91d2d0aa48b425426f7a978119df0b9b92e01ce2`；源码树：`5d470ca5f241f8a6bb41920c8099a2273d13d55d`。
环境：独占 QEMU q35 TCG，单核 256 MiB，SeaBIOS 与 OVMF，网卡禁用，仅读取 Live ISO。没有连接硬盘。OVMF 使用一次性变量副本。
使用归档固定工具集 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da；非真机、非下载的既有 Release 资产。
构建：`nice -n19 make -j1 VERSION=v0.2.1 REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`。
来宾：用 QEMU QMP 启动独占来宾并从串口逐条发送下列命令，QMP 在终端显示时采集 PNG。
此记录只覆盖 RAMFS 上的维护 TTY，不是普通用户 Shell、磁盘持久化或阶段 3A 的整体验收。

## 结论

SeaBIOS 与 OVMF 均通过以下预期（“通过”也包括旧版缺陷可稳定复现）：
- 首次 touch、cp 均仅回到提示符；重复 touch 无回执，cp 冲突报同名。历史默认镜像不启用 `RAMFS_WATCH_SHELL`、`RAMFS_SHELL_COMMIT`，原有路径订阅并非命令回执。
- 普通 `echo hello > c.txt` 和 `echo again >> c.txt` 仍按字面打印，`cat c.txt` 报找不到。
- 冷启动、version、ls、help、write/cat、pwd/cd、rm -rf / 拒绝、clear、Alt+F1/F2 两终端切换、shutdown 均通过本次双固件回归。ISO 挂载只读；两次采样的写入字节、写入操作与 flush 均为零，ISO 哈希未变。

## 构建索引

- 完整构建原始日志 SHA256：`be108561f2b0fc9d3cb1b838f3a0180eced5e63fb22bd978a52614b9d6270bde`（通过）。
- `build/live/BOOTX64.EFI 1019904`
- `build/MeridianOS-x86_64.iso 20260864`
- `build/MeridianOS-x86_64-usb.img 67108864`
- `f0ffd302eb135a49842f3bb68a217994c3d4defc94d764aa4d288339cd59c684  build/MeridianOS-x86_64.iso`
- `bee3c34e7fe59aa897271296bf8f8dcd6d706049b55ecfe8407e9f81873dd1b0  build/MeridianOS-x86_64-usb.img`
- 第一次构建输入 `VERSION=0.2.1` 在校验时拒绝（版本必须以 v 开头）；改用 `v0.2.1` 新建构建目录后通过。失败原始日志 SHA256：`7005192bf01601579caea45c7e754be1b16482c5220e35d4f0da400275a4a37c`。

## bios

窗口：2026-12-26T02:01:18.187060+00:00 至 2026-12-26T02:01:24.113938+00:00；退出码 0。

实际来宾截图 bios.png（未公开），SHA256 `10ba463d638d73f9b02a4505a6a68a0491c83515ebe97e71ba9ccf9ee724fb8d`。

块统计：`{'rd_bytes': 1046528, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1046528, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` 原始 SHA256：`70a87b20d3c50e32224b2f6a724c1aed28fecc237344cc5499a296c4cac8a691`。
- `kernel.log` 原始 SHA256：`7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81`。
- `qmp.log` 原始 SHA256：`5bf48730f5c21c4ec5f848a0b432babce352d72078ac8df5bf8ce66b7eaebe27`。
- `stderr.log` 原始 SHA256：`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。

关键串口段：

```text
TTY1 OS:/> touch a.txt
TTY1 OS:/> touch a.txt
TTY1 OS:/> cp a.txt b.txt
TTY1 OS:/> cp a.txt b.txt
Destination exists.
TTY1 OS:/> echo hello > c.txt
hello > c.txt
TTY1 OS:/> echo again >> c.txt
again >> c.txt
TTY1 OS:/> cat c.txt
Path not found.
```

## uefi

窗口：2026-12-26T02:01:24.116380+00:00 至 2026-12-26T02:01:35.492780+00:00；退出码 0。

实际来宾截图 uefi.png（未公开），SHA256 `3bc9d92146e011f7f757d897f160fbc38afa73fe90ea42310d7d7e0338e8d911`。

块统计：`{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}` → `{'rd_bytes': 1181696, 'wr_bytes': 0, 'wr_operations': 0, 'flush_operations': 0}`。

- `serial.log` 原始 SHA256：`4ccfa65de3323bed0f80aa2a19d7c114c60a5fe42309913ca8440dc4f42ad369`。
- `kernel.log` 原始 SHA256：`f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb`。
- `qmp.log` 原始 SHA256：`f5304049131fa8ebe0fb2dabf56772a03ccab9c84ce785c150c848f07e323ebc`。
- `stderr.log` 原始 SHA256：`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`。

关键串口段：

```text
TTY1 OS:/> touch a.txt
TTY1 OS:/> touch a.txt
TTY1 OS:/> cp a.txt b.txt
TTY1 OS:/> cp a.txt b.txt
Destination exists.
TTY1 OS:/> echo hello > c.txt
hello > c.txt
TTY1 OS:/> echo again >> c.txt
again >> c.txt
TTY1 OS:/> cat c.txt
Path not found.
```
