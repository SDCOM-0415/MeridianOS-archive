# 专用终端设备的隔离：双固件实测

2026-12-26 UTC，主仓 `78e97e2e23ec527db05a3601acec228862b12394`，源码树 `b48440a57a729120077ee38d4f1155e5873655bd`。linux x86-64 云端容器，Clang/LLD 19.1.7、Rust 1.85.1、QEMU 10.0.13。

`INSTALLED_PS2=1` 为显式、默认关闭的单核隔离部署档。以事先选定的合成卷标识和 q35 拓扑执行 `make installed-root-programs live-resources installed-root-base installed-root-tool`，与既有受保护终端、部署授权、固定根记录配套编译。部署 PE 676352 B；五个程序和资源与前一批相同。`manifest / pack / check-system / seal / verify-system` 与 `make installed-root-iso` 匹配新内核。两个人工 ROOT 分区通过 `e2fsck -fn`，B 的独立 HOME 不变。

每场都在 QMP 启动来宾前断言 q35 的六个固定 PCI 功能、两个只读附件、单核 TCG、无网络，不连真实磁盘。SeaBIOS、OVMF × 两种布局。确认专用设备已隔离并看到专用诊断画面；未注册可信凭据服务，因此没有终端租约或用户输入，一律未发布 init。没有启动服务、普通登录、命令、写盘或真机结论。

首轮 A-Legacy 已达到设备隔离，但测试脚本错误期待内层“凭据提供方不可用”。实现先拒绝没有 vault 的终端租约，实际记录“protected console unavailable”，后面的首任务也未发布。修正断言后，保持源码、光盘、数据盘不变，另开独占窗口跑四场。

| 布局 | 固件 | 光盘读取字节 | 人工盘读取字节 | 两设备写请求／刷盘 |
| --- | --- | ---: | ---: | ---: |
| A | bios | 704512 | 10405376 | 0／0 |
| A | uefi | 843776 | 10405376 | 0／0 |
| B | bios | 704512 | 15845376 | 0／0 |
| B | uefi | 843776 | 15845376 | 0／0 |

```text
INSTALLED: dedicated console isolated; no input enabled
INSTALLED: VFS unique / published; read-only ext4
INSTALLED: ROOT static ELF and build matched: init mountd deviced logind mrdsh
INSTALLED: protected console unavailable
INSTALLED: init not published; status=4
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

PNG 实拍只显示 `Meridian OS | Console isolated`，无其他终端内容；两种固件代表图私下交付，公开记录只留摘要。

[独立宿主设备组件证据（488 场合成）](HOST.md)

| 记录 | SHA-256 |
| --- | --- |
| `kernel-enabled` | `4ab14e7a1f1cf7c097b760b899a2550c1335172a563f30a25ce6271ebad61413` |
| `rebind-fixture.log` | `c3b2e242f5cab0b51fda1fd24258dc430f96bf5760e7a974b0d09b069394a034` |
| `preflight-final.log` | `1de5cd470323f3f76ea4eac4aae76e1752da4acf06b49aaff9ba63b06fa99cf2` |
| `qemu-device.log` | `2005258342889da7ac28de805de9cfdc55a9763a9d79ab52dfe7ad4e4f5fc98c` |
| `qemu-device-assertion.log` | `440b8594cf0aabed4b02eb81988e8c18718d5cb926972f57fcb42d314011772c` |
| `guest-assertion/A-bios/serial.log` | `bc5e01f7d3115afefb2870e1fba71298953744774f15a4d0e7513fcfae08570a` |
| `guest-assertion/A-bios/qmp.log` | `a8fa9ce063c9909f4854679be660e8ad4233c8888882d192be31c084f83103a8` |
| 部署配置构建 | `bb5129e7e0417a113ac4e2c63e66bae2c92f680854e3add4d4a7fb03698eae25` |
| A `deployment.iso` | `b8f3bbd056e5e1dcbdff944b4b3dd956c697bfb40fc3ad47f631c3873eaca50a` |
| A `medium.img` | `ddc0ecb5d44b79e43e65c4cbc7a4e907cf14bfee925868b1be4690be8941d2d4` |
| A `system.manifest` | `b0bce33387ebaaf46f0349200ea2df149d2b434a66bd51356704a779ffbf8f1b` |
| A-bios `serial.log` | `bc5e01f7d3115afefb2870e1fba71298953744774f15a4d0e7513fcfae08570a` |
| A-bios `kernel.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios `qmp.log` | `dd65f3f1456926985ff2080c0c9b9b2fb87f249aee6382b87531f83ac02680a0` |
| A-bios `results.json` | `f7a523d7d56b7c069d98993e912a01ec77b69b5066faacf2f403e559d121ebb4` |
| A-bios `screen.png` | `4560d8be05f2fe87be28b0aded577fbda655882e3c68dbdcbbf66be5d485b507` |
| A-uefi `serial.log` | `a1f527d659de420919fe4f2e95fc38339fc050c7f99c7959d09ad7ccc2c39b83` |
| A-uefi `kernel.log` | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi `qmp.log` | `948f6150ed19ca70001782f45eb8e590f1265a23c4e5af63283f1c66f2a61ac0` |
| A-uefi `results.json` | `b4b068c8aed505c1ef6bfdca718cbbe9c297319eca6572800c3e68516f68fb24` |
| A-uefi `screen.png` | `15e0fc0dc7770466374ff99122a559a18d990030c030dea4c38c38a99b80e3ea` |
| B `deployment.iso` | `bb1cc434ead520f5d09dfefb15f9eb82781a283e1862e4e6eb949e2351872e12` |
| B `medium.img` | `6b2e13434d512f3c72b97ed0bb6368e2f03bf486394cc7b8f69a16697e3b230b` |
| B `system.manifest` | `b0bce33387ebaaf46f0349200ea2df149d2b434a66bd51356704a779ffbf8f1b` |
| B-bios `serial.log` | `25ccfb7428aa35e575ecc7619432f368e78dcf97c2c5c6df595beac79f360121` |
| B-bios `kernel.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios `qmp.log` | `f955d5905a54c68fa9c7f8b6fe6d345e9a0715da42d8d3de8d72104c40b0329a` |
| B-bios `results.json` | `25c0738b3236aafba953f86ea919af46489a173628e3f710fbd03b54dd0f338c` |
| B-bios `screen.png` | `4560d8be05f2fe87be28b0aded577fbda655882e3c68dbdcbbf66be5d485b507` |
| B-uefi `serial.log` | `7bf85e795f439ca43681f6c401204eeb76c2152a512a36324db5e863463d19cb` |
| B-uefi `kernel.log` | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi `qmp.log` | `b380381d2d28245b82c45560ff319e01f9956ab13b75209c0a7fdc4497144a02` |
| B-uefi `results.json` | `5d4a9c7d72e64ba23927af50898539c9a21aee056a82c8fe486d64ff0e7c53aa` |
| B-uefi `screen.png` | `15e0fc0dc7770466374ff99122a559a18d990030c030dea4c38c38a99b80e3ea` |

发布树 `c1da2d680134f6f99274eaeb131d6b23df2f815b` 仅比受测树增加两条路线图私有接口登记；不修改可执行内容、不勾选里程碑。
