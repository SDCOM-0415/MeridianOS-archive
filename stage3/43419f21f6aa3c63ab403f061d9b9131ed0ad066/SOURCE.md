# 3A-1 内置模块停止原因只读快照

主仓来源：[MeridianOS 43419f2](https://github.com/KSL-SERVER/MeridianOS/commit/43419f21f6aa3c63ab403f061d9b9131ed0ad066)。
主仓父版本：`4c0b059afa5a0694b4805fd7a4c118d40d025a99`。
实测工作树提交：`02dce216570796a29803705baf0910bdd871d011`；源码树与主仓一致：`03c658c717c53e0870b8cb1a6bcc867019cab7e1`。

证据包 176 项含 60 张实图，独立解包逐文件验过；真实双固件只读观察且未停止任何模块。
默认关闭；不改变实际 stop 或实现动态装卸。
