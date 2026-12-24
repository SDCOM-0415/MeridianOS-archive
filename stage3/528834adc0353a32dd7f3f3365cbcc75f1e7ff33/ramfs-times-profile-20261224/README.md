# 3A 局部验收：RAMFS 文件时间及易失资料初始化

2026-12-24 UTC，Debian 13 x86-64 云容器。审阅分支源码 [528834a](https://github.com/KSL-SERVER/MeridianOS/commit/528834adc0353a32dd7f3f3365cbcc75f1e7ff33)，树 `2783d3e9b72f906a934adc169317819cf73a2f40` 与实测本地 `3ad44c41dbea4318af9f66f26ece935c850b3971` 完全相同。时间增量审阅提交 `04b91958cdc60151ed1c587b14286beb95639280` 对应本地 `5b50f3c4d9b953774e11df74a0d67f9386fd459e`，树 `1fb8a1cf89ed1557ef34e40141991e1bede09f04`。未推主分支、未推标签、未发版、未触发远程 CI。

- [文件时间](ramfs-times/README.md)：独立源码的两次默认和两次外部探针均通过（双固件）。普通 RAMFS 文件的创建、访问、内容修改、状态变更时间及分辨率；不承诺 UTC 准确性或其他文件系统。独立时间试验只有串口/QMP。
- [易失目录初始化](account-seed/README.md)：独立源码的两次启用原版和两次外部样例夹具均通过（双固件）。仅从指定版本的合成 RAMFS 文本初始化空目录，不用于身份认证、登录、授权或持久配置。
- [整合树验证](integrated-smoke/excerpt.txt)：11:48:30–11:51:16 UTC，用锁串行进行默认和 `RAMFS_TIMES=1 ACCOUNT_SEED=1` 两种配置的 SeaBIOS/OVMF 标准烟雾，共四次通过。标准烟雾使用私有临时启动副本与合成盘，包含合成盘读写还原，不宣称零写；七件正式构建产物前后 SHA256 相同。每次产生七幅真实 framebuffer PNG，四次主画面人工核对，尺寸与像素检查覆盖所有 28 幅。只保存本地原图与公开摘要。整合版未通过私有探针重新调用两项功能。
- 整合树用 pinned 工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，各次在干净目录运行 `make tools` 和 `nice -n19 make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 [选项] all check iso usb`。启动使用固定脚本 `python3 -B qemu.py --build build --firmware bios|uefi smoke`，Q35、1 vCPU、256 MiB、TCG，无网络。默认 Live 1,019,904 B（余 11,776 B），两项同开 1,023,488 B（余 8,192 B）。原样上限 1,031,680 B。独立时间试验的另一个四开组合超限，仅报告失败，不支持。

原始日志只保存 SHA256 和结论。此目录无二进制、截图、PPM 或打包文件。未验收真实根卷、隔离用户进程通信或首个账户登录，不关闭 3A，不推进 3B。
