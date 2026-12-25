# 3A-3：暂存树与既有 Live 资源的一致性（离线）

2026-12-25 04:42:12 UTC，Debian 13.7 x86-64 隔离宿主，GNU Make 4.4.1、diffutils 3.10、coreutils 9.7。当前接收规则检出 `fb73ab381bdb0a9e2f57c113c5f1330b4afa3926`、tree `d434a710dafaa80b4a6da853124c8cea382a280c`；Makefile、资源规则、LICENSE、defaults.conf 4/4 blob 对齐该提交。

- 沿用既有宿主 `root-stage-check`，不新增第二个检查器。使用外部独立记录的历史 dev 暂存键 `c3de8bc889353443e5ad5f9dd2d711958bce652a6d434979d53a4ed5a0985a3c`，执行 `VERSION=dev ROOT_STAGE_SHA256=$key make -j1 -f <当前 Makefile 流> root-stage-check`，仅将该流中 resources.mk 的相对 include 指向当前目录的绝对路径。前、后两次接受；改用错版本 v0.4.1 按预期拒绝，退出 2。
- 从 `18b274c7` 和 `fbc73b3e` 的两次历史提取中，各取 ISO 可见目录、El Torito FAT16、USB FAT32 导出的普通文件。每处将 `MERIDIAN.RSC` 与旧可信暂存同名文件比较、将 `LICENSE.TXT` 与旧暂存的 `LICENSE` 比较：`cmp` 12/12 字节相等，分别 37,978 B、11,358 B。另三个不同配置的档案 38,014 / 38,119 / 38,155 B 都正确不相等（退出 1）。
- 当前 LICENSE、41 B 的 defaults.conf 与旧暂存相同；defaults.conf 不是这组介质提取的比较项。37,978 B 只指此次历史样例，不代表当前 dev 版的 RSC，较新的 `e1de78f` 曾记录 Live 38,145 B。历史存档依据：`e7cc4eb0`、`030e34db`（提取及相符的原始日志摘要）、`1a820a48`（旧暂存）、`4ceafd5b`（独立摘要）。
- 执行命令集合 SHA256：`743bc7e86150021c287ff8bc92c8b210f6c9071c384ab71b90816023038d764c`；原始 stdout/stderr SHA256：`e5dbd3e759965306bbfde696c6e1ddcbeec8918a588a812d2481febe7b7a46af`。只保留结果与摘要。

没有打开或重建镜像、编译、启动客机、接触真实根卷或写盘；没有产品源码变更。这里只证明现有接收规则和指定历史文件的离线一致性，不能确认当前 Live 产物、真实根切换或进程启动。
