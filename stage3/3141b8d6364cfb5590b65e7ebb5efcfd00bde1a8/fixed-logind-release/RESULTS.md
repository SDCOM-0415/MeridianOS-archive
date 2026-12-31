# 固定 logind：缺后端时关闭就绪前的终端关联

2026-12-31 UTC；主仓 `3141b8d6364cfb5590b65e7ebb5efcfd00bde1a8`，树 `c020ae5cd6608150d05d04c2064c5ceb10352d6f`，基线 `d2d0508198c48a66dcb20bfd5a0c314a2d044ec4`。差异 SHA-256 `3cad85918b3b4d3ae45170aa133a95e01248bc72248d54802dc72d24fa7d9c33`。Linux x86-64 宿主容器，Rust 1.85.1、GCC 14.2、Clang/LLD 19.1.7，未运行来宾或使用图形输出。

## 范围与结果

- 实际固定程序在已确认 AUTH-OPEN、无认证适配器时，对同一私有方向 WRITE 一次 `drop-v1\0`，原期限不变，未收到成功回执时退出 12，不重发；收到回执后因无适配器退出 5。未得到终端关联不发取消。任何情形均未发送登录 READY。
- 生产进程门把关闭关联到原同代的实际角色 5 与其已收到的启用回执，保管方在新回复前关闭原关联。根代理审查确认仍保留原全身份、父等待、挂载、期限和只撤销原关联，不改变认证或普通会话授权。
- 真实 native.o、生产子服务分派、保护终端和常驻保管代码宿主联测。A/B 各正常关闭和无原关联 2 例，合计 4；在另一编译档模拟关闭已执行而回执在用户边界丢失，A/B 再各 2 例，合计 4。成功关闭与丢回复路径均检查同一关联从有到无；缺失初始关联是原样拒绝；没有登入。设备、policy、服务调度、文件系统和宿主 I/O 仍为测试模型。
- 裸入口两编译器/两布局合计 772 例，显式专用档及关闭专用档各跑一轮，均通过。专用档未封存目标链接通过：PE 849408 B，SHA-256 `e86450359c01b1b8128022502db17ac00fc14096a92715be09bd5bdd7ead69dd`；logind ELF 17122 B，SHA-256 `78bea611f4286eefa6991bbe36650a7022e6ad0d5f3341ac8427ddea9bd491b1`。关闭专用档单独链接 native ELF，入口行为无新 WRITE，SHA-256 `d6d08e96b62d2aaa1b8edcca7af033a6e5a51ba43b9469bdb05eeed09d5b5d39`；不声明与基线 ELF 字节相同。
- 已观察一个预期通信失败：保管方关闭后，宿主边界舍弃正常回复，入口返回 12，关闭不回滚。未核验账户、未接实际认证适配器、未验证部署来源、双固件根卷首读、服务启动、登录提示或真实用户会话，无来宾截图。

## 复跑

从[基线关联归档](https://github.com/SDCOM-0415/MeridianOS-archive/blob/09895a05aba7684928aab51769938dd8f6b75dc7/stage3/d2d0508198c48a66dcb20bfd5a0c314a2d044ec4/fixed-logind-auth-open/RESULTS.md)提交下载原八份夹具，复制到临时目录 T，执行 `(cd "$T" && patch -p0 < /path/to/drop-tests.patch)`。从本主仓源码根目录按该基线记录的工具链和 `build_profile 1` 命令构建同版裸机对象。以宿主适配器链接对象，不直接运行裸机 ELF：

```sh
bash "$T/check.sh"
CC=clang OPT=2 CASES='0 1' bash "$T/host.sh"
CC=gcc OPT=1 CASES='0 1' MRD_TEST_LOSE_DROP=1 bash "$T/host.sh"
make -j2 INSTALLED_LOGIN_WORKER=0 native-logind
bash "$T/check.sh"
```

关键结果：
```text
A/B each, normal: original linkage closed; exit=5; native-ready=0
A/B each, dropped response: original linkage closed; exit=12; native-ready=0
A/B each, missing original linkage: open=0; ack=0; exit=5; native-ready=0
```

完整日志仅保存 SHA-256：
```text
2f096d47d90ce1a6bb7460747e73c24d60b7d074883f54d304547dd0c90a3eb0  first.log
080d7d02b3b060c3a1e517c8a3c4accec7c26f30b646a7bae0378e908f9f8479  root-normal.log
de54b161d9ffcc06960239b0b63e859f86f271410f770d91cd58f7109a2e6a17  root-loss.log
1e685ac4fd2eb217811b1c640a9b25858b97c8b930fb9de85209896ca8056e41  root-entry.log
c6719514585222014008b046450a02a1a61a1a066f3f9b548b6ac65bbef011c2  basic-native.log
6d3d131ce56213db26f0ef75a856068cd8bf53aa3c57bd71058afca815502d23  basic-entry.log
```
