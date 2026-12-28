# 最新默认 Live：RAMFS 新建和重定向双固件实测

2026-12-28（UTC+8，17:43–17:44），主仓干净检出 `f611b49e9642bad2d10e6e3a6cf1b959e45b3b40`。针对维护者早期版本实测中的两个发现复测；不改写 v0.2.1 / `91d2d0a` 的历史结论。本轮未改源码，不新增 tag 或 Release。默认构建见 [宿主记录](HOST.md)，ISO 20,260,864 B，前后 SHA-256 都是 `0af388b832520a07afbb4df372eba2868aba5107eef3c2c70b66b1e099d2df89`。

QEMU 10.0.13、隔离 Linux，q35 TCG、单核、256 MiB，Legacy SeaBIOS／UEFI OVMF 顺次运行。每档 QMP 初始 `-S`，确认 KVM 没开启、无网卡、唯一活动访客数据介质为同一只读光盘，UEFI 仅有只读 CODE 及新建临时固件变量副本。无固定磁盘、无部署材料。启动串口见实际固件交接和 `PS/2 keyboard ready`。通过 PS/2 注入按键，不经串口输入。两档各 16 条逐项匹配，末尾 `shutdown` 均使 QEMU 正常退出。

```sh
python3 -I -B run.py <source-checkout> <existing-QEMU-runtime> \
  0af388b832520a07afbb4df372eba2868aba5107eef3c2c70b66b1e099d2df89 \
  f611b49e9642bad2d10e6e3a6cf1b959e45b3b40
```

## 两档相同的可核对结果

| 操作 | COM1 实际输出（不计输入回显、提示符） |
|---|---|
| 第一次 `touch a.txt` | `File created in RAM.`，仅一次 |
| 第二次 `touch a.txt` | 无新建提示 |
| 第一次 `cp a.txt b.txt` | `File created in RAM.`，仅一次 |
| 第二次 `cp a.txt b.txt` | 仅 `Destination exists.` |
| `echo hello > c.txt`；`cat c.txt` | `Saved to RAMFS.`；`hello` |
| `echo world >> c.txt`；`cat c.txt` | `Saved to RAMFS.`；先 `hello`，后 `world` |
| `echo off > mode.txt`；`cat mode.txt` | 写入文字 `off`，回显仍开 |
| `echo -- on`、`echo -- off` | 输出 `on`、`off`，不切换回显 |
| `echo off`；盲打 `echo visible`；盲打 `echo on`；`echo restored` | `ECHO off` 并说明恢复；只见 `visible`；只见 `ECHO on`；最后输入回显与 `restored` 均出现 |
| `shutdown` | `Shutting down...`，各自正常退出 |

四张均是实际 QMP PNG，能看见首次新建提示。以下数字是回车发送成功到申请取帧的宿主时间，不是精确的来宾绘制耗时：[Legacy touch 0.301 s](legacy-touch.png)、[Legacy cp 0.207 s](legacy-cp.png)、[UEFI touch 0.200 s](uefi-touch.png)、[UEFI cp 0.200 s](uefi-cp.png)。不伪造为四张都在 0.200 s。重定向和回显逐段结论来自串口。

本轮仅证实维护 TTY 的易失 RAMFS，不等于 HOME、安装、真实根卷、用户态 Shell、重启持久化或整个 3A。未执行其他原先确认项目，未改动它们的源码或勾选。

## 原始日志 SHA-256

```text
7455a14d6a1384ee9212d94bd542d8aaed27e105e4097a05878aae184374b4d8  legacy/com1.log
7ca38a56a3c99cff2f1b440c7b96c80b39e87045c16b2be4a76b3aa9376e5e81  legacy/com2.log
3685737c490a81a54721e15567792acf8648cee56b83301000e4c5e3ca105835  legacy/qmp.log
4516e70ab3ba04b7e94d266118e95ba9ee881582d743e9df31a43602962a2403  uefi/com1.log
f2036654ed62f57d5cb21c4fcb3ddc4ea05dbdf294aafcc474012f8d4feeeebb  uefi/com2.log
16a66c4abb61144ea0cbbf9f9f5149b7bd7935903b1831463e5e82cf8684acad  uefi/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  两档空的 qemu.stderr
c1b580957229518493369a5b29677f65d859dc4c21c5687f3aae551691246fed  console-summary.log
3b483dc26ce8073b50ce63d392c8ca6457376947515a30f0ad875e0803fc20da  run.py
```
