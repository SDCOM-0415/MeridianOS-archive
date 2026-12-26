# 3A-3 / D-029：已安装系统根卷记录的离线打包与核对

- 日期：2026-12-26 UTC。主仓提交：`03bd88db66368e3793da53c8c59d957c3da1362e`。
- 对照基线：`07fd511ad4407e57f64e889e2d41a17a5573f3a2`。本次实际检测的四文件候选树：`b092daa291d36802f2f7c984caa0212d2a0cd5e3`。检测不覆盖合并后的其他变更。
- 环境：独立 Linux x86-64 容器；Rust 1.85.1、Clang/LLD 19.1.7、GNU Make 4.4.1、GNU coreutils 9.7、Python 3.13.5。工具缓存固定在 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。纯宿主测试，无 QEMU/KVM、固件运行、真机、挂载、设备访问或截图。
- 结论：**仅离线记录字节契约和现有构建产物回归通过。** 工具核对独立计划与三份受控普通文件，生成并核对 256 字节只读记录。未在 PE 中查找、插入或运行 `.mrdroot`，未检查系统清单内容语义，没有部署完整的早期模块、访问真实根卷、启动服务或验证持久账户；未据此勾选 S3-BOOT。

## 命令与结果

对照基线和候选分别使用干净工作区及固定校验工具缓存。两次均执行：

```sh
umask 077
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
```

两次五个宿主测试程序及 Python 23 项测试通过。逐个用 `cmp` 比较，以下六项均与对照完全一致。Live PE 1,019,392 B，余 12,288 B。未通过比较推断固件运行结果。

```text
a0e09a9c92fcfde883e759f56f72d58f0f74514ee21fa30e94ee16233fe474fe  esp/EFI/BOOT/BOOTX64.EFI (476672 B)
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  early.img (4112 B)
3b60e371f9226005ebc6468bb865c21d5827ce48c4bcd83c2e2231b60fe25675  live/BOOTX64.EFI
e00fcc2963c2fba2c20ab8df4a46e441306390010664e4524f8620aabc6061d7  meridian-bios.img
e9aea49eb0cb6918475334f00a2d4bf045ece670cd4f608d0af082bd2f20b580  MeridianOS-x86_64.iso
1eaec765b1ff1696baf9bcf3ffc20f76f8588044c12b9604082a05542e2609ab  MeridianOS-x86_64-usb.img
BINARY_IDENTITY_PASS
```

候选附加编译、格式核对和边界验证（下列宿主检查程序独立于主仓）：

```sh
make --no-print-directory VERSION=dev BUILD=../host-debug installed-root-tool
make --no-print-directory VERSION=dev BUILD=../host-opt RUSTC="rustc -C opt-level=3 -C overflow-checks=yes" installed-root-tool
make --no-print-directory installed-root-tool
rustc --edition=2021 --crate-type=rlib --crate-name meridian_installed_root -D warnings --target x86_64-unknown-uefi src/resources/installed_root.rs -o ../host-debug/libmeridian_installed_root_uefi.rlib
python3 -B ../test_record.py build build/installed-root/mrd-installed-root ../host-opt/installed-root/mrd-installed-root
for cfg in build ../host-opt; do
  rustc -D warnings --edition=2021 --extern meridian_installed_root="$cfg/installed-root/libmeridian_installed_root.rlib" ../codec_boundaries.rs -o ../codec-boundaries
  ../codec-boundaries
done
git diff --cached --check
```

另核对新文档 9 个相对链接（含标题锚点）及两个代码段。UEFI 目标只编译 `no_std` 库，不链接或启动它。初次离线冒烟用 debug 执行 `pack`、优化版执行 `check`，A 的输出为 0444、256 B、单链接。测试用普通 PE 和早期样本作为不透明字节夹具，不把它们当作满足要求的安装内核或模块镜像。清单夹具为 `MeridianOS D-029 opaque transport fixture` 加一个 LF，42 B。三个预期摘要事先固定，核对时不由被测输入反推。

