# 3A-3 · D-029 部署内核读取驻留根卷记录

2026-12-26 UTC。主仓 `08abb93f3be679756e6a1d7c2104b75ad7ff7764`。对照 `60094a361ad35befdc901d8b92010edbc0cbffa1`，实测源码树 `3b86e840b3a19b1f31679a76bb1ef03aa1fc539a`。仅针对这棵树。

**结论：独立部署入口的编译、PE 静态核对、受控宿主接口检查通过。** 未运行 QEMU、KVM、固件或真机，无来宾截图或串口采集。未选盘、挂载、切换 `/`、加载完整模块、验证系统文件清单或运行服务。这里只读到预期值，不授予启动或登录权限；记录匹配也须停机。不据此勾选 S3-BOOT 或任何阶段条目。

## 1. 干净构建与隔离

独立 Linux x86-64 容器；Clang/LLD 19.1.7，Rust 1.85.1，GCC 14.2.0，GNU Make 4.4.1，NASM 2.16.03，Python 3.13.5。Make 核对固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。两个干净检出先构建普通产物，再单独请求部署模板。两棵树各通过 5 个宿主测试程序及 23 项 Python 测试。普通构建不生成部署目录。

```sh
umask 077
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
test ! -e build/installed-root
make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-base installed-root-tool
```

逐项 `cmp`：以下八件与对照完全一致。普通 PE 476,672 B，Live 1,019,392 B，距 1,031,680 B 上限余 12,288 B。

```text
bc5ef982ffa64f367ba5e46a03f6cac1e085adb0114b1d0355c8662c7e7224bd  build/esp/EFI/BOOT/BOOTX64.EFI
0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32  build/early.img
177c45364ef4d726d95c9a1ce2eead3b13c9337f2ea7db48e8cf0e6bae49191e  build/kernel.pdb
1824bfe52cb066e1fc5f59a839f2fd4f079e0e7384b6325cb74b3f948a22951c  build/live/BOOTX64.EFI
e60fe269cc75e2255763985eb86d02fc39ed2d0b746db3dad4b02582b51beef3  build/live/kernel.pdb
6033a37aa23ae4ff4adac354cb3f8f19231d301c8e4849f85cad29196452f1f3  build/meridian-bios.img
63b4346f008b3985f0a6451799293536a82409c113e9c35dcd4fd63cb0382ad4  build/MeridianOS-x86_64.iso
96f5e3f2fa67cba5bbdd8caa06020d91f449ae3b6c661ba3f90cb97518306569  build/MeridianOS-x86_64-usb.img
```

部署模板由 477,184 B 变为 484,352 B。核对 `llvm-nm -u`、`llvm-readobj --file-headers --sections --coff-exports --coff-basereloc` 和链接映射：部署专用 `os_kernel_main` 取代维护入口，不引用磁盘初始化、设备中断启用、调度、样例启动或维护 Shell。普通与 Live 不含读端、解码入口或专用节。两处文档的 25 个本地链接及锚点、5 个代码段和 `git diff --check` 通过。既有 D-029、设计和阶段边界不改变。

单独干净构建 `TRUST_RDSEED=1`、48 字节版本名（`printf 'v%043d.0.0' 1`）的 `installed-root-base`：488,960 B，SHA-256 `3d7d89310e36498b5dc257cc8bfe987c99e9b058c0a14c261dc34649c8546d6a`，未生成 Live 或 ESP。两种部署配置都只嵌入一份 BearSSL MIT 许可；默认不启用随机数服务。分别传 `EARLY_ELF=0` 或 `EARLY_RUN=1` 请求模板均按预期拒绝：`installed-root-base requires EARLY_ELF=1 EARLY_RUN=0`。

## 2. 独立封装与驻留核对

仅使用本次受控构建。复用该版 `early.img`；`system.manifest` 为 ASCII `MeridianOS D-029 opaque transport fixture` 加 LF 的 42 字节运输夹具，不是有效系统文件清单。分别用 A 和 B 计划调用 `mrd-installed-root pack`、`check`、`seal`、`verify BYTES SHA256`。独立按规范拼出定长记录和完整文件，取预期长度和 SHA-256，不从接收数据导出预期值。

