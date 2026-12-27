# HOME 重开候选：默认维护模式双固件回归

- 2026-12-27 UTC，主仓 `8242af2c884f334b4744bc40789c3d19cc45aead`，精确源码树 `5d22ac6f9a90b4710cbc918e01180a684bbe65f7`。默认档 `make -j2 all check` 通过（23 个 Python 用例及 5 个宿主程序）；第一次在线补取固定工具受外连限制，改为离线复制同一已下载快照并重新按 Makefile 验证 11 个文件的 SHA-256，通过后才继续。
- 与 f28e665 的默认档相比，EFI 与 BIOS 镜像各仅有 RSDS 记录内的同 8 个字节不同；测试盘逐字节一致。EFI SHA256 `84b80f00d8e336cb76272bd3fbd837b96d5e13edfc8062e1510cc921a5d83353`；BIOS `d61f7a4933d512ed7c4ab350d8faf3e66249b943437c7213ffca050cb638deba`；测试盘 `df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597`。
- `make -j1 smoke`，固定 qemu.py 来自 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`，以离线包装器限制 QEMU 10.0.13/q35/TCG、256 MiB、单核、无网络、临时启动介质与合成 Virtio 盘。UEFI（OVMF）1280×800 GOP 和 Legacy（SeaBIOS）1024×768 VBE 均通过冷启动、重置、维护调度、Virtio 读写恢复、VT 隔离和串口测试。证据各一张，截图为 QEMU 实采。
- 这是默认维护模式启动回归，没有在来宾部署此可选 HOME 读端，不含已安装根卷、生产登录或来宾重启读回。宿主重开的验收边界见 HOST.md。

完整日志 SHA256：
```
dff0a954771d872b35523532a3b3d9cc775dde2bb0e1437c4fa864823f69aac0  default-check.log
019ee503e145bd01ab5a4a055b0469a464a8d52f68c20aa3fb48a532aa5e0359  default-smoke.log
263da282cfae588587ecb0b540b94d3480c1a1f83f40b143b08de669afc50927  qemu-bios-serial.log
8f886a30f83eb1903ad8eb5229b48a61beea35e8f99eef61a57541b0a0a51126  qemu-serial.log
6b7a15c866745b627f540e61b81090c6ec7c71d0f8cd03df4bc4bd4925ae0a07  qemu-bios-kernel.log
358d35537715802db74094891bda1ef4e263cdd1f5aa2977a102a9fa12eab8b7  qemu-kernel.log
f5f4a23631398038759952cbbb7ea761f1394684523d838386aac2834b872000  qemu-bios-qmp.log
4b69109efe096d4743c8f373d2b62239adaeecbabec278db1ca2a28ca2298415  qemu-qmp.log
0cff0596d6b26e44d1f159f05a532602cdf1a05a1692a514369f0cdf30773078  qemu-bios-launch.log
73a8427697d2049b47c2c3ed2c8e5f6a38d3ebbb746886ba981b403d4e43af6b  qemu-launch.log
```