基础 A 的独立计划如下，B 仅将末行替换为 `home B 5d237edf-1234-4567-b90a-111011121314 12131415-1617-4819-a021-222324252627`。在独占目录将三个夹具分别命名为 `kernel.base`、`early.img`、`system.manifest`，执行 `mrd-installed-root pack < approved.plan` 和 `mrd-installed-root check < approved.plan`。比较 Python `struct.pack`、UUID 规范字节和实际记录的全部 256 B。

```text
MRDROOT 1 dev
kernel 476672 a0e09a9c92fcfde883e759f56f72d58f0f74514ee21fa30e94ee16233fe474fe
early 4112 0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32
manifest 42 6ebb892c182b91ebe8f5a6f6fe8f70d38905bcf87580751dc905f7bfa829187d
root 12345678-9abc-4def-8102-030405060708 90abcdef-8123-4567-89ab-cdef01020304
home A
```

两档编译交叉复核六组 A/B、不同 UUID 和版本字段（含 48 字节边界），输出与独立参考逐字节相同；这里的版本字段测试不解释程序内嵌版本。多次打包、切换布局、重复卷标识、同名待发布文件、三角色长度或摘要不同、收到的清单正文不同、记录模式不符等均按预期拒绝。每次核对/拒绝前后比较目录项、inode、链接数、模式、mtime 和内容摘要，既有输出未变。两组编解码边界测试分别通过 4 个长度边界往返，按预期拒绝 60 组零长度、超限、全零摘要或未分配 UUID。无意外失败。

```text
REFERENCE valid-0-0-A 629e1bc9f76d48ca23a977eecd397aa45abc9789a62e3c0193e754bb5a5cc1da
REFERENCE valid-0-1-B d302f4b6e09448b0abf47abd483c32e23de7b4e1d24673ff0937c6ae993d4665
PASS other-size-kernel pack mrd-installed-root: kernel.base: expected a single regular file of 476673 bytes
PASS other-sha-kernel pack mrd-installed-root: kernel.base: SHA-256 check failed
PASS preserve-pending pack mrd-installed-root: File exists (os error 17)
PASS other-manifest check mrd-installed-root: system.manifest: SHA-256 check failed
TOTAL 2 tools; 14 created; 14 checked; 110 expected rejections
TRANSPORT_LIMITS 4 roundtrips; 60 expected rejections
TRANSPORT_LIMITS 4 roundtrips; 60 expected rejections
```

## 完整日志 SHA-256（不存原始日志、镜像或缓存）

```text
1f2082886e019e562557d9e62c33604dac220530ff8621d833ffd97032ef56a7  baseline-build.log
daacd1c219a4d731dcc926a0cb09c481676ae51d9a2b8bea07419d4ed3c22e6b  candidate-build.log
6a30758dd0632598cc2706314ce8a3d21874971604d18e45433911f1ac2ce901  identity.log
b6845cb5e341f6160749cfe2fdfbcf9a96fd0983a335f824b7cdfbce6690536a  host-debug.log
13be1eab37efd5bf2ee17c88cb2f37ccdcf64c97bbf4ea19647fab6d01cab395  offline-smoke.log
2bf7ac824039a4753c9c789c2852d6d3c4395281fdb1f050a63407ef3c84dd2a  validation.log
7454077a1b93bbd9c0546f9eed56008b792f3ffb78984a771312afdd6ac9047c  limits.log
0f958255c43b813f36fe8a9a59d31cb357e61a25aac922e9a7a6e8e0667bc218  docs.log
```

独立宿主检查源 SHA-256：`test_record.py` 为 `c586916861b07d5600799ef582c7fe9aef424f5c02ed073ed2420018f1806196`，`codec_boundaries.rs` 为 `b408cd323f2c20a996132fdb383c01e964610ea00932e15e8ee05e8d67551b8a`。

整合后另用 make installed-root-tool 编译，再用不含磁盘结构的独立 A、B 三文件样例核对记录固定 256 B 和 0444，第二次发布不覆盖，错误预期卷 UUID 和已变更输入拒绝。两组均通过。构建日志 SHA-256：19098ff5be0bf09f457d44d8203cc50f0db5615b4c3fe210979cb5831c86b657；运行日志 SHA-256：d4765f600f6332444615a17444aba12bd1a92450df234adc6187f302053b191c。
