# 3A-3 FAT32 长文件名：独立只读展示解析

2026-12-23 UTC；Meridian OS 原生 x86-64 容器，QEMU q35 / TCG，无 KVM。正式 GitHub main 父 `70925d07cfdbdd1df9b3d166cdbb4f1d156a40cd`（树 `071ff4866433aa13957b8da17d0c3fb14d6a5856`）；本地重放候选 `f9c2dc03f3c4d62f9a8a2c8858d53f08a523807b`（树 `1e094699ccf2ece40bef7003e7f21c99e644931c`）。新父已按 GitHub ref 与 Git 对象核验。旧候选 `313621e4bf255664d006f688d127dedeffd18ebb` / 树 `91c06fbde4d62765b8612ca08603b0d11984de9f` 的补丁与此次 stable patch-id 相同；旧证据包 SHA-256 `f023a5a71595fcb25f4e483fcbcf716962d2dc80683304bb72526ea210ea5577`，仍保留原样。工具脚本和测试来自 Makefile 标定提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的已校验副本。新包采用精确组合树复跑，未把旧 run 代填为新结果。不推送、不发版、不触发远程 CI。

## 成果与边界

旧 DATA 挂载和写盘校验主动拒绝长名条目；VFS v1 目录项上限 31 字节且只允许无空格图形 ASCII。此次不改这些约束，不让此前拒绝的盘进入现有写入路径，也不借短名跟随长名。候选新增 Rust/no_std 纯解析器，在同一个已读的 512 字节目录扇区里，检查短项与最多 15 个连续 LFN 项的顺序、末项标记、校验值、类型、零簇值、UTF-16 终止和填充；无损输出大小写保留的 UTF-8 展示字节。最大 195 个 UTF-16 单元 / 585 字节。坏链、非法字符、孤立代理项、不完整的跨扇区链等回退合法 ASCII 8.3；无可表示的合法短项则无结果，缓冲区清零。没有为展示名赋予路径/身份、卷完整性、授权、匹配或写入语义。

尚未接入 Shell、DATA 或 VFS 目录显示；没有新增磁盘 I/O、公开 ABI、创建/改名、挂载、启动或执行行为。未验证 Windows 特定变体，跨扇区 LFN、非 ASCII OEM 短别名、FAT32 通用只读卷、真机/KVM/VMware 均不在此批；未勾选 FAT32 LFN、S3-VFS 或 3A 项。

## 验证

- `host.log`：6 组通过。三种 UTF-8 宽度 × 1–195 单元，585 个长度/字符正例精确检查全名和零尾；另外覆盖大小写和空格、代理对穿过两目录项、顺序/校验/类型/簇、填充、终止、控制字符、保留字符、短名/无效目标回退、扇区结束和超限。独立 `mkfs.fat -F32 -s 1` + `mcopy` 创建的纯临时资料盘，`fsck.fat -n` 通过；真实扇区里 mtools 写入英文及中文长名和旧短名，解析精确一致。只保存这 512 字节合成根目录数据，不保存盘镜像。
- `link-probe.log`：以项目 rustc 1.85.1 / no_std / UEFI COFF 参数强制发出解析函数，只依赖内核已有的 memcpy、memset。旧候选发码时发现本环境缺少 llvm-nm，以及 Rust core 运行时/中间 memchr 引用；历次失败均留在旧证据包。此次首次编排曾将已经就位的两份外置 harness 复制给其自身，复跑直接指向精确候选。首次 stock smoke 编排在生成产物摘要后遗留 BUILD 工作目录，`make` 未找到目标，未启动 VM；从精确源码目录重跑。保留两次编排记录及 `first-smoke-wrong-cwd/`；独立测试未遇到产品失败。
- `make -j2 --jobserver-style=pipe BUILD=… all check iso usb` 与 `SHELL_FAT32=0 all check` 通过；`products.log` 核实正式对象只公开既有 FAT32 目录接口，未接入该解析器；裁剪件没有 FAT32 对象。
- `smoke-stock/`：默认产品的官方 `make smoke-bios` 和 `make smoke-uefi`，冷启、重启、控制台、PS/2、线程、串口、TTY 和受控 Virtio 写后复原检查。**这两组官方 smoke 的 Virtio 临时盘按原用例有写入再复原，不是零写盘证据。**
- `live/`：默认 exact 镜像，SeaBIOS/OVMF × ISO/USB，分别执行 10 个控制台与易失 RAMFS 回归，QMP 在引导后和测试结束均为零写/零刷盘，观察窗口内计数和引导介质、临时盘的完整 SHA-256 不变。实图是 QMP screendump 转成无损 PNG；两链为 1024×768 / 1280×800。这 4 组与官方两链合计 26 张实图，只作为原版启动和现有行为的回归，**不是在来宾里执行长名解析的证据**。
- 复现用 `reproduce.sh <evidence> <clean-source> <new-build-parent> <toolchain-env> <verified-fixed-tool-cache>`。静态无告警构建、宿主与 QEMU 子命令分见脚本、原始日志。详细固定工具与固件摘要见 `versions.log`。

规范格式参考：[微软 FAT 文件系统规范 v1.03](https://www.pcjs.org/documents/papers/microsoft/MS_FAT_OVERVIEW_103-2000-12-06.pdf)，没有复制外来实现。仓库检查覆盖 AGENTS.md、COMMIT.md 和决策/路线图；只更新 design/roadmap，不更改阶段决策或用户操作说明。

## 后续设计建议（未实现）

以只读块句柄建立单扇区实体目录的可选提供者；保留旧路径入口和短名身份。只在新只读验证中识别长名展示容器，绝不改变老可写 DATA 的拒绝条件。可选版本化尾接口返回单独的展示名、长度和回退来源；使用调用方有界缓冲，容量不足不截断。目录完整校验后一次发布，迭代不产生 I/O。不接启动或执行。
