# Live RAMFS 新建反馈与 echo 重定向：双固件复测

2026-12-28 北京时间。主仓 `0b55149f663ebeace241d124b3e54c37a2d8c3f3`，源码树 `6fcf261eca395450a070707560371fc3ebed9ad1`。构建检出与交付树的 483 个非文档 blob 均匹配。默认关闭首次挂载诊断。Live ISO 20,260,864 B，SHA-256 `3c2e0c0d254d6360d8f6c066343599835b244ec21875a750c332ab6fdc83d156`。没有归档镜像，不对旧版 v0.2.1 镜像追溯结论。

## 环境与命令

主验收方在公告的独占窗口内运行：Linux 容器，QEMU 10.0.13，q35 单 vCPU、256 MiB、TCG、无网络。SeaBIOS 与 OVMF 各全新冷启动一轮。只接只读 El Torito Live ISO，未接测试数据盘、安装盘或物理盘；OVMF 使用独立临时变量副本。脚本经串口发送下列命令，QMP 检查只读及写入/刷新皆为 0，在提示符返回后等约 150 ms 直接抓 PNG。两轮都由来宾 `shutdown` 正常关机，随后复核 ISO SHA-256 不变。运行方式为经校验的本地 QEMU/固件和固定档案工具 `qemu.py`，用 Python 3 串行驱动 QMP 及串口；测试脚本 SHA-256 `a3348c5641ec1d75bc08a2206f4287a653beb785bc7adacbd1fd771d3d683502`。

## 关键串口段：两种固件一致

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
TTY1 OS:/> echo world >> c.txt
Saved to RAMFS.
TTY1 OS:/> cat c.txt
hello
world
TTY1 OS:/> echo off > mode.txt
Saved to RAMFS.
TTY1 OS:/> cat mode.txt
off
TTY1 OS:/> echo test-output
test-output
```

两轮均通过：首次 `touch`、`cp` 各回执一次；重复 touch 静默；cp 冲突只报错；`>` 创建，`>>` 追加，`echo off > mode.txt` 写入文字且不关闭输入回显。本项只验默认 Live 维护终端的 RAMFS；未测试安装根卷、后台服务、用户态 Shell 或落盘重启。四张截图仅为新建提示，不替代重定向串口证据。

- Legacy：[touch](bios-touch-new.png)、[cp](bios-cp-new.png)，1024×768。
- UEFI：[touch](uefi-touch-new.png)、[cp](uefi-cp-new.png)，1280×800。

## 完整日志 SHA-256（原日志不入仓）

| 日志 | Legacy | UEFI |
|---|---|---|
| 串口 | `72f1b578aedb7b3973fd449c142ebeea7d8353f21422c86e651aa6168c3aff67` | `43f6d968e1f456393d78f4d183a5d450fde676f59915edab9624fde10597f311` |
| 内核 | `7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81` | `f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb` |
| QMP | `74005daadf343f30fcfe3f83bf0c63397ba1b80a743d06b485b2302324e6fb48` | `b3fc37e2efdbdc552efd84a9c088cbaacdd0854036fc40849079b98a1b779e4d` |

合并运行日志 `15ce57bfea8b986a4d52526c3177c7b270f5e16bf04ef2276025056fa1fcb006`，两轮通过、退出码 0；两轮 stderr 均空。