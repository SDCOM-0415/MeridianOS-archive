# 双启动发行光盘验收（v0.1.0 准备）

- 日期：2026-12-21（UTC+08:00）。主仓提交 `ccf782c1e2d603d7a33320f2200bf8dd2f776a8a`（树 `c5b8ecdef7149497218ee3ca312337167a232cc9`）。
- 测试从干净快照 `b38cd99efccac3d551f77ef31825e6ba6448d22f` 构建。推送前接入维护者的 `70b6149`，最终树与实测树仅差 [日常 CI 的手动触发配置](retained-ci-setting.diff)；内核、光盘引导、打包逻辑和 Release 工作流逐文件不变。
- 环境：Dot Debian 13 x86-64 自有容器，未用 Codespaces。Clang/LLD 19、Rust 1.85.1、NASM 2.16.03、QEMU 10.0.13/q35/TCG、SeaBIOS 1.16.3、OVMF 2025.02、xorriso 1.5.6。
- [测试 ISO 摘要](SHA256SUMS-local-test.txt)：18,302,976 字节；两种固件均使用同一 ISO，只挂只读光盘（UEFI 另有 pflash CODE/VARS），不挂可引导硬盘也不挂 virtio 测试数据盘。
- [原始目录验证](catalog-wire.log)：校验头和签名正确；BIOS 是可启动 no-emulation 主项（平台 00、4 个 512 字节单位，镜像 LBA 34），UEFI 是可启动 no-emulation 次项（平台 EF、32768 个单位，镜像 LBA 63）。BIOS Boot Info Table 指向对应 ISO LBA，UEFI ESP 为 FAT16。

## 结果

| 项目 | 结论 | 证据 |
| --- | --- | --- |
| 干净构建与单测 | 通过：5 个宿主测试程序和 16 个 Python 测试 | [日志](build-catalog.log) |
| SeaBIOS 光盘 | 通过：CD 专用二阶段、1024×768 VBE、TTY1、键盘执行 help 并返回提示符 | [截图](bios-tty-help.png) · [COM1](bios-com1.log) · [COM2](bios-com2.log) |
| OVMF 光盘 | 通过：ExitBootServices、1280×800 GOP、TTY1、键盘执行 help 并返回提示符 | [截图](uefi-tty-help.png) · [COM1](uefi-com1.log) · [COM2](uefi-com2.log) |
| 原有两条磁盘启动回归 | 通过：两种固件均完成冷启动/重启、TTY、线程、virtio 及输入检查 | [日志](disk-smoke.log) |
| VMware、真机、直写 USB、Secure Boot | 未验证；不能由 QEMU 光盘结果替代 | — |

截图使用 QMP 导出的 PPM，并核对转换后的 PNG 解码像素完全一致。光盘测试未挂 virtio 测试盘，因此光盘 COM1 的「expected one legacy virtio-blk device」不代表回归；另一次磁盘 smoke 实际通过了 virtio 测试。首次运行用 Unix QMP socket 被容器拦截，未进入固件，保留 [测试异常](attempt1-optical.log) 与 [QEMU 诊断](attempt1-qemu-stderr.log)；改为 QMP stdio 后通过。

## 复跑

```sh
git checkout --detach ccf782c1e2d603d7a33320f2200bf8dd2f776a8a
make -j4 all check iso
python3 verify-catalog.py build/MeridianOS-x86_64.iso
OVMF_CODE=/usr/share/OVMF/OVMF_CODE_4M.fd \
OVMF_VARS=/usr/share/OVMF/OVMF_VARS_4M.fd \
  python3 test-optical.py ./iso-evidence build/MeridianOS-x86_64.iso
make smoke
```

将本目录的两个验证脚本复制到检出目录以复跑，或者用其绝对路径调用；脚本与证据不在主仓。依赖 xorriso、dosfstools、mtools、QEMU/SeaBIOS、同版本 4M OVMF 与仓库构建工具链。

## 发布状态

修复已推送主仓 main。Build and boot x86-64 维持仅手动，本次未触发日常 CI。尝试按要求执行 Release ISO 的 workflow_dispatch（main、version=v0.1.0），但容器 GitHub CLI 未登录，连接器没有 dispatch 操作，云浏览器连接超时；[触发日志](release-dispatch.log)。本次没有创建 v0.1.0 标签或 GitHub/CNB Release，v0.0.1 原样保留。容器测试件不是官方 Release 资产。
