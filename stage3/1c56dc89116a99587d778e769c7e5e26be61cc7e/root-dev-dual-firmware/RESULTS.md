# 根卷首读开发档：双固件来宾到受保护登录提示

2027-01-02（UTC+8）。主仓 `1c56dc89116a99587d778e769c7e5e26be61cc7e`，Git 树 `19b20ec33b48c9feac986d9c895f2e412f622426`。QEMU 10.0.13，q35 TCG、单 vCPU、256 MiB、标准 VGA、传统 Virtio 只读盘，无 KVM、无网卡、无共享输入；顺序独占四次冷启动。布局 A：ROOT 挂载 ext4，HOME 位于 ROOT。使用同一只读开发盘字节，各正例单独签发、不复用的一次性宿主收据。无真实账号、凭据、镜像、二进制或发版产物入仓。

| 固件 | 独立开发收据 | 来宾结果 | QMP 盘读/写/flush | 截图 |
|---|---|---|---|---|
| SeaBIOS | 本次专用 | 真实 ROOT 首读；init 收齐三个服务；登录名提示 | 9684 / 0 / 0 | [登录提示](bios-login.png) |
| OVMF | 本次专用 | 真实 ROOT 首读；init 收齐三个服务；登录名提示 | 8151 / 0 / 6 | [登录提示](uefi-login.png) |
| SeaBIOS | 缺失 | 介质及设备预核通过；拒绝发布 init | 1704 / 0 / 0 | [隔离终端](bios-denied.png) |
| OVMF | 缺失 | 介质及设备预核通过；拒绝发布 init | 226 / 0 / 6 | [隔离终端](uefi-denied.png) |

QMP 指定的盘只读、写操作与写字节均为 0，镜像前后 SHA-256 一致。OVMF 从开机计入的 6 次 flush 在正负例一致，不是 0，也不将其逐次归因给内核或固件。四张图为当时 QMP PNG，无键盘输入和账号内容。真实组就绪要求实际 mountd 首读、READY 接收和存活检查；下一行受保护画面才证明提示，不等于已登录。**本批开发档 2/2 未重现旧首读超时；历史根因未定位，也未宣称修复。** 不提供会话、Shell 或持久文件验收，不推广到布局 B 的真实来宾、正式部署或整阶段。

```text
INSTALLED: VFS unique / published; read-only ext4
INSTALLED: init task scheduled; awaiting service outcome
INSTALLED: init and three services signalled ready; no login implied
[两条固件截图] Meridian OS | Login / Name (hidden):
[缺收据] INSTALLED DEV: independent test receipt rejected
[缺收据] INSTALLED: root not bound; stopped
```

## 验证与复现口径

- 开发档构建使用 `make VERSION=dev PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_PS2=1 INSTALLED_TRUST_RDSEED=1 INSTALLED_LOGIN_FILES=1 INSTALLED_LOGIN_WORKER=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_DEV_VALIDATION=1 SHELL_RAMFS=0 SHELL_FAT32=0 INSTALLER=0 installed-root-programs`。按专用设备部署档提供预选 q35 ROOT UUID；原生 ELF 使用已安装的 x86_64-unknown-none sysroot，UEFI 与宿主沿用原工具链。未用 root 工具可信性假设冒充正式制盘。
- 编译保护：全量、ISO、USB、发布版本和可写设置的开发档命令均拒绝，未制作 ISO。关闭开发开关的同组构建不链接收据对象，不含标记；独立保管方宿主 [用例](host/README.md) 6,904/6,904，Clang/GCC × O0/O2，普通 `make all check` 通过（含 23 Python）。fw_cfg 解析用合成端口交互四档各 14/14，使用生产解析源。关闭档的对照范围以宿主报告为准。
- 取证失败如实记录：初次工具路由漏识别 Rust 响应文件，裸机 core 未找到；修正工具路由。第一次模板链接因可写 RAMFS/FAT32 选项错误未通过；开发档明确裁掉写入、维护 RAMFS、安装器再通过。t01 BIOS 最初使用仅传统接口、无串口输出且未读盘；按仓库固件参数改用过渡设备后启动。一次预试结束竞争使 OVMF QMP 未建立；改为在同一启动器持独占锁。t01 OVMF 后已从串口看到拒绝，但错误要求 flush 为零，修改为断言零写字节且保留全窗 flush 计数。上述预试不计入正式矩阵；t02 改用含同保护立即失效修正的同版最终 PE。
- [媒体校验](media.md) 记录严格工具输入、关键命令与宿主 SHA。只使用独立保管方重新签发材料，不从受测盘反推许可、不使用历史收据、不在公开归档放测试盘或记录。复现运行时环境提供 QEMU_PRODUCT、EXCLUSIVE_QEMU_LOCK 与独立确认的 EXPECTED_DEV_DISK_SHA256，运行 `python3 run.py bios <只读开发盘> <该启动专用收据> <新输出目录>`，OVMF 用 `uefi`，缺收据用 `-`。归档启动器另外加入预先摘要对照和 O_EXCL 一次性标记，原实测四次也只各用一次并在结束后作废；不用同一收据重启或迁移。

