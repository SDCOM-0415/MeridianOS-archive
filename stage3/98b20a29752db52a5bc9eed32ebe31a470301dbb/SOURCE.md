# 3A-4 可选 PTY 未提交整行清除

主仓来源：[MeridianOS 98b20a2](https://github.com/KSL-SERVER/MeridianOS/commit/98b20a29752db52a5bc9eed32ebe31a470301dbb)。
主仓父版本：`3a7338a4e46c4505b99f9aa1ce533d90e2142b3a`。
实测工作树提交：`bf94ed2d66f941d9d34e896bb5050019f6782a1b`；源码树与主仓一致：`041ed6e83a468811bf15d6e7b33e2f954414a5a9`。

证据包 280 项含 88 张实图；独立复验包含初次失败。
仅默认关闭、可信内核无回显模式显式启用。不会改原 TTY 或发信号，不提供用户会话。
