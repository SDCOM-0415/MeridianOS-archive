# SDK 增量在审阅树的实链复核

2026-12-24 UTC。独立 SDK 增量从 `8cd44e2` 移植；最终本地整合 `2d36d63e049cd6bb07639a8d7fc70a2e19671850`、审阅远端 `be48c3e5f92e4837f66d6f33d06a30bff3608178`、同树 `85a72d44a0c1f10ba50a6cf665dbf5ccab300165`。

- 用固定工具在隔离目录执行 `make sdk-lines`，复制模板到包含空格的独立路径再构建。真实 C/C++/Rust 可重定位对象无未解决符号；Linux 宿主的两种调用方式各 314,817 项断言通过，不是在 Meridian 用户态执行。
- 默认内核 `make -Bn all check iso usb` 与父树只在一条旧测试的 `PYTHONPATH` 绝对检出路径不同；仅替换该路径后全文相同，SHA-256 `8d0adce97452e036715bb590764aa6ace2f053728da9545f4ccfdae4e878aea2`。不把 dry run 当启动验收。
- 外部 fixture 首轮把绝对输入路径二次拼接，导致后一条宿主编译找不到 arena.c；已保留失败并按 fixture 签名改传相对路径。未修改产品源。完整构建/宿主重跑/首轮失败的 SHA-256 分别是：
  `3e302a2480667ff298197bfb54f41a9ad9a49e627454e0ee3a1e6e0d4b51ff6f`
  `6ceb582fd5c4d5df07a22a9f237b036cbe8d97963ec15ad962df0bd28a12c51f`
  `daed89b0eaab793d0588fdd40d11ab0d9d3131f0c2c0568fdad105291da4292b`
