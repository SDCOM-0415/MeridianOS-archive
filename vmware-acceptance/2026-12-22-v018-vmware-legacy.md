# Meridian OS v0.1.8 VMware Legacy 安装与硬盘冷启动实测记录（待推存档仓）

- 日期：2026-12-22（Asia/Shanghai，午间）
- 版本：v0.1.8，HEAD `6a2b782`（含 VMware SATA 保守 DMA28 单扇区修复 `df5455c`）
- 环境：VMware，Legacy BIOS，10GB SATA 虚拟盘（VMware Virtual SATA Hard Drive，20971520 sectors，PCI 02:02.0），VBE 1024x768，PCI functions=43
- 执行：用户实测，串口日志 COM1/COM2 由用户提供，Dots 核对，Muse 整理归档

## 过程与结果

1. **Legacy 安装（Live ISO 启动）**：选盘 sd0 → Legacy BIOS → 简体中文 (zh-CN) → 二次确认重新分区 → 安装进度 0/10/30/75/95/100% → 「安装完成。请先移除 Live 介质，再从目标盘启动。」→ shutdown 正常。AHCI 路径日志：`DMA28 single-sector flush`。
2. **移除 ISO 硬盘冷启动（两次）**：均走 BIOS stage 2（无 El Torito），识别 `sd0 installed 10240 MiB`，挂载 FAT32 DATA，进入简体中文 TTY1 Shell；`install` 在硬盘版正确拒绝（「请从安装介质启动后再运行安装程序」）。
3. **持久化**：第一次冷启动创建的 `WIN/`（用户输入小写 `win`，FAT32 无 LFN 落盘为大写，已另行写入阶段 3 S3-VFS 的 LFN 条目 `902c74a`），第二次冷启动 `ls` 仍可见；`disk` 显示 MBR 两分区 sd0p1/sd0p2 各 62 MiB FAT32 受保护、sd0p2 已挂载 /。
4. **关机**：两次均 `正在关机...`，COM2 记录 `Power: ACPI S5 PM1a=0x1004`。
5. **异常核对**：COM1/COM2 无 AHCI 读写错误、超时或内核异常。两次出现的 `MODULE unavailable id=7 status=-7` 为硬盘版未加载仅供 Live 介质使用的安装器模块，不是磁盘故障。

## 结论与未覆盖范围

- **通过**：VMware Legacy BIOS 下 v0.1.8 安装 → 移除 ISO → 硬盘独立冷启动 → 文件持久化 → 关机，整条链闭环。
- **未覆盖**：VMware UEFI 模式安装与冷启动；真机（非虚拟机）UEFI/Legacy；非空盘确认清盘安装的独立复验（本盘为此前安装失败后重试，是否等同非空盘场景未单独判定，不在此冒充通过）。

## 证据

- 用户提供的串口日志包：安装段 `meridian-com2.zip`（COM1 3919B / COM2 231B）、冷启动段 `meridian-com2__2.zip`（COM1 4710B / COM2 324B），原文随本记录一并入存档仓。
- Dots 核对结论（2026-12-22 12:03 CST 聊天回报）：Legacy 安装→SATA 硬盘独立冷启动链通过，无 AHCI 错误/超时，仅覆盖 Legacy 不含 UEFI。
