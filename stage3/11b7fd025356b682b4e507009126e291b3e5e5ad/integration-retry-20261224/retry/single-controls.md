# 时钟服务手动重试：单开对照补充

2026-12-24 UTC，主候选 `6cce12c75befdb93cecd2299bc730c5699871801`，tree `6ef0b710cdc9cae2c0d9213283326494c5599192`，父提交 `0fc3efe09885b1d396bbf56c4249a87c7f5b4fa4`。环境与同目录双开记录相同（Linux x86-64、Rust 1.85.1、Clang/LLD 19.1.7、固定工具 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da）。此补充只计 2 个独立干净构建，不新计任何客机。

各执行 `make tools`，再 `make -j1 VERSION=dev <唯一开关>=1 all check iso usb`。均通过原版 5 个原生测试、23 个工具用例、ISO 双固件 El Torito 目录及 USB 构建。未启用双开专用的计划/重试单元体积选项。

| 唯一开关 | 普通 PE / B | Live / B | 离 1,031,680 B 上限 / B |
| --- | ---: | ---: | ---: |
| IPC_CLOCK_QUERY | 480,768 | 1,027,584 | 4,096 |
| SERVICE_RETRY_POLICY | 478,720 | 1,022,976 | 8,704 |

关键摘录：
```text
Ran 23 tests in 0.284s
OK
build/live/BOOTX64.EFI 1027584
build/esp/EFI/BOOT/BOOTX64.EFI 480768
Ran 23 tests in 0.098s
OK
build/live/BOOTX64.EFI 1022976
build/esp/EFI/BOOT/BOOTX64.EFI 478720

原始记录全量 SHA256（均通过）
7cdcbb01b93423db82e2faf4dbc4012e2b53ca7790656967451e5229b4287519  guard2-clock.log
c4d0c126d610d6c86e786ac2756a017f63ee7a6dbbb8ebd4ebc77b33661c98cd  guard2-policy.log
272cf1b7bb3e341ce3a2d3bca677531032014c8623879d18a60e1b3a004e0c72  guard2-controlbatch.log
dd40b4d2c268cb00a6ad7fc785b7381053b785170d4ef4809c090b5d8e06a5d6  guard2-review.log

产物摘要（不附二进制）
b8de1eaa8dfd8f30b4ef3496a7fab0e942f4fca460f1fdd6a485aa538c3a7d57  clock/live/BOOTX64.EFI
d8c2053f8dcca7284bd2fab90898579ef24507a58af8b3a9be82a19f683c2ad8  clock/esp/EFI/BOOT/BOOTX64.EFI
ca38d0034cc388d4de039c5d5edcf98340eca129d1bbc84250514d3fc4c6fc7f  clock/meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  clock/virtio-test.img
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  clock/early.img
926a4fac7344847aea5a50b72e3ca2652240157c8713fb28ff96049a802e505e  clock/shell-modules.cfg
110e127acaa9cbf8846d7bb2207a643d9774c185387798fdf29326b4e1e62930  clock/MeridianOS-x86_64.iso
794edb393e4aeacadf04c9c0188e45a80e0fa180b2c57f223b05d1c171344b85  clock/MeridianOS-x86_64-usb.img
934e6004bc7f5b467c9ecabbce3f3c6c25a58f6f044464f58d3bee26952f0e57  policy/live/BOOTX64.EFI
a4878a7f5582415d10458620567014080eb24fd2d1ec998685eb7e0d5cefd9ac  policy/esp/EFI/BOOT/BOOTX64.EFI
e8d1fab40a779f09c2a15efeab1150e6a72d4a7f15791c92b5b0fdd1f25b396d  policy/meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  policy/virtio-test.img
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  policy/early.img
58011db3eb2c922ff2f44d080712620db16416b4cb0d42d13a366fb38753af4e  policy/shell-modules.cfg
b7f3e0f4aabfc4c7c44587f5b49ad680eb720001709e3ca59db0ae858d4ea5f6  policy/MeridianOS-x86_64.iso
f6a6172c7a4cfd22b61f669bfaa036252e11998f4b1ad0a25780d95d45a09783  policy/MeridianOS-x86_64-usb.img
```
