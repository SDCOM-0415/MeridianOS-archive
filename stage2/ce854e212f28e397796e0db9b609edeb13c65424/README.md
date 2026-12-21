# Meridian OS 阶段 2 Shell 增量验收

- 日期：2026-12-21（UTC+8）。
- 未推进主分支的中间候选提交：`ce854e212f28e397796e0db9b609edeb13c65424`，树 `538b1226a563aac71998da6d355ae3d9ddbdacef`。干净检出实际运行的提交及树见 [source-sha.txt](source-sha.txt)；与该候选树的差异仅为 `docs/roadmap.md` 的验收勾选与结果。其余构建输入完全相同。此轮验证的是易失 RAMFS 与受控安装器；后来文件系统前移阶段 2，持久 FAT32 属于下一轮验收，不能用此记录冒充 FAT32 通过。
- 环境：独立 Debian 13 x86-64 容器、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、QEMU 10.0.13 q35/TCG（容器无 KVM）、SeaBIOS 1.16.3、普通 OVMF 4M。没有使用 Codespaces、真机、宿主盘或生产存储。
- 重建：在源码检出目录运行 `make -j4 all check iso` 和 `make smoke`。从固定提交拉取并逐项校验归档工具。5 个宿主 C 测试和 16 个 Python 测试通过；现有磁盘启动、分离的 COM1/COM2、TTY 状态恢复、内存、定时器、PCI、调度和受控 virtio 均通过。见 [构建摘要](build-summary.log)、[smoke 汇总](smoke.log)、[双固件截图、日志](smoke)。
- 真实光盘测试：从同一候选 ISO 分别启动 SeaBIOS 和 OVMF，运行 Shell、RAMFS、语言命令，检查错误确认不写盘。安装 Legacy（活动 MBR + FAT32）或 UEFI（GPT + FAT32 ESP），校验单引导布局，移除 ISO 后分别从所得物理格式的虚拟磁盘文件独立启动。逐个实测 `reboot`、`shutdown`；新 QEMU 进程重新挂相同盘后恢复 `zh-TW`。真实 FAT 文件逐字节匹配正常内核，另一启动方式的文件不存在。见 [光盘/安装汇总](interactive.log)、[文件校验](installed-file-verification.log)、[现场截图与两路串口](interactive)、[镜像校验](image-checksums.log)。
- 模块缺失：四项单独关闭均通过构建；全关的 ISO 仍在 SeaBIOS 与 OVMF 进入基础 TTY，`version`、`lang`、`ls`、`install` 不注册。见 [构建组合](module-configs-summary.log)、[运行汇总](minimal.log) 与 [最小镜像截图](minimal)。本阶段是静态可选模块，不包含动态装卸。
- 边界测试：RAMFS 宿主覆盖路径、临界大小、编辑、重入和终端隔离；语言宿主 ASan/UBSan 覆盖设置、损坏数据、UTF-8、换行、VT 重绘与像素；安装宿主覆盖缺失/错误/短 ABI、GPT/FAT 验证、258 个 Legacy 与 232 个 UEFI 模拟失败点。最终 ISO 的 QEMU SeaBIOS 7 组拒绝测试（多盘、大小、标记、只读、非空、已有 MBR、Ctrl+C；每组还试错盘号）中 8 个测试盘哈希均不变。见 [RAMFS](ramfs)、[语言](locale)、[安装宿主](install-host)、[安装拒绝](negative)。
- 首轮反例也保留：仅开启传统 virtio 接口时，SeaBIOS 对本机 QEMU 的 1024 项传统队列报告过大，未识别启动盘，Legacy/UEFI 的早期引导超时不算通过；最终同时暴露现代/传统接口，固件从现代接口引导、内核使用传统接口。实现试跑中的字体 LeakSanitizer 环境限制见 [失败记录](attempts)；禁用不可用的独立泄漏检测后重跑 ASan/UBSan 成功。

## 复现补充

以下命令在主仓根目录运行，用 `EVIDENCE` 指到本目录的检出或下载副本。脚本需要 Python 3.11+ 和 Pillow，且 OVMF 文件若不在系统默认路径则设置 `OVMF_CODE` / `OVMF_VARS`。输出目录应新建。

```sh
TOOLS=$(make -s tools-dir)
PYTHONPATH="$PWD/$TOOLS" python3 -B "$EVIDENCE/shell_qemu.py" \
    --iso build/MeridianOS-x86_64.iso --out ./evidence-full
PYTHONPATH="$EVIDENCE:$PWD/$TOOLS" python3 -B "$EVIDENCE/negative.py" \
    build/MeridianOS-x86_64.iso ./evidence-negative
make BUILD=build-min SHELL_TOOLS=0 SHELL_RAMFS=0 SHELL_LOCALE=0 INSTALLER=0 all check iso
PYTHONPATH="$PWD/$TOOLS" python3 -B "$EVIDENCE/shell_qemu.py" \
    --iso build-min/MeridianOS-x86_64.iso --minimal --out ./evidence-min
cc -std=c17 -Wall -Wextra -Werror -Iinclude "$EVIDENCE/ramfs/ramfs.c" \
    build/host/ramfs.o -o /tmp/meridian-ramfs-test && /tmp/meridian-ramfs-test
bash "$EVIDENCE/locale/check.sh"
SRC=$PWD; (cd "$EVIDENCE/install-host" && bash run.sh "$SRC")
```

可复跑脚本只在存档仓，不更改主仓的历史工具固定版本。截图为实际 QMP 画面，PNG 转换逐像素比对。未测试实机、Secure Boot、KVM 支持或 VMware；没有发版，也没有手动触发日常 GitHub CI。失败/掉电不承诺事务回滚。
