# 受保护输入交接观测：UEFI 未到输入阶段

- 2026-12-27 CST，主仓归属 ea20b2188cb8bc793cb8447d9075864759831905；实际未合入的预览树 `547f641408ecae16279c897c83054b87df07edac`，从 `2e96413774ce4e7b9107994c538fce1827d77b6a` 加 `INSTALLED_INPUT_TRACE=1` 独立诊断（默认关闭），补丁 SHA256 `d160e56b2c881eb7da6c56ea030bc2a69f6eb088af5420c4cd0ee076318eec23`。只在原状态跃迁后各记录一次固定的输入隔离及代理捕获，两者均发生在策略比对前；不记录身份、输入、长度和核验结果。宿主矩阵 240/240，通过关闭档代码对照。
- Linux 容器，使用已校验构建脚本 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-programs live-resources installed-root-base installed-root-tool`、独立目录 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso`。独占 q35 TCG UEFI 一轮，离线合成只读盘，实际未发任何键。
- mount 与 device 首次交换均就绪。mount 后续 READ 在第二次检查到限（`later 62`，分段 `4 1 2 5 4 4 2 2 2 0`），挂载退出后 init 的登录服务就绪接收被拒，init 最终 `reason=257 code=9`。未出现登录提示或任何输入交接标记；诊断未覆盖实际输入，不能据此解释上次输入后未到 Shell。未获截图、终止写入计数或持久化证据。不改路线图。
- 全量日志仅留 SHA256：运行 `77c6ead4189dad7cff1fe42c950b15455d7bd28389efad47ebd5978f4657794c`；UEFI 串口 `ff6d12e1d2be611b7c23060ec433195e8dda0354e107507fdae3f5a4bfdd5e94`；ISO `3f54c3f34a1a7789bcfb82ae573cc03ba75c81926afdb177756f080047485f00`。
