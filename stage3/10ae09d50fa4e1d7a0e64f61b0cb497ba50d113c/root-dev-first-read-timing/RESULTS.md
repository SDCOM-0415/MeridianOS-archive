# 真实根卷首读：独立开发档双固件分段计时

北京时间 2027-01-03。主仓 `10ae09d50fa4e1d7a0e64f61b0cb497ba50d113c`，Git 树 `3abf592b975e6ace83351c0d8cf07fd2cd44ff45`。独占的 QEMU 10.0.13 q35/TCG、1 vCPU、256 MiB、无网卡、无 KVM、无键盘输入；布局 A（实际 ext4 ROOT，HOME 在 ROOT 中），同一只读 128 MiB 开发盘冷启动，两种固件各三次，每次使用本次独立输入。只读指定盘在窗口前后 SHA-256 均为 `96d4eab85e65aeebb925c4a89f5a8e3279d0c4b168845e57e5d87580e4ab1c28`。

| 冷启动 | 首次复核前 | 至样本 | 样本至第二次复核 | 复核后至服务时钟 | 合计 tick | QMP 盘读 | 写操作/字节 | 全窗 flush |
|---|---:|---:|---:|---:|---:|---:|---|---:|
| SeaBIOS 1 | 0 | 15 | 0 | 1 | 16 | 9734 | 0/0 | 0 |
| OVMF 1 | 1 | 17 | 0 | 1 | 19 | 8196 | 0/0 | 6 |
| SeaBIOS 2 | 1 | 15 | 0 | 1 | 17 | 9734 | 0/0 | 0 |
| OVMF 2 | 0 | 17 | 0 | 2 | 19 | 8380 | 0/0 | 6 |
| SeaBIOS 3 | 0 | 7 | 0 | 1 | 8 | 9671 | 0/0 | 0 |
| OVMF 3 | 1 | 11 | 0 | 2 | 14 | 8380 | 0/0 | 6 |

六次实际读根并收到三个服务就绪；同固件三张图逐字节相同，仅归档各一张：[SeaBIOS 登录提示](bios-login.png)、[OVMF 登录提示](uefi-login.png)。观测到的主要时段是首次复核到采样落戳（7–17 tick，包含复核/采样，不等于纯 I/O）。四段合计 8–19 tick，未碰原有 100 tick 截止；后续 READY 发送和 init 收件并未单独计时。**未复现历史超时，不能判断历史根因，也不宣称超时已修复。** 只验到受保护登录提示，不包含登录成功、会话、写入、HOME 重启读回、布局 B 或生产部署。OVMF 的 6 次 flush 从冷启动计入，未逐次归因。

```text
INSTALLED: VFS unique / published; read-only ext4
INSTALLED: init task scheduled; awaiting service outcome
INSTALLED: init and three services signalled ready; no login implied
INSTALLED DEV QA: first READ timing 0 15 0 1   [SeaBIOS 1]
INSTALLED DEV QA: first READ timing 1 17 0 1   [OVMF 1]
Meridian OS | Login / Name (hidden):       [画面]
```

## 制备、命令与边界

