# 3A-1 负载下两 VT 中断和草稿隔离

正式来源：[MeridianOS a3d5249](https://github.com/KSL-SERVER/MeridianOS/commit/a3d5249bca46df4ca118c72198431e55e0421e62)。
该归档只补实测证据，主仓不改。实测默认基线为同树 `59e71b5d43c5e475fef5a7ea568e1a778b7718bc`，负载夹具仅改其隔离构建的入口对象。

79 条内部文件摘要、28 张实际截图，独立解包核验：两固件均使用真实 COM1/PS2 输入，QEMU TCG 单核；不作实时保证。
