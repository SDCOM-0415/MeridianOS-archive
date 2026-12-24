# Meridian OS 3A · 审阅分支的整合验收与手动服务重试

2026-12-24 UTC。记录精确源码树与适用范围，不等于 3A 整体结项。

- [第三轮整合](views/README.md)：审阅树 `e1e30ad35f0a8034eda661f0ca67bd58dc013a69`，远端 `ef5af939be8f96acebbe1099d0658153813ec4ca`。10 条路径实际通过；首次 BIOS 串口观察超时记录保留，未改产品。三项可选功能当时仍超过 BIOS 上限。
- [显式重试独立候选](retry/README.md)：6cce12c 双固件 8 次通过。另见 [独立启用对照](retry/single-controls.md) 与 [整合后首次容量失败](retry/wave4-retry-capacity.md)；不混用不同测试树。
- [修正后整合重试](fit/README.md)：审阅树 `5861fedbaf8a15b97a724ce3290526132f94c5b8`，远端 `0bfa20e3e6699744d040ac3c4540870c8f7a7f38`。双开后 Legacy Live 1,025,024 B，余 6,656 B，4/4 双固件启动通过；保留不通过的旧容量及新取舍。

本补充仅文本、关键段、原始日志摘要和结论，不增加截图或发布制品。
