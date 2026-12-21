# Codespace 独立验收（2026-12-21 晚）

- 主仓 HEAD：d79dfcaee5e550fe55a07b65b929e9e037972804（fix: 安装向导两次确认全盘重新分区并区分目标变化和读写错误），工作区干净
- 环境：Codespace psychic-giggle-qrww9xwqqqv2wvx，root，/workspaces/OS，KVM verified；remote 仍旧地址靠重定向拉取
- 依赖：clang-18/clang++-18/lld-link-18 等齐全；未导出 CLANG/CLANGXX/LLD_LINK 时 make all 因缺无后缀 lld-link 失败，按 README 导出后通过
- make clean && make all 成功；make check 成功（16 tests OK）；make smoke 双固件 PASS，accelerator=kvm
- make iso 失败：bios_image.py "PE does not fit conventional-memory staging window"，Makefile:246 build/live/bios-kernel.inc Error 2，无 ISO 生成
- 已覆盖：重启冷启动双固件、disk virtio-blk 读写校验
- 未覆盖：安装器选择式菜单、disk 磁盘管理器交互、关机、非空盘确认清盘安装（无自动化入口）
- 日志/截图：Codespace /tmp/accept/*.log、build/qemu-*.log、build/qemu-*.ppm（未导出）
- 结论：核心通过，ISO 构建失败，未推 v0.1.7 tag，已派 Dots 修复。Codespace 已停机未删除。

## 复测（2026-12-21 22:16，HEAD 2e3a9b8）
- make all/check 通过（17 tests OK）；make smoke 失败：smoke-uefi QMP response timed out（kvm）
- make iso 成功：build/MeridianOS-x86_64.iso 19142656 bytes，El Torito BIOS+UEFI
- ISO 冷启动：SeaBIOS 与 OVMF 均到 TTY1 OS> 提示符，截图 /tmp/iso-*.ppm（未导出）
- Codespace 已停机。结论：ISO 修复有效，smoke QMP 超时待确认是否偶发。

## 复测（2026-12-21 22:35，HEAD 38dea80，QMP 修复后）
- 构建/check 通过；make smoke 连跑 3 轮双固件均 PASS（kvm），QMP 超时 0 次
- make iso 成功 19142656 bytes
- noVNC：图形 TTY1、help 输出、install 方向键菜单正常；无盘友好提示
- Legacy 完整安装：10GB 空 SATA 向导全流程（选盘→Legacy→简体→两次确认→100%），移除 ISO 硬盘冷启动进 Shell，语言简体保留，write persist.txt 重启后仍在
- UEFI 完整安装：同上（GPT→繁體），硬盘冷启动、语言繁體保留、文件持久化
- version 显示 "Meridian OS 0.1.0"（本地构建版本注入待核）
- Codespace 已停机。结论：全通过。
