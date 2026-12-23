# Meridian OS 3A-4：维护 TTY 的 RAMFS 文本输出

- 验证日期：2026-12-23 UTC。干净源提交 `f1de23fbb86d105cb2f3ece58da66242a2dc6c2b`，Git 树 `27fbf13cf545e2330faaa41a850f160746f6d2bd`，冻结父提交 `52ed103254964f0903edd8709cd213db9cbc48b9`。集成方以相同树核对最终主仓提交。
- x86-64 持久验证容器，QEMU 10.0.13 / Q35 / TCG，单 CPU、256 MiB、无网络，SeaBIOS VBE 1024×768 与 OVMF GOP 1280×800。固定脚本快照 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`；仅使用本地缓存并由原 Makefile 校验。测试脚本、日志和图像在主仓外。
- 使用 `echo -o [文本] > /路径` 创建/覆盖，`echo -o [文本] >> /路径` 创建/追加；固定写入一个 LF，空文本也写 LF。仅规范的单个绝对目标，限制名称字符（ASCII 字母、数字、下划线、点、连字符），不解释引号、变量、通配符、其他命令或展开结果。原来的普通 `echo`、`echo --`、`echo -v` 仅到 TTY，即使文本含 `>`。编辑器仍优先按字面文本编辑自己的草稿。
- 当前 Shell 必须选择易失 RAMFS，且受原有 VFS 路由、根保护和模块租约检查。拒绝非法路径/目录、受保护位置、另一个终端的编辑器预留以及容量不足。两种模式使用同一个 RAMFS 提交路径，追加不先打开快照再覆盖；错误无半更新，旧快照保留。FAT32 DATA、绑定和失效的 ext4 根、缺失模块均不回退。未新增通用重定向、持久写入、磁盘权限、更换根、执行或用户态 ABI。

## 复现

干净等价源码树为 SOURCE，解包目录为 EVIDENCE，PINNED_CACHE 为既有完整 SHA 的固定缓存。需配套 clang/LLD、Rust、NASM、QEMU、OVMF、xorriso、dosfstools、mtools、Python 3.12 和 Pillow。所有 QEMU 顺序运行。

```sh
cd SOURCE
bash EVIDENCE/tools/build.sh EVIDENCE PINNED_CACHE
python3 -B EVIDENCE/tools/glyphs.py > EVIDENCE/host/glyphs.log
bash EVIDENCE/tools/host.sh build EVIDENCE/host > EVIDENCE/host/shell.log 2>&1
bash EVIDENCE/tools/host-vfs.sh EVIDENCE/host > EVIDENCE/host/vfs.log 2>&1
bash EVIDENCE/tools/run-guests.sh EVIDENCE build
cd EVIDENCE
python3 -B tools/audit.py
sha256sum -c CONTENTS.sha256
```

## 结果与限度

- 干净正常/裁剪 `all check`（各 23 个脚本测试加内核宿主单元），正常 ISO，原版串行双固件 `make smoke`（含原版标记 Virtio 盘的恢复型写读测试及预期 #UD 负例）。原版 smoke 不计入零写盘证明。
- 两条真实 El Torito Live 路径用 COM1 和 QMP PS/2，覆盖字面、UTF-8 传输、覆盖/追加、现有/非现有目标、1024 字节上限及完整回读、三语命令帮助、两个 VT 对相同草稿争用、可见性、旧 echo/-v/edit 和盲打恢复。RAMFS 裁剪仍进 TTY。
- 两条独立的合成 FAT32 安装盘路径（非 Live）从现有的合成文件中读原始内容，确认新命令的创建、覆盖和追加全部拒绝。另附不被识别为演示盘的测试盘以核对不写其他介质。六次专测中所有 OS 磁盘 QMP 写字节、次数与 flush 都为零，镜像 SHA 前后一致。OVMF 私有变量文件不是 OS 附加盘。
- 宿主 C ASan/UBSan 分别调用实际 Shell/RAMFS 和实际 Rust VFS/RAMFS，由独立回调模拟可用 DATA 与已绑定/失效 ext4，证明新写入模式不调用磁盘/后备写入口。链接的 Rust 对象未插桩，不运行 LSan。没有在实际 ext4 介质上执行写入；未验证真机、KVM、USB 或通用 POSIX 重定向。
- 实际产品构建和 Guest 校验首轮通过；约定错误路径保存在宿主断言和逐字 COM1 记录/图片。归档预检查曾把两条显式测试的客机保护路径当作宿主路径，保留该负例并仅允许这两条精确的客机测试字符串；宿主路径与凭据仍按规则脱敏。
