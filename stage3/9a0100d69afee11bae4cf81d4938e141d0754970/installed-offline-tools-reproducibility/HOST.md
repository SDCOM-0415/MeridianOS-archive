# 部署离线工具：可复现源码路径

2026-12-28，主仓基线 `d0d690556c31bd52f97b7192809c641fc9b364b1`，正式修订 `9a0100d69afee11bae4cf81d4938e141d0754970`，已复核实测树与正式树均为 `037bdc96ec113ea2c2afdeed919ae75dc02e0fc7`。x86-64 Linux 隔离容器，GNU Make 4.4.1，Rust 1.85.1（含 UEFI/none 目标 core），Clang/LLD 19.1.7，GCC 14.2.0。固定工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 经主仓校验。适用验收制度存档仓 `fb026700dca018671aee531ebc07734d01839704`。

## 命令与范围

在两份不同路径、相同工具环境的主仓源码目录，以同一参数构建；修订后另加一份无产物目录的干净源码导出。比较下列两项库、两个宿主工具以及未封装 PE 的完整字节，检查工具和宿主库不含各自检出路径，且含 `/MeridianOS/src/` 前缀。此次不运行任何封装、部署或认证命令。

```sh
make tools
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 \
  INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 TRUST_RDSEED=1 \
  INSTALLED_PS2=0 INSTALLED_COMMAND_POLICY=0 INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1 \
  INSTALLED_OUTPUT=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1 \
  INSTALLED_MONOTONIC=1 installed-root-tool installed-root-programs
sha256sum build/installed-root/*.rlib build/installed-root/mrd-installed-* build/installed-root/kernel.base
```

