# mountd / deviced：READ 超时退出分类（宿主）

2026-12-28。主仓提交 `70361a09e47a4226c831f7ea871d14eff1d14549`；主仓基线 `ec2cc2be516490e941bee31fadd8962382aec599`；候选树 `ddb9b98218f3cd638b13240b4389b8ab4710ab16`。x86-64 Linux 隔离容器，GCC 14.2.0 + UBSan、Clang/LLD 19.1.7、Rust 1.85.1（含 x86_64-unknown-none/uefi core）、GNU Make 4.4.1。使用主仓固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的已核验缓存，`make tools` 复核通过。按存档仓 `fb026700dca018671aee531ebc07734d01839704` 的 ACCEPTANCE.md 记录。无 QEMU、KVM 或真机，无截图或实际介质，不读取部署批准或凭据。

在主仓根将[测试源](storage-read-status.c)暂放为 `.qa/storage-read-status.c`，用下列命令分别核对旧版及已提交版本。程序在宿主直接编译实际存储入口与 SDK，使用合成 D-028 请求回复和内存中的角色数据。不执行目标 ELF，不注册、模拟或签发任何真实部署授权。

```sh
mkdir -p .qa
for role in mountd deviced; do
  for cc in gcc clang; do
    flags=-Oz
    if [ "$cc" = gcc ]; then flags="-O2 -fsanitize=undefined -fno-sanitize-recover=all"; fi
    "$cc" $flags -std=c17 -Wall -Wextra -Werror -DMRD_STORAGE_ELF=1 \
      -Isrc/user/storage_services -Isdk/include .qa/storage-read-status.c \
      src/user/storage_services/service.c src/user/storage_services/"$role".c \
      sdk/src/start_data.c sdk/src/start_pack.c sdk/src/bytes.c -o .qa/probe
    .qa/probe
  done
done
make tools
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 \
  INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 TRUST_RDSEED=1 \
  INSTALLED_PS2=0 INSTALLED_COMMAND_POLICY=0 INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 \
  INSTALLED_OUTPUT=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1 \
  INSTALLED_MONOTONIC=1 installed-root-programs
```

- GCC 和 Clang 各运行 2 角色 × 2 布局 × 19 情形。旧版 16/152 未通过，均为首读、第二轮观察 READ 的 TIMEOUT:0 被归类为 7，非 6。示例：`/sbin/mountd layout=1 mode=1 reply=11:0 got=7 want=6`。候选和第二份独立干净导出各 152/152 符合。断言见 storage-read-status.c 的 cases 与 mrd_storage_call_v1；覆盖 160 B 绑定、184/120 B 首读和周期读、到期时钟复核、异常非零值、短读、I/O、取消、停止、空轮询与一次就绪；超时不补发、不重读，不改等待时限。诊断仅在绑定后进原有私有错误流。退出码不定位是否已读盘。
- 重新联编与另一目录从候选树无产物导出构建成功，六个目标 ELF、早期镜像、TTY 资源、未封装 PE 两次相同。mountd 7868 B，SHA-256 `c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9`；deviced 7685 B，`8cb88de7388e9e346b20c4f08acc20858dda41a88130c05321aa27de9e609162`。两者各增 16 B。未封装 kernel.base 719360 B，`187e4d35af159b0da49dc91d02b2eb3ed86cc2f3df970aecba2627512f5b832a`，唯一 .mrdroot 逻辑 256 B/原始 512 B 全零。原先独立核准不能直接复用。
- 额外跨目录逐字节比对未全通过：宿主严格工具 4417920 B，分别 `71862d2d8660e0294e03283a726d36d9e2f976205cdff31751b0f5261dc716db` 与 `709aed0ff477a246b7bf2e55a6a7492c10c5e15103441e40531447793e629ce7`，分别含两个不同的绝对源码目录前缀（system_manifest.rs）。工具构建成功，未运行部署命令，不作为跨目录字节一致的证明。超时修订不改构建规则。
- 未验证：双固件启动、实际 D-028/读盘与调度、服务就绪、登录、持久化。无封装/部署，未运行 smoke；该修订不是消除实际挂载超时的证明。路线图不勾选。

