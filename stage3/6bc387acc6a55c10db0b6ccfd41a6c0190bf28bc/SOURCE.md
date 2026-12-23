# 3A-4 服务重试建议限流策略

主仓来源：[MeridianOS 6bc387a](https://github.com/KSL-SERVER/MeridianOS/commit/6bc387acc6a55c10db0b6ccfd41a6c0190bf28bc)。
主仓父版本：`43419f21f6aa3c63ab403f061d9b9131ed0ad066`。
实测工作树提交：`0826d55d639aaa9e93d897e7774482cf2fb769d6`；源码树与主仓一致：`a9ea2fc2488523bde9cb87a7cacb61c9bd16c483`。

证据包 253 项含 80 张实图。独立验证了外置合成策略和真实 TTY 计时彼此分离。
仅针对调用者提供的合成时间生成建议；不启动进程、编排定时或恢复服务。