另在同目录按开启 → 关闭 → 开启分别复测仅 `installed-root-tool` 与两目标联编。关闭时改用 `REPRODUCIBLE=0` 且不传固定时间，工作区参数、版本与工具安装位置保持一致。默认模块在单独的同一目录以修订前后的 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb` 比较。

## 结果

- 旧版跨目录比对失败。两库和两工具 4/4 SHA-256 不同。通用工具分别以 `11bd224502e4`、`c49d0f4c132b` 开头，严格工具分别以 `1b00e4de9ba1`、`8b4da0776486` 开头。宿主库和程序携带真实检出前缀，如 `…/src/resources/system_manifest.rs`。此差异不在原七件常规介质的复现承诺内。
- 修订后三个检出在同一工具环境、相同配置下两库和两工具逐字节相同，单独与联合构建的复现模式开关均未串档。回切关闭时，通用工具和库恢复到原目录旧字节；严格工具同时固定当次内核等输入，关闭档的二进制与旧的开启档不同；已核实前缀恢复、重新开启后全字节恢复，不要求关闭档跨路径一致。下列为三份开启档相同 SHA-256：

```
72f87c8a430d32f738b1b3f4b3e60942706e2ee5619c594e79fbfc1e2c809c79  build/installed-root/mrd-installed-root
fcb79fc4f92249d286b5c0967ee5dcd6438d03698b0c45cf7b8b969d973b9dd7  build/installed-root/mrd-installed-programs
ec750db61355f67b974b4cb7802188f1334b6f58757511214da48138c5b037ae  build/installed-root/libmeridian_installed_root.rlib
eb9c0072048b0903ad8a2b7b4733c9196d37464bf0ab672c19897a57afdb3c05  build/installed-root/libmeridian_elf.rlib
99e4ab0234ee32860340c88ea534d0beaf88e0bb22f86504501828fb0f64e411  build/installed-root/kernel.base
e5eb67c41b48d84628f5840d3ec5556f3ee30b2ba4b9b6be8c3fbeaaaf1666a9  build/native-mrdsh-ipc-hostname-uptime/mrdsh
```

- 同一配置修订前后未封装部署 PE（719360 B）、六个目标程序（含 20480 B 的 IPC + hostname + uptime Shell）、early.img、TTY 资源不变。PE 唯一 .mrdroot 的逻辑 256 B、原始 512 B 仍全零。默认模块改前改后 5 宿主程序与 23 Python 用例通过，普通和 Live 的 PE 与 PDB、Legacy/ISO/USB、两套 MBR 与 stage2、早期镜像、virtio 测试盘计 13 件产物哈希一致。
- 仅改善部署离线工具源码路径复现。未修改内核、启动代码、审批输入或配对条件。未验证跨宿主、跨工具链、固件启动、实盘、服务运行、真实登录；未用 QEMU 或真机，无截图，不勾选路线图。

## 完整日志与摘要清单 SHA-256

```
195462cf6ce657e8aa48ebf403f2ecdbfc414a2d41952972e9e6fd6dfe91ec9f  before-a.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  before-a-tools.log
7fd78faaf56062e5c6c99ac2f9beb87c108ad5cc0f5ccfe35523be8638f79580  before-a-pe.log
19d095acdf71206552f4a01dc201d40a0f5ec1b85552696f34adf1b7643ab06a  before-a.sha
56a84668fcb905ba67a75f17bcaf4eb988a8476fdf4e2e8a258416a201158172  before-b.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  before-b-tools.log
7fd78faaf56062e5c6c99ac2f9beb87c108ad5cc0f5ccfe35523be8638f79580  before-b-pe.log
016ae085023d679cdc9f77e42254a135835d0c6ffc18b0b635c919395e639b19  before-b.sha
db3d61c2220e57d122e3c3ade24ca3803da55e406a68c89e815052b99fa30ee5  after-a.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  after-a-tools.log
7fd78faaf56062e5c6c99ac2f9beb87c108ad5cc0f5ccfe35523be8638f79580  after-a-pe.log
6e3f94a91084d339c4169efd1a0d2a83cadc7cad7eabaa1a8e28ebbba70e9468  after-a.sha
ccb0ab7698ab6e01099f6b34a7558f0c8722f1c3f5a1e5e9f861ea350983be07  after-b.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  after-b-tools.log
7fd78faaf56062e5c6c99ac2f9beb87c108ad5cc0f5ccfe35523be8638f79580  after-b-pe.log
6e3f94a91084d339c4169efd1a0d2a83cadc7cad7eabaa1a8e28ebbba70e9468  after-b.sha
de42aabfb436b26e89a9fdbf3414f55d024b2a30c983ff07fce731ba3b79be2e  after-clean.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  after-clean-tools.log
7fd78faaf56062e5c6c99ac2f9beb87c108ad5cc0f5ccfe35523be8638f79580  after-clean-pe.log
6e3f94a91084d339c4169efd1a0d2a83cadc7cad7eabaa1a8e28ebbba70e9468  after-clean.sha
b27b03e8e9799efbb08bb8036d6022379a08141ffbfbc79ef95ce8ad08d258cd  off-single.log
cdc4c97406b37c594365f69acdde0f3d9b3e2c3499d8dd035ad9e43b11a6abc4  off-single.sha
975c9e35fa21ddf5f73040d24789938ab2dd1368daf5095aff0311c126a1c221  on-single.log
8d3d3b1810f477f6cf9647fc4399e6adbd7e2213a93ee49fe199e499d07ef55c  on-single.sha
2633693739daf964a7690f9daf21193b62218c8050377d9c992b44464d37b2df  off-both.log
658e78ffaea2243e2330a7aecfc143521846493815cc2bc8cce32e1bbf179aac  off-both.sha
e866d5ba10bcb1dbc7cfeb891c188d755b89366c8b91cadcf522abcb2ca932d8  on-both.log
6e3f94a91084d339c4169efd1a0d2a83cadc7cad7eabaa1a8e28ebbba70e9468  on-both.sha
bcc61683ed65a9728221e2a064dc198849788f48c980edc5b87bf08746d7b8e6  default-primary.log
3952caa93223e8df551e253e367c6fc74a33420c9b2640bc972660472a3acbaa  default-primary.sha
83b8e5c867de067c91baa13bfa71fc171b7bfd3cec50f412828d8eba88928864  default-modified.log
3952caa93223e8df551e253e367c6fc74a33420c9b2640bc972660472a3acbaa  default-modified.sha
```

发布复核：在另外两个干净目录独立构建 `installed-root-tool`，通用工具与对应库的开启档逐字节相同，SHA-256 与上表一致。第一目录在开启 → 关闭 → 开启的切换中再次验证了真实检出前缀只出现在关闭档，开启档摘要还原。未改用其他工作目录执行封装命令。

```text
4d9b4b6d0788633f888837f97e098b9f54738f07a436bcd5f4fe1783c50fd348  root-tool-on.log
6c5139879ae8e667cf8aef2f20c61acfb1fe1d1346ab8e988ab120debe4fa528  root-tool-off.log
4d9b4b6d0788633f888837f97e098b9f54738f07a436bcd5f4fe1783c50fd348  root-tool-revert.log
```
