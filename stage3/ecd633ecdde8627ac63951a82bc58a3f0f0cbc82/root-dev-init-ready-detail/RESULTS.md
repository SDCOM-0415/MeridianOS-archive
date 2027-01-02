# 开发档服务 READY 失败取证

北京时间 2027-01-03，主仓 `ecd633ecdde8627ac63951a82bc58a3f0f0cbc82`，Git 树 `273d026d4bc409eaf0d9fcb7823a80623d76d674`。上批的单块 OVMF 出现过 `mount replies 7` 加退出码 9，未能得到失败服务和接收状态。本批开发档在 init 保留固定服务次序与原接收行为，只细分 READY 失败退出码（16/17 mountd、18/19 deviced、20/21 logind；偶数原接收截止，奇数其它未确认）。失败原回收结束后才报告已经保留的首读时序或不可用。不记录正文、句柄、身份，不更改普通/生产档运行代码、期限、授权或回收。

- 宿主 harness 调用实际 init.c 的 launch：每个服务角色按正确 READY、超时、正文长度错误、拒绝、取消、带值的错误答复六类。Clang 19.1.7 / GCC 14 × -O0/-O2 × 两档，各 18 条，共 **144/144**。验证正确 READY 仍做原存活检查、取消原码、普通失败仍为 9、开发失败只归并为本服务的超时或其它。不是来宾故障注入。
- 原开发档 `installed-root-programs` 开关完整构建通过；开发 init 8453 B、SHA-256 ee3e02bf3b8b873be04a9557a95002f82a15beac3bd2f400e4bab96955e220c8。普通 `make -j4 BUILD=build-regular all check native-init` 通过，含 23 Python；普通 init ELF 与旧版逐字一致，SHA-256 c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3。独立审查另比对了非开发 init.o 及正式入口的运行段，运行代码一致；CodeView 调试段不声称一致。补注释后重建的基线 kernel.base 与实际 QEMU 基线二进制逐字一致，SHA-256 810bf09e92f811e9cced32864212b9acdbf2cfa641f2ed294df6a96340d69312。

## 独占 QEMU 实测

QEMU 10.0.13、q35/TCG、1 vCPU、256 MiB、无网卡、无键盘输入、布局 A 原生 ext4 根卷；独立重做同版只读盘、逐次换新的单次输入。运行前用原工具分别核对 MRDSYS/D-029、封存 PE、GPT/ESP/Legacy、保护目录空槽和 e2fsck -fn。命令沿用[上一轮的 run.py](../../1c56dc89116a99587d778e769c7e5e26be61cc7e/root-dev-dual-firmware/RESULTS.md)，只增 `init departed` 作为等待终止事件，未改启动条件与原期限。基线保留 8 块；R1 是上批相同单行本地对照，仍不推。

| 档/固件 | 四段 tick | QMP 全窗盘读 | flush |
|---|---|---:|---:|
| 基线 SeaBIOS 1 | 1,14,0,2 | 9734 | 0 |
| 基线 OVMF 1 | 0,7,0,1 | 8130 | 6 |
| 基线 OVMF 2 | 0,8,0,0 | 8130 | 6 |
| R1 SeaBIOS 1 | 1,12,0,1 | 14540 | 0 |
| R1 OVMF 1 | 0,14,0,1 | 12765 | 6 |
| R1 OVMF 2 | 1,12,0,0 | 13453 | 6 |
| R1 OVMF 3 | 0,14,0,1 | 13453 | 6 |

全部 7 次实际首读、三个服务就绪到受保护登录提示：[SeaBIOS](bios-login.png)、[OVMF](ovmf-login.png)。写操作和写字节均 0；OVMF flush 为完整窗口记录。每轮前后两档盘 SHA 一致：基线 `c6e8b9b24b83087d10c28c47a3cf42ac7b1fed67a76e25cd4ea7a9c74145af2c`；R1 `04f92054d14f9d4b703697bf1e07e65c744772fc508641b74d808841d3649ec1`。两档封存 PE 分别为 d6ddca88aff989072170c29ab58fad4aa26a09e110156ec833671cfe25d86b90 与 ac87cfc7ef50001de6404e59dbf0f5d0fba1462671d842269634e19bff4bad0f。

关键日志：`INSTALLED: init and three services signalled ready; no login implied`；基线 SeaBIOS `INSTALLED DEV QA: first READ timing 1 14 0 2`。**上轮单块 OVMF 的就绪失败未复现；新增失败分支只有宿主测试证据。历史首读超时也未重现，根因未确认。** 未测试正式登录、会话、持久写入、独立 HOME 重启读回。没有制品、盘、输入或完整日志归档。

## 完整日志与归档截图 SHA-256

```text
fab0de7a897981c4d5da77c6c44543d6aaf9e61bb4ab407e9f270b03de1120b7  base/bios-1/serial.log
5fdfcceabae46e28d2119891bc0c3e037f8aaf64dcfc4a0c2ff5b8dbbacc2eca  base/bios-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/bios-1/stderr.log
4498bac1507398f203d1ee07e52296b67974cffce363138fce45cf7a3af63af4  base/uefi-1/serial.log
e3074fdb3f31246791ecf18b6d88903cad4165562b8c1e8d1cb696e31d88e1f9  base/uefi-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-1/stderr.log
2a3d8dbeb59a05bdf6c0407a9d36942b3953af531a89e2faddaf8c76b2182fc4  base/uefi-2/serial.log
9aa6a516292d1b9e441549340432936b34f789d8c68af0054e2698fab4ea43b3  base/uefi-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  base/uefi-2/stderr.log
0615d144377b9fcf2a20645b1426c267531618ce922b9a7ff2da0111a6b05b84  single/bios-1/serial.log
3c5ce0d45f9eb76419efab0a810f57379d41619585230b3e469cbab49b7ea0e1  single/bios-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/bios-1/stderr.log
4bd7595b1427f7505973f4d98ddafdd78657e27ae7c9861062554e758cc51352  single/uefi-1/serial.log
0bc5afaf8a02eb330d032445358c00887a748ef9ce06d877e7c779c94e2b33a6  single/uefi-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/uefi-1/stderr.log
0a592580833adc64d79ea6d81bcc46dcec64b3ad094b388eaf5eb5298800e30c  single/uefi-2/serial.log
ce18661a880de224475f0bbc13b8602a43ef7cf90807d736d1af32eeb3da2aac  single/uefi-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/uefi-2/stderr.log
4bd7595b1427f7505973f4d98ddafdd78657e27ae7c9861062554e758cc51352  single/uefi-3/serial.log
c9afb661accc422e1aa00b355bc4da7ccd88c8f4ed22355f15d323f7a5b03244  single/uefi-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  single/uefi-3/stderr.log
7ff40e6528eeee3fa454cfb9d9b2d44920fe66a5e446c6605290fec97d678faa  base-preflight.log
c79b421498a372a88b8693e6aa65ae72eeeb092b95b6fe7578a477f20ec88cf0  single-preflight.log
131eea9264365370700ee2983293a7dc017b6ace86429c3259e2c29d07cc0791  single-build.log
54683cb19a4fc2a417781a89a696c64259c4a310a6c03dde18428ea4cb6bf878  build.log
131eea9264365370700ee2983293a7dc017b6ace86429c3259e2c29d07cc0791  final-build.log
648b6767749e1b6a51e9f908ae8b77acc130b73399f744bbd60e80bb1a47f59a  regular.log
f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993  base/bios-1/screen.png
820c4262c683111d4debfb522f48d05bfc63e4d6467c37c97775e6a6efcaba85  base/uefi-1/screen.png
```
