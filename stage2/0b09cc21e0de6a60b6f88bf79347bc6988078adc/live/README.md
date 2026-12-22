# Live CD 不自动写盘

2026-12-22，x86-64 Linux 自有容器，QEMU 10.0.13、q35、TCG（无 /dev/kvm）、单核 256 MiB，无网络。SeaBIOS + SATA/AHCI、OVMF + transitional Virtio；串口 COM1 驱动，COM2 保留内核日志，QMP 取原始帧并无损转换为 PNG。未测试 KVM、VMware、真机或 USB 启动。

## 测试输入与复跑

- 主仓 KSL-SERVER/MeridianOS 基线 `b829692ce42b83bacdf684b25946f9880ab581ef`。集成源码树 `82b700edee14bd1b0a9f6d2e6da4176b3a5e6710`，与升级验收同一份测试版 ISO，SHA-256 `82b0ee63d7d1cc794bef604648770c0012a2b443a40cbd897d7cdad32787e105`。合并后主仓提交见上级验收记录。构建参数中的版本仅作测试，没有发布或推送标签。
- 合入升级前另在 Live 隔离变更上测试（live-host.log 首行是本地测试提交与 Git tree，按 tree 与主仓对应），源码树 `0e2b62bf6ff113204fb48c773e7822695dee0322` 用 `VERSION=v0.1.8` 构建带及不带安装器两种 ISO；`live-host.log` 记录 C 条件编译语法 16 种组合及两次构建的 El Torito 目录摘录。QEMU 额外使用其中的无安装器 ISO（SHA-256 `86de7a8f14eafa23915bb118893a24117d12cc89c52bf1569a4c52edef785853`）重复 Live 检查。
- 下列命令以对应源码目录为工作目录，`ARCHIVE_TEST` 指向存档仓的 `test_live_ro.py`。依赖 Python 3.12、Pillow、cmp、QEMU 及 OVMF，使用 Makefile 按 SHA 校验的 qemu.py（工具提交 `0d06084e6aa7020f2326897006c4d8359c4ba1a0`）。

```sh
# 隔离变更检出
make -j2 VERSION=v0.1.8 BUILD=/tmp/live-pilot all iso
make -j2 VERSION=v0.1.8 INSTALLER=0 BUILD=/tmp/live-min all iso
# 集成检出
make -j2 VERSION=v0.1.9 BUILD=/tmp/live-main all iso
for w in bios-sata uefi-virtio; do
    python3 -u -B "$ARCHIVE_TEST" --build /tmp/live-main --minimal /tmp/live-min \
        --firmware "${w%-*}" --bus "${w#*-}" --out "/tmp/$w" || exit 1
done
```

## 结果

1. 每组用一个新建的 128 MiB 可写 raw 文件经双重确认安装，拔掉 ISO 冷启动，写入 `/WIN/STATE.TXT = preserved`，持久保存 `zh-CN`。从未挂载宿主磁盘。
2. 再以 Live 光盘启动，连接上述已安装盘和第二块空白可写盘（128 MiB），无快照、无硬盘只读标志。默认 RAMFS、英语；在 RAMFS 新建同名文件写入 `do-not-persist`，切繁中、切回英文，打开磁盘管理器查看分区后取消；带安装器的光盘还进入安装选盘界面并按 Esc 取消。检查 RAMFS 临时文件仍在，再关机。
3. 两种固件均通过。每种固件分别测试有、无安装器，QMP 在启动后和操作后都看到两块硬盘存在读取，写操作数、写入字节数、失败写入、丢弃操作数全部为 0。关机退出后对两块盘各自做整盘 `cmp` 与 SHA-256 对比，合计八次对比全部逐字节相同。
4. 正向对照：重启 Live，明确经 `disk` 挂载第二个分区后，能读到 `preserved`。再次执行 `lang en` 仍只在会话生效，此时写入计数仍为零。显式写入 `EXPLICIT.TXT = authorized` 后卸载，原 RAMFS 文件还在。移除介质后冷启动硬盘，文件和语言均正确：`preserved`、`authorized`、`zh-CN`。

`bios-sata.log` 与 `uefi-virtio.log` 含统计、哈希、串口和 QMP 记录（剔除显示控制序列）。COM2 的 `MODULE unavailable id=6 status=-7` 表示 Live 无自动 DATA 挂载时可选 FAT32 未激活；硬盘冷启动的 id=7 为非安装介质缺少安装负载。对应截图：`*-live-session.png`、`*-live-disk.png`、`*-cold-persisted.png`。