```text
MRDROOT 1 dev
kernel 484352 9e1b2599828e4121e2358b272b3beef70f2ea77337acfa2253ef037d58bff0eb
early 4112 0d61732ff17673a315cb0ef406c6493f9e2b7c71b0bbeca67a463fff9ba62d32
manifest 42 6ebb892c182b91ebe8f5a6f6fe8f70d38905bcf87580751dc905f7bfa829187d
root 12345678-9abc-4def-8102-030405060708 90abcdef-8123-4567-89ab-cdef01020304
home A
```

B 的末行替换为 `home B 5d237edf-1234-4567-b90a-111011121314 12131415-1617-4819-a021-222324252627`。

```text
A sealed 484352 609c87f06315dc8808069e1cfd7e6f7187be91d0e88384fee83e279e081dcdac
B sealed 484352 14237e38b0c0557804edc0da8b0b86f005da13532700fc42a0401665e2843d0a
HOST shared locator: maintenance=none live=none deployment=exact PASS
HOST copy planner, EFI entry, protected sections outside 1224 DIR64 fixups PASS
```

在模板和两份封装件上用已校验的 `python3 -B scripts/bios_image.py layout PE copy.inc` 只生成宿主复制表，不制介质。专用节 `.mrdroot`：文件偏移 `0x75800`，RVA `0x34e000`，虚拟长度 256，文件块 512，属性 `0x40000040`。Legacy 复制表覆盖该块，目标 `0x54e000` 对应链接符号。EFI 入口 RVA `0x178e0`，BIOS 导出 RVA `0x15380`；1224 个 DIR64 重定位项均未触及 `.early` 和 `.mrdroot`。未用原始 PE 文件长度替代内存映像大小。

## 3. 宿主接口，不是固件启动

从源码根执行 `python3 -B check_resident.py`。宿主检查复用真实 `src/boot/pe.c`、部署入口、C/Rust 读端、记录编解码与现有 BearSSL SHA-256。仅把已知 PE 的头、早期镜像和记录按实际 RVA 放进宿主只读数据段，未执行 PE 指令。固件交接前置、保护状态、硬件、日志和最终停机均由宿主接口代替；用非 PIE 低地址和 PIE 高地址分别检查 BIOS/UEFI 字段与基址计算，不能证明固件加载、实际页权限、显示或停机已生效。

GCC `-O2 -fsanitize=undefined -fno-sanitize-recover=all` 与 Clang `-Oz` 各测两档地址、未封装模板及 A/B 两种交付、保护可用和不可用。逐字节对照清单长度与摘要、根卷标识、HOME 布局与预期标识；失败要求输出全零。宿主捕获预期诊断和停机调用，确认无静默回退。

```text
INSTALLED: record read; HOME A
INSTALLED: record read; HOME B
INSTALLED: root not bound; stopped
INSTALLED: rejected deployment record; stopped
INSTALLED: rejected protected kernel paging required; stopped
PASS: 2 offline seals; 8 matching preflights; 4 unsealed refusals; 12 no-protection refusals; 24 halts
```

固定启动器面向普通测试介质并会附加可写测试盘；ISO/USB 使用 Live。部署模板没有受支持的只读双固件运行目标。本批未替换普通镜像、未运行 `make smoke`。PE 可信交付仍依赖外部独立核验，非安全启动或抗回滚。本批不覆盖外部输入、真实设备或任何授权决策。

## 4. 开发记录与失败

- 首版目标规则把配置文件误作 C 输入：`clang: error: build/shell-modules.cfg: 'linker' input unused`，构建失败。分离源依赖和通用依赖后复查命令、重建通过。首次目标符号审查还发现 `memcmp` 与切片报错依赖，改用有界访问和逐字节比较；最终目标编解码对象只需已有 `memcpy` 和 `memset`。
- 条件编译版在 `7110abc94d4dc0076cec9254529b6e50b73cb204` 上构建通过，但普通 PE 的 PDB 标识变了 8 字节，传播到 Live 和介质，一致性检查失败。弃用该版，改为独立部署入口，不动通用入口和 PE 读取文件。原基线重测普通六件一致，宿主 24 次诊断符合预期；在上列新基线重新完成八件对比、工具与宿主核对。
- 日志标识：`matched/reference/new-*/final-resident/profile/refuse-*` 为新基线；其余为上述原基线、编译迭代及复核记录。配置拒绝为预期结果。仅保留摘要和关键结论，不归档镜像、二进制、完整日志或验证压缩包。

### 宿主检查源文件及完整日志 SHA-256

