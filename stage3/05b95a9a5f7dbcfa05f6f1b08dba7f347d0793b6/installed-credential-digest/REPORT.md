# 受保护摘要的恒时比较：回归

2026-12-31（UTC+8），主仓 `05b95a9a5f7dbcfa05f6f1b08dba7f347d0793b6`（树 `aeb9accfc2e8773ce3616384b4d3677089181f03`），旧版 `e2a6b84e324706cdf4934835516cdfde2358ec40`，隔离 Linux x86-64，Rust 1.85.1、GCC 14.2、Clang/LLVM 19.1.7。两处哨兵改用与正文相同的上游恒时比较；结果、输入、拒绝及调用权限不变。其他普通元数据允许常规比较。

从[上一批记录](https://github.com/SDCOM-0415/MeridianOS-archive/commit/bffaa97b5faf0f8df369b7096614e3a3826a4726)复用相同编译配置与 COFF 试链脚本；在本版本根目录用本目录 host.sh，`CC=gcc OPT=2 OBSERVE=1`、`CC=clang OPT=2 OBSERVE=1` 各 1450/1450，`CC=gcc OPT=2 OBSERVE=0`、`CC=clang OPT=0 OBSERVE=0` 各 1448/1448。两份 A/B 合成夹具、生产读端和实际密码核验器，核验中撤销或过期不会返回 Checked，未注册实际运行的保管方。可在仓外执行 `python3 coff_calls.py <旧试链目录> before` 和 `python3 coff_calls.py <新试链目录>`：旧／新普通比较调用 2／0，恒时调用 0／2；试链未运行。无 QEMU、实际磁盘、模板封装、服务启动或登录验收。

完整日志 SHA-256：
```text
final-clang-0-0.log
final-clang-2-1.log
final-gcc-2-0.log
final-gcc-2-1.log
c4c230d0f0a1955df0c19c359dc6b707b2098f1181808ce581c2e369e3df02fb  final-clang-0-0.log
834b6c09ebd2af05cf0d40dad1f0e1c9f7509b84f54ab970938e1f2dd2770462  final-clang-2-1.log
64d566bf29f9e0a03f2f8af304484dd2c9e2d44b4125801cfaf1548a2d449d29  final-gcc-2-0.log
6161b9b0b570d01a828e5d0a1e76dd8fad435f19543da15bf3b9584c4b27bfe1  final-gcc-2-1.log
65526c0c124a111d1495af331b980f405d700692a0ec9b41d2c6d3c13d17ee59  coff-final.log
1ac3e014515320c34d587a14733b3b01224e5b6a16a4f4a03d93759d4052df04  sentinel-compare.log
1050df0eacef532167a53750d41bac6a64767e30f7000e47140370bca6d28f3f  independent-build.log
6161b9b0b570d01a828e5d0a1e76dd8fad435f19543da15bf3b9584c4b27bfe1  independent-host.log
65526c0c124a111d1495af331b980f405d700692a0ec9b41d2c6d3c13d17ee59  independent-link.log
1ac3e014515320c34d587a14733b3b01224e5b6a16a4f4a03d93759d4052df04  independent-call.log
989e4dfe23b424a2ee517c01fa5460f1632b796d30d477e9a6271386f5f42061  independent-call-arguments-rejected.log
```

独立复验第一次误给文件路径而非试链目录，在打开 probe.map 前失败；改正参数后核对通过。路线图未勾选。