下表为完整日志 SHA-256（不入仓原文）。旧版回归失败，两个候选回归通过，三次联编通过；info-* 为上面列出的程序、资源、工具、PE 检查摘要。

```
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  baseline-tools.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  after-tools.log
8232de23f9a74be21df1f29ac6c14b8825af4121e283d407154a5d6b407a7e4a  status-before.log
75407dbb2d34d4b6a5f56ce35adf138ecb632932918a37dbdd839f8940ed8a65  status-after.log
75407dbb2d34d4b6a5f56ce35adf138ecb632932918a37dbdd839f8940ed8a65  status-clean.log
d9cf72dee737ede2fdbc01356df3e16478876c4cb41e10c8bdf3f629dec7384f  baseline-full.log
39374fe3c913311d7dee12e5f37f1ded10f38eaabc48a0d7043ef2118df4fd87  after-full.log
31013855eb7380397de7ef0045ceae159842b787e2874562b1d9cbac1219ef90  clean-full.log
0e40dd6814e90b92e23dc293edfa4b643d5836e09dbe6208211007e556c2d7c5  info-before.log
87bd4d1775d62d47c4c3a483f15ade871c97d6ea6ae79e716c55a1141ad1a3d4  info-after.log
86371c80d584b7c61c02e3a7e9c0f55e75856c59370b94c552fea8106556506d  info-clean.log
```

## 默认档回归

在另一份基线源码导出先以空产物目录运行，原位仅应用此候选补丁，再用同一目录、相同参数执行 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`。两次 5 个宿主 C 测试程序和 23 个 Python 用例通过；普通/Live 两个 PE 与两个 PDB、Legacy BIOS 镜像、Live ISO、USB、virtio-test.img、early.img、两套 MBR 与 stage2 计 13 件 SHA-256 全部一致。源文件不进入默认构建，不等于运行固件。两次核对清单 SHA-256 均为 `3952caa93223e8df551e253e367c6fc74a33420c9b2640bc972660472a3acbaa`。

```
41b6d1c53e8d35748f814019242296f4531caf410cc9bb4708029591828233ca  default-before.log
4e2f249c9b280f83d68f4dfe59da9da95dd7e1bd6c2ca77df27bb3cd6b50c5ca  default-after.log
```

发布复核：在另一个干净检出中以同一测试源独立复跑，前版 16/152 错分、提交树 152/152 通过，前后输出摘要同上。首次未初始化此容器的 Clang 路径，调用退出 127，不计入用例验收；初始化后重跑全部四组。默认档执行 `make -j4 BUILD=<同一构建目录> all check`，两个树均通过 5 项宿主程序及 23 个 Python 测试，EFI、BIOS raw 镜像、受控 virtio 盘逐字节相同。默认档的[独立双固件回归](../../ec2cc2be516490e941bee31fadd8962382aec599/default-dual-firmware-regression/QEMU.md)是基线证据，不算已部署路径的测试。

```text
486e43e0594861e10ac5d796ff83927d21fae9084085ad797323647c4586bd77  initial-env-error.log
8e99f0bd30624230ba5db8088d57975e21e2746d2a8596404779ef5357a86942  initial-baseline-env-error.log
37d72e172845e218f65ac9febb1360902006efa7edd6fd21fe73b451912e2d05  default-baseline.log
c26d352372002f7a1cff67aa8698d1d8f349b6f0d3dbeabcd6dfb3392c7dd138  default-candidate.log
250870d095a516be2a7e3175e6481e51ee218e3274b668b2a133b318b1dda3ee  esp/EFI/BOOT/BOOTX64.EFI
1284c094de9f02db284ad661aeaa673ba3b5bacbe34e0d28ceb4cde4bd5b43dd  meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
```