```text
039733d975da507fe24c1c90f151b2f919304533c04204e5cd1a3994de0db474  check_resident.py
2a74a7bf0f13a9aab8857ef688ecdc14b73ecae70836b8c83fd615f53e5c18ab  resident.c
c740da418ffa285c1e9ea61bb629063b4a64a864c277a394c31565ea592a98e5  base.log
8df4b38173329d38f1aea1ea6c95b3efb7623c57f4e15557b0557181d99c88b6  codec-port.log
b2759d928aa2d9cf5fa439a81f149ed3610a27d2960adf7f70404f637eb4e4fa  codec.log
4325a804a5b847234d47cc4fb9288e53512a909ba0b68ec8e745ffc4233cb9bd  dev-build.log
c21ef589a059f5723ad5c4f29d2b16660bc96e1155e51663f3d4a0f9b994df69  dev2-build.log
1054336e9ba7acad0dba04b5f062b59ad0559175e16c565c3da64350fa8c4ca4  dev3-build.log
f950aba42e92384f8dc5c2b60241a0b3724cccde8ea67020f5abc20bf4c2e4db  dev3-symbols.log
d1a4b3fb758853082a86b549de714b930d534ef2274b9e15310ac60ec238e502  dev4-build.log
f99dd353a1cdba0ab01790c98214ecdef8f7849318e94caa7fc644195cb373d1  dryrun.log
8557da5254364704c53a416ddbd8fb1c62d33a507440229cea5039cc5785e306  dryrun2.log
7257b178ce92a1a30de3d0b85a65463f0ab29c245c613a30a091ce56d364732a  final-build.log
ffa01dab8a363fe392ccb04d2746f9072a44d49cf7de4205fa558dbd685b71aa  final-cmp.log
50ba42c84016d20d1e0b74e682951cd4a5fb8ca6d48639db187c7a44b7d6be5d  final-installed.log
cb2e6e00baf152e483acb5b1e46853118b7f95d535222f04ab493f9cd69328d0  final-resident.log
f63297880952586ee626803f85bdaab5781261672710e710082264c1eb36dee6  identity-first.log
f065893205813bd266fd4c4cde084ca1749aa4b144fbcdd6c479086b56b5082d  matched-build.log
50ba42c84016d20d1e0b74e682951cd4a5fb8ca6d48639db187c7a44b7d6be5d  matched-installed.log
d1e4ef0aa391ab66ed2f27f023b533def7f7f655a875162c85a67724e07ff8fc  new-cmp.log
061484f0a31084c28078d9885b276a4a68ac9485dd0e88f52324e77418278456  new-docs.log
03916e3af95d98e9c14886261f828950c843315bceeca124e669737c33a6aa3b  new-resident.log
a580d84bfb801a3f33dab804c236b0c9e59b7cf003e566f61d32b408084c59f2  new-summary.log
eed74be6ab197bfaf0dc2526b3dd2daaaf2ae4190766111f01f3faf467df9cf0  new-symbols.log
f56aebd2d371babce1768875ce328a59c3b9fc4014591db780c2a82da83bf55e  profile-build.log
67fed5e542e5bc0c1e406bed32fb89d34b4509f4e7ab863713b5a7e1e6aa7194  profile-check.log
7d39bbacac373edb765bceadbb12bc7424b3af965f847b7fb8331fc14aaf8fce  reference-build.log
7f26e25edc8f89df538e5742ee10d7cfce73ab8ac67d4ce13e538cea5dc35178  reference-installed.log
8eb9634593d97f9a070e6df257a1149e6174b4f8eff3db25b97261c4112a6f29  refuse-EARLY_ELF=0.log
8eb9634593d97f9a070e6df257a1149e6174b4f8eff3db25b97261c4112a6f29  refuse-EARLY_RUN=1.log
9378dbb039e6eaa267187a37aff80c962f441777a03327480506bd6eec0cffca  resident.log
c21ef589a059f5723ad5c4f29d2b16660bc96e1155e51663f3d4a0f9b994df69  test-install.log
a2dc6024fdabc684b683799d2bff0e9b8a18b6e1e6beb7d91566766e64f14303  test.log
a55ed77c6bb1ecc5669310eafc01f55dbe4ba6b60fd8bfd2a6dd4b3edbbbcec6  tiny-symbols.log
6fb82d3e2164e1dd9325341fb176c190f8e30e42b9c4b6a611068e933ed12dc0  tiny.log
```
