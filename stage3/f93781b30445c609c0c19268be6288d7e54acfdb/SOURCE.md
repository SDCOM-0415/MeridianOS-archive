# 3A-3 Live 磁盘启动缓存查询

主仓来源：[MeridianOS f93781b](https://github.com/KSL-SERVER/MeridianOS/commit/f93781b30445c609c0c19268be6288d7e54acfdb)。
主仓父版本：`a3d5249bca46df4ca118c72198431e55e0421e62`。
实测工作树提交：`28efd098354bc1b00dcd11fc4bce7813459885f3`；源码树与主仓一致：`31f5a6304759f9f12d8f9161d68bef14a589488a`。

证据包 321 项含 96 张实图，指定源码、两固件实命令与隔离调用入口记录独立复验。
仅读启动时的缓存，不重新探测或授予安装资格，没有 4Kn 支持结论。
