# Legacy READY 单次临诊对照

2026-12-26 UTC，云端 Linux、QEMU 单核 q35 TCG、独占人工只读布局 A、无网络；临时诊断树 0e3f605bf97c593e084f15f1fddd1d64e9991c20，未发布。与前批相比增加退出后输出的匿名摘要；保留所有正式复核和截止期。运行 ready-only A bios，确认真实三项服务就绪与固定像素名称提示后退出。

这次 Legacy 启动到 READY，零键盘输入、只读附件、块统计零写。由于 init 在观察结束前未自行退出，没有采集到仅在失败清理后打印的耗时摘要。不能与此前失败当作已修复的稳定结果；未执行密码、普通 Shell 或持久写入。

| 产物 | SHA-256 |
| --- | --- |
| results.json | d3e22d1279755664dfc505ca2b76594a2e57962488c091d7083d94b8e0b73df8 |
| serial.log | aefb0aa43e2e16ff5ccae1bff75a183713118f2246aca1705d71819ceaa2fc7b |
| qmp.log | e7299f238e2f1f8440a5acc70e1eed3be4992ab4616a52eb2b0e054c6784a8d1 |
| screen.png | f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993 |