## 完整日志 SHA-256

```text
15e087daa63a928cb8aa9d98e28111fc52d270ace87ac8b86aa74ab87779fd5a  t02-good-bios/serial.log
72111be5b60f17cc02725bae0e85c1c7db40bf8bac222b567d12e5f590479429  t02-good-uefi/serial.log
c53a34fe2d6901518b3e648831b09ad79ebca2c80e82bad935e32c6da00ced9f  t02-no-bios/serial.log
e1e2ec29d045bf9e0a6172bfc1e8633126585a0a4cf700afbe02bd0dd7f6e500  t02-no-uefi/serial.log
bbcb9bd220fd4857615a6c10996264268ef1136ffaa595d4543ae665f95c5970  t02-good-bios/qmp.log
1aeb68ec677442adab2476880d2ce71c3f78bc1aebb57f4191eca1cd5df39f3f  t02-good-uefi/qmp.log
166263ff4e3480bc62ad651cc605ebbaea1b4480ff6911e645af565a82e7a7de  t02-no-bios/qmp.log
f894b5e26a277effb738b6c423ff9b8f2a6170d9c6922e052f5ad8bd657f25b5  t02-no-uefi/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t02-good-bios/stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t02-good-uefi/stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t02-no-bios/stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t02-no-uefi/stderr.log
f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993  t02-good-bios/screen.png
820c4262c683111d4debfb522f48d05bfc63e4d6467c37c97775e6a6efcaba85  t02-good-uefi/screen.png
4560d8be05f2fe87be28b0aded577fbda655882e3c68dbdcbbf66be5d485b507  t02-no-bios/screen.png
15e0fc0dc7770466374ff99122a559a18d990030c030dea4c38c38a99b80e3ea  t02-no-uefi/screen.png
3c6af21d5fd35df61f4a37c31ba501c11440a9278185fc397d6c61e2f874852a  t01-no-bios/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t01-no-bios/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t01-no-bios/stderr.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t01-no-uefi/qmp.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t01-no-uefi/stderr.log
aa49e171e60d6b15713a54c6f242a20c659f0ccfb5383a3dad0e5fb223a800c1  t01-profile-no-bios/qmp.log
c53a34fe2d6901518b3e648831b09ad79ebca2c80e82bad935e32c6da00ced9f  t01-profile-no-bios/serial.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  t01-profile-no-bios/stderr.log
42d1af10afeed30ce0f3fd44c8e1a79427a4723361418fc215eb8e9199ab838c  t01-profile-no-uefi/qmp.log
e1e2ec29d045bf9e0a6172bfc1e8633126585a0a4cf700afbe02bd0dd7f6e500  t01-profile-no-uefi/serial.log
98908457b7bb5066999d8225acab45c8352e075f6bfab5857c3d65de9c93e499  t01-profile-no-uefi/stderr.log
23d7e2881085245d9d1ef5fa186080f4ef7f531726580a6e8c40623ea20778e7  build.log
68ab0247ff2e9f204cd86a6f2b7929bb3e100476bfa617bdd465bbfdcbe2e088  build2.log
7778975bd50c052a9030c2a3639f1affd1f01e6b070256ec3ec09ab276227287  build3.log
2b5e27972f6a4c234cddcce6e312b11afd4f386370a43579d1134b6c83d2ac26  build4.log
56566f54b1e7743b24ae8cf930024e914cef74845b0be9319af1dc2908de6dfd  regular.log
2f0eb90a89b4949f91a31fefab9f6a96d62b6232bd628194c9c3e3162893e4a4  normal-final.log
eb363e3546936e2d766b0bd3caad6df55fd7b8f0c4eb5e64050cac3b5f7907a9  clang-0.log
eb363e3546936e2d766b0bd3caad6df55fd7b8f0c4eb5e64050cac3b5f7907a9  clang-2.log
eb363e3546936e2d766b0bd3caad6df55fd7b8f0c4eb5e64050cac3b5f7907a9  gcc-0.log
eb363e3546936e2d766b0bd3caad6df55fd7b8f0c4eb5e64050cac3b5f7907a9  gcc-2.log
9766cf4458bb85a5624b910429e11f127acf56cf0c8eca7ca5fe7e48febf6e1b  clang-default.log
d84a9e7c61ab5c3fd8c4f6b37816d254eebabfdaaf8cfd9a9c464461d1558238  gcc-default.log
027465a66d951ab324e77f5591172197828357cd53328f74c9857cd3ea14af04  reject-all.log
027465a66d951ab324e77f5591172197828357cd53328f74c9857cd3ea14af04  reject-iso.log
fd7be4c8ccda2bf690653a44b3851d54b96c3666ef0af6a359049ff9826bc887  reject-release.log
027465a66d951ab324e77f5591172197828357cd53328f74c9857cd3ea14af04  reject-usb.log
0d4ce59ff4a5d85c59d14be49d4bf2cf5fee8a1a05de1a1216530c7206f9bf13  reject-writable.log
```
