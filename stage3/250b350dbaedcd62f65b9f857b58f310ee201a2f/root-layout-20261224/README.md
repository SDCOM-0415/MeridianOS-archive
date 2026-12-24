# 3A-3 局部验收：宿主根文件树预览

2026-12-24 UTC，Debian Linux x86-64 云容器。审阅提交 [250b350](https://github.com/KSL-SERVER/MeridianOS/commit/250b350dbaedcd62f65b9f857b58f310ee201a2f) 对应验证源码 163390289d8fba7b4ffe122aa922cbd1e39ae9b9，树 7c2928098354beb47db020b2cf619c912fdcce81 逐文件同一。主仓 main 未改、未触发 CI、未发版。

[详细验收](root-layout.md)与[原始日志 SHA256](root-layout-logs.tsv)。独立复核从提交干净导出，执行 `nice -n19 make -j1 VERSION=dev root-layout`，输出 1,229 B（只读报告），SHA256 c3de8bc889353443e5ad5f9dd2d711958bce652a6d434979d53a4ed5a0985a3c；25 个目录规划、3 项非可执行内容。复核日志 SHA256：b3303bddefd2a374c276f7b8b38ccd0ecda350fdf7db584a298044e73c794aba，通过。未生成 ISO 或 USB。启动路径无改动，未运行 QEMU。

预览不生成可安装树、挂载或应用实际权限；不代表真实根卷、首次账户或 3A 已完成。仅留文本结论和摘要，不入库生成报告、资源、镜像或截图。
