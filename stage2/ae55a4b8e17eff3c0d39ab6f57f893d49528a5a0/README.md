# 镜像版本、TTY 字形和三语 Shell 帮助验收

- 日期：2026-12-21（北京时间）。
- 主仓：[`ae55a4b8e17eff3c0d39ab6f57f893d49528a5a0`](https://github.com/KSL-SERVER/MeridianOS/commit/ae55a4b8e17eff3c0d39ab6f57f893d49528a5a0)，基于组织迁移后的 `db84256b3a67d773f1fb881a06f78c9b787d2d2c`。
- 干净检出的实际测试树：`15cc7a22a0271ddd225ddf5c74f146029b3322af`（本地提交 `4bb43b35c38e2dcd9814fe522f1d14d0b1e36809`）。迁移后重放的唯一树差异为 AGENTS.md 主仓地址，源码、构建配置、测试工具固定版本均无差异，见 [migration-tree-diff.log](migration-tree-diff.log)。
- 环境：自己的 Debian 13 x86-64 开发容器，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、QEMU 10.0.13 q35 TCG（没有 /dev/kvm；QMP 核实具体加速器），OVMF 和 SeaBIOS。固定工具提交 `1e0f8af18dbf9bf11da62aa5f7c1f7ce18d38eda`，逐文件校验通过。详见 [工具链](environment.log) 和 [固件版本](firmware-versions.log)。

## 结果

- [版本矩阵](version-matrix.log)：同一未打标签的构建目录依次执行默认、`VERSION=v9.8.7`、再默认。三次均从 ISO **光盘**实际启动，在 OVMF（GOP 1280×800）和 SeaBIOS（VBE 1024×768）下经 PS/2 键入 `version`，分别得到 `dev → v9.8.7 → dev`。同版本不重建，回切后的 EFI 与第一次逐字节相同；非法显式版本拒绝。既有 `v0.1.1` 精确识别、版本传播到独立 USB 等附加用例在 `complete-logs-and-repro.tar.gz` 内 `version-cases/`，这是独立的中间版本树，不是最终树。
- [带版本号的 BIOS 画面](version/explicit/bios/version.png) · [带版本号的 UEFI 画面](version/explicit/uefi/version.png) · [无标签 UEFI 画面](version/dev/uefi/version.png)。同目录含实际 Shell 串口、内核日志和完整 QEMU 启动命令。
- [双固件 make smoke](smoke/make-smoke.log)：冷启动、重启、PIT、线程、virtio 磁盘读写还原、TTY 回显/切换/恢复和预期故障诊断通过；[构建与单元测试、完整复现记录](complete-logs-and-repro.tar.gz)。
- 字形：[BIOS 修前](font/before-bios-tty.png) / [修后](font/after-bios-tty.png)，[UEFI 修前](font/before-uefi-tty.png) / [修后](font/after-uefi-tty.png)。真 QMP 画面以 `7f314bf` 原码和单独附上 [renderer.patch](font/renderer.patch) 对比，故保留旧 `version` 文案以隔离字形变量。简繁混排和 `p/g/y`（也含 `j/q`）下伸可见，虚拟终端切回像素一致。最终树 ASan/UBSan（C 测试路径）覆盖 1×/2×、94 个 ASCII、441 个 CJK 字形、无语言包与光标边界，见 [最终字形测试](font/final-host-tests.log)。
- 帮助：[宿主测试](help/combined-host.log) 与 [真实双固件测试](help/guest.log)：38 条主题 × 3 语言 × 2 固件，含 `help mkdir` 三段内容、分组、未知建议、额外参数、无副作用、缺模块的裁剪构建及完整点阵覆盖。画面：[BIOS](help/bios-help.png) / [UEFI](help/uefi-help.png)。
- [release.yml 本地验证](workflow-validation.log)：解析 YAML、检查 tag/手动输入的值传给所有构建步骤、执行版本校验 shell 正反例。未执行发布步骤；没有新建/推送 tag，没有发布，没有手动触发日常 CI。

## 重跑与异常

适用的平台依赖见主仓阶段手册。未标记检出运行 `make tools` 后，从根目录执行 `bash <本目录>/check-build-versions.sh <本目录>`；可独立运行 `sh <本目录>/font/check_text.sh` 和 `sh <本目录>/help/test_help.sh`。实际访客帮助复现：`PYTHONPATH="$(make -s tools-dir)/scripts" python3 -B <本目录>/help/help_guest.py <空输出目录>`（Pillow；默认构建）。版本回归脚本含 `make -j4 all check iso`、`make smoke` 与三个 ISO 启动矩阵；单独解析版本时无须发布。

完整日志包保留首次 Clang wrapper 无法启动子进程（调整开发容器 wrapper 后通过）、帮助新增提示中间稿缺两个字形（补齐后 441 个字形通过），以及格式不合法版本的预期拒绝。日志中 QEMU 触发的 #UD 是既有 smoke 的主动诊断用例，并非启动失败。未测真机、VMware、KVM、GitHub 发布实际运行和 CNB 镜像同步结果。输出只存普通 Git；不包含构建缓存或生产镜像。