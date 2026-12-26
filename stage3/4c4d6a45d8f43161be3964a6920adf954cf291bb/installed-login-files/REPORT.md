# 已安装根上的受保护记录读取：双固件回归

日期：2026-12-26 UTC。主仓 `4c4d6a45d8f43161be3964a6920adf954cf291bb`，确切源码树 `e50c8ce38070d61c06ef25f6ee09a8974f10f113`。

## 软件和操作

Linux x86-64 云端容器，Clang/LLD 19.1.7、Rust 1.85.1，`VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328`。显式启用 `PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EXT4_PROBE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1` 后执行 `make installed-root-programs live-resources installed-root-base installed-root-tool check`。两个符号在部署映像中，五个程序和早期镜像与前一批逐字节一致。

用 `manifest / pack / check-system / seal / verify-system` 绑定新内核与两套人工部署盘；`make installed-root-iso` 回读双引导路径。GPT 分区边界、B 的 HOME 分区与原人工夹具一致；新 ROOT 过 `e2fsck -fn`。QEMU q35、单核 TCG、无网络、相同只读光盘与人工磁盘媒介，各测 SeaBIOS/OVMF；独占 QMP 检查只读属性和块统计。

## 首轮夹具错误与主测

最初 Legacy-A 把新内核与旧系统清单组合，来宾明确拒绝，未发布真实根；没有继续其他三窗。随后为同一受检源码重建与内核匹配的清单及目录分区，离线再次确认后重跑。

```text
INSTALLED: system manifest or files not confirmed; system not verified
INSTALLED: root not bound; stopped
```

下列主测发布真实只读根并匹配五个程序；没有部署可信的终端，故停在服务链交付前。没有读入用户凭据、启动服务、执行用户程序、登录或写文件。记录读取本身的正向路径仅见同批独立宿主报告。

| 布局 | 固件 | 光盘读取字节 | 人工盘读取字节 | 光盘与盘写请求／刷盘 |
| --- | --- | ---: | ---: | ---: |
| A | bios | 702464 | 10405376 | 0／0 |
| A | uefi | 843776 | 10405376 | 0／0 |
| B | bios | 702464 | 15845376 | 0／0 |
| B | uefi | 843776 | 15845376 | 0／0 |

```text
INSTALLED: ROOT static ELF and build matched: init mountd deviced logind mrdsh
INSTALLED: storage queries checked: mounts and device; no process delivery
INSTALLED: protected console unavailable
INSTALLED: init not published; status=4
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

## 原始记录 SHA-256

| 记录 | 摘要 |
| --- | --- |
| `build-profile.log` | `d461e39619d26cc36cc509794814c147f88e1110f8b87b379da2b0d21fb9bd17` |
| `rebind-fixture.log` | `e25c70351b75959afc77f5e198b137c04d0f50d26867aa0f5c326d5e87f877b0` |
| `preflight-rebound.log` | `a93dbbf15f3b7dea4d58ffc551df518b7eeed33adde31c9b35b4a4f0c6fc37d6` |
| `qemu-records.log` | `119397a358040baf1dfa7074b246a1fc1177cf6c4759e50cc65117cbe0a3ab54` |
| `qemu-records-bad-profile.log` | `9d9b9c829b05167261cb564dbb2b018b76869c8749f6a20b7af745bfb3903f51` |
| `rebind-first.log` | `add921b110cd49c89ccacea2359e0d90ec64ab6936fc7f6a214e8dee499e8eae` |
| `guest-bad-profile/A-bios/serial.log` | `789552bece97198dfe83c2098ca20ddb7744a8e4be161037e98c9b6c95511324` |
| `guest-bad-profile/A-bios/qmp.log` | `2b8e4a40b89cf970e28839d289bdf11217b7e9bd26c77abbe92f6ae6f1187490` |
| A `deployment.iso` | `d513a2a222ff36d66f9009d32699c60235b35c863b22c1f95274c7b0e62cea07` |
| A `medium.img` | `a22e346bac351968ecc0845b62316bc833d8e173e9100bc3b5dda20b3f527e01` |
| A `system.manifest` | `9156ce7be26204b9d1f44ba656ac25b4806d65dc424125fe2d5e5383c6f29d7e` |
| A-bios `serial.log` | `c285663d3159ece98c06b801d50e3b5030d82fd36ac2b0d65b3d43aad632461b` |
| A-bios `kernel.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios `qmp.log` | `106f4caf24f691744538fbf0f9ce750a6b2db33c4eb74464bec75df2aae4f07c` |
| A-bios `results.json` | `280604c4825b7d77e4f754c083592bd786a093073151bdb1e7f9939085936c22` |
| A-bios `screen.png` | `75c0b2b734b7f8d2fad40872623b0000bc4faf6fdeb0e1778965627eebcbd197` |
| A-uefi `serial.log` | `df588e06de7b28f0b24938f209ae03c06ff3b5baf0c3987a73cd22db9084ae7e` |
| A-uefi `kernel.log` | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi `qmp.log` | `f5f4beb99e03f8547c8f6522ec6f19317b11224d10d24e5f53ca1f43fcaafbf7` |
| A-uefi `results.json` | `5549f790547e098edede1ecaf0eb821b118d9a90fc142750f80d6b09e056aaf8` |
| A-uefi `screen.png` | `d58b55af1a263566eae9d54081e23f0faa388900d043154a4752667c3272c830` |
| B `deployment.iso` | `09a66c1b67e1cf3342244a491c000d5f62aeabf9cf1818643b222f0e1e56b02a` |
| B `medium.img` | `65f473ad6ded2739e1a0fa01262d093c8af344108e137d60bbe4ca98002c6715` |
| B `system.manifest` | `9156ce7be26204b9d1f44ba656ac25b4806d65dc424125fe2d5e5383c6f29d7e` |
| B-bios `serial.log` | `51adaa48c091af22156eb2a5ac2ac92480d86683dee37673c9337019de6dacaa` |
| B-bios `kernel.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios `qmp.log` | `9a22d6513a3a98b4534f031ad3588020039933b6a02d61ec170cbe2725111d1a` |
| B-bios `results.json` | `bd4adadf9580ebe17a92ee70b67cf5295943024f158ce81fda1721a0351fa930` |
| B-bios `screen.png` | `3703b12c746167b00b5637cd1800dca83e705a751cc890ed53e1288debc4d01f` |
| B-uefi `serial.log` | `f1ce4c482aaf23127762582f875844bd22e55f44494e8e4728855ce696536cc9` |
| B-uefi `kernel.log` | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi `qmp.log` | `20f5a8f3f6186fc015e12f61fa9230d7fe68ccc3c79175e752a49f2611457d30` |
| B-uefi `results.json` | `7377b26b9847a14d54aed0e066a47eecd8b67d38b4502c64adbc050cced922cb` |
| B-uefi `screen.png` | `5446eaf82e7ad81e9078f177ed863f849da091d15b689d3b68344879eebda2f9` |

截图为四场实际来宾 PNG；此公开报告仅列摘要，不分发原图或原始日志。

[宿主验证范围](HOST.md) · [关键宿主日志与摘要](LOGS.md)

四张 PNG 分别与上一批同场景的截图逐字节相同，不重复入仓。