- 复用[上批独立开发档](../../1c56dc89116a99587d778e769c7e5e26be61cc7e/root-dev-dual-firmware/RESULTS.md)的构建参数、正版归档运行脚本与封存流程，不复用介质或一次性输入。按 Makefile 固定工具提交核验 BIOS 布局工具；以新版 `kernel.base` (774144 B，b9d1c620612aa03d8e6b082546d7bfc81c227f796abd0f7a12b5e38fa5873b9e) 执行 `mrd-installed-programs manifest / pack / check-system / seal`，独立目录 `verify-system`。封存 PE SHA-256 b1da16fa0c81565894c5484ccc7e0e495744a45b91ac25b124b6e66bc1e30587；清单 SHA-256 0801aa876cab35cbf74e82de6a679b2f2fcdbed916a8791a21098bb3abb09691。
- Debian trixie 的 InRelease 签名、Packages.xz 和 e2fsprogs 1.47.2-3+b12 及三个配套 deb 摘要均核对；只解包用于专门的普通文件。ext4 使用 4 KiB 块、256 B inode、4096 inode，`mke2fs -d -` 从内存流导入，原版 GPT/ESP/Legacy Carrier 读回标准盘，原版 `LoginVolume::RootA.empty_slots` 验空槽。独立测试记录走原生 `first_account::Record::reservation` 与 `login_password::prepare`。最终开发盘比对 ROOT 外全部字节；三类 ext4 夹具均通过 `e2fsck -fn`，最终受保护记录由来宾原路径复核。无凭据、真实盘、收据、裸盘、制品或归档 tarball 发布。
- 制备预检失败如实记录：首选 gpgv 缺失，改用系统 GPG 和同一系统信任钥匙环；首轮私有 stage 的子目录因 umask 变成 0700，被原 manifest 工具拒绝，固定子目录权限后通过；D-029 文本 UUID 未带连字符被拒，改标准格式后通过；用空槽读回函数时首个宿主辅助编译错误（误写自由函数），改用原方法后，缺两处受保护目录的空槽样本被拒；按原模板制备后通过。预检未启动来宾。
- 根代理在独占锁下顺序运行 `python3 run.py {bios|uefi} <只读开发盘> <单次独立输入> <新目录>` 六次，沿用上批 q35 参数。宿主 14/14 和开发档构建见[计时候选宿主记录](../../1c56dc89116a99587d778e769c7e5e26be61cc7e/root-dev-read-timing-host/RESULTS.md)。普通 `make -j4 BUILD=build-regular all check` 退出 0，所有本机检查及 23 个 Python 测试通过；其中 QEMU 框架测试是测试夹具，不计实际启动。

## 完整日志与截图 SHA-256

```text
1b9443d6528f650f0ef3dec1c69ae2bc73361d9eb8562ad97300b7a016aa02a5  bios-1/serial.log
4d7bba89d6527bed36d3c53808e7a4d515ab0deb6fdb8425bdcd8d96977a301a  bios-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-1/stderr.log
308e271fadb15c6187fa9167c36b86c264eae831cf37fb485c164c6f79827d32  bios-2/serial.log
e8fe0518acc45dc684b34dc8928deeb5c5b88db822f63b77dc01f9074957fd5b  bios-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-2/stderr.log
2c6e834401ab7911408b513315c144493b5e8c0f206d3669ad2bf6e119244d4d  bios-3/serial.log
dfea9961c6496f2e586b4a247eb6a09b72fad40718e9d7d77d22781d0f4e6144  bios-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  bios-3/stderr.log
b3da5666de12006ebfd25fa18660f6732b59463ad2e9caae31f2e54c35802708  uefi-1/serial.log
4d78a2fba315dee046f33ac6c60e220495541f21cbc7250b6f26f3158384dedb  uefi-1/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-1/stderr.log
b329cecc5fdd70cbb0fb4c9ba9227d99f2425969093add24b236457d2339600d  uefi-2/serial.log
7a682c5026da47f95550b4196deae3d872fdf31bf05dd6501eba6578a69c200c  uefi-2/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-2/stderr.log
183a5814046ec5aa4714ed787b7fad066029b4613bcf7497d741fbeaa67fa0a1  uefi-3/serial.log
31a5b15fce1ea6a6e84f9364a786b7c82d4dc2fca8fa44a0fc93967139b0fb97  uefi-3/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  uefi-3/stderr.log
2dad7684b914836543f2f73fe70ec9de3f1dc57f8fd7499c869fd93146ce5bd1  ext2.log
24435cd5ab3ff1264557532e995dbd3f4a72ab168d6f34b1416252a71ab9f246  make-all-check.log
f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993  bios-1/screen.png
820c4262c683111d4debfb522f48d05bfc63e4d6467c37c97775e6a6efcaba85  uefi-1/screen.png
```
