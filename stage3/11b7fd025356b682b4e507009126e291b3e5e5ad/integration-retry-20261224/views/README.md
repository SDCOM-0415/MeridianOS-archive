# 3A 第三组合：只读 Live 资源、RAMFS 单页、系统语言和按需叶页表

2026-12-24，独立 Linux x86-64 容器。以下 SHA 按实际本地测试检出记录；如另行提交，可用 Git tree 核对源文件，但不把新 SHA 当成本次检出。结论仅限所列配置，不代表真机或路线图总项验收。

- 基线提交 334083267e2ce6eaa623a42b382d1725c016e603，tree 2b1c948e3b3e2ec549cea8f0eb23961b1124b9fb。
- 本次提交 be56a8e21c38ff5936a9cd722e566acfd088eec5，tree e1e30ad35f0a8034eda661f0ca67bd58dc013a69。
- 按原提交逐个 format-patch、am --3way：fbc73b3、db8986c、4002c25、506b062。资源前置 18b274c 与 7ecc85e 的树相同。db8986c、4002c25 的两处语言目录冲突按独立构建器/内核共享的 locale_catalog.h 移入条件行，lang 用法字符串在两端逐字等价。
- git diff --check、逐提交源差分核对及全树映射通过：283 项中 251 未动、24 与候选 blob 相同、8 组合文件（Makefile，bringup/design/roadmap，locale.c、locale_catalog.h、shell.c、shell_help.h）。不包括 6cce12c。
- 独立从源码计算 TIME_ZONES、RAMFS_WATCH_SHELL、RAMFS_PAGES、CONFIG_LANGUAGE 共 16 组资源数据：171–182 条、37,978–39,078 B，无缺字/重复英文键。默认和只开通知的清单分别逐字节匹配原有真实数据。这里只是源级核对，不是 16 次镜像构建。
- 固定脚本 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，11 文件离线哈希校验；BIOS 原上限 (2048−33)×512=1,031,680 B，展开上限 32 MiB。clang 19.1.7、rustc 1.85.1、NASM 2.16.03、GNU Make 4.4.1。
- 默认构建对照 wave2：模块标志逐字节相同；80 个链接前 COFF 的机器码仅 paging.c 和 ramfs.rs 不同，分别与原候选机器码完全相同。普通和 Live 的最终 .text 各增加 336 B，七项原始 SHA 均不同，故不复用旧客机验收。

- Make 门控：make -n -j1 VERSION=dev 选项 live-resources；9 组非法值/缺依赖（系统语言、RAMFS 单页、Live 资源、文件通知、时区）均在编译前以 2 拒绝，符合预期。完整日志 SHA-256 f7d4f6f2728be809e2b91269b991ccfa293ad73bc6c01f9e46948c9ce49d496d。

## 默认（default），2026-12-24T09:45:55Z 至 2026-12-24T09:48:57Z

`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb`，退出码 0。完整构建日志 SHA-256：`f5821cf9105f4cee94590de9d9cf2e74371ba8eddda1f8d20f17dee9ea1a2bc3`。

5 个宿主程序、Python 23 项、ISO 和 USB 构建通过。普通 477,184 B，Live 1,019,392 B，余 12,288 B。
只读核对 El Torito、USB、双 FAT 与内含 EFI 字节通过；检查日志 SHA-256：`06a83eb30383a9d3a8fad92eceed939c81ade72fbc2ed86875a142d8e554f839`。

```text
13dfe65dd60820cb829355b76cb48dfe50f4df39dde9d459aa77a35203d9607c  build/esp/EFI/BOOT/BOOTX64.EFI
13bec9248041218cf709585aaf85609e1d8a4f73f18a15fd8c6c3c5ea61094c7  build/live/BOOTX64.EFI
cc83e5126136ec532e43ef334efc8ed2580cefecb1a88575e9caa5a57df9c524  build/kernel.pdb
c70eb7e07804e309f433667c58dea0345d0d98c209364df8031a0dc4e140cb33  build/live/kernel.pdb
78104644a0f20180f34c87a05db79febed180bbbd03ab498b9cfc3d34620ae7f  build/meridian-bios.img
e14194bc7451af3c1f2220cd1cd9959dd6193553d0fe9e7cee8c9a94a6707ebe  build/MeridianOS-x86_64.iso
a043d2004bb094e2016869fce201fb9fda8e1102b392344d3f449c4c4b4feccd  build/MeridianOS-x86_64-usb.img
```

## 资源 + 单页 + 系统语言（超限）（enabled），2026-12-24T09:49:59Z 至 2026-12-24T09:51:54Z

`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 RAMFS_PAGES=1 CONFIG_LANGUAGE=1 all check iso usb`，退出码 2。完整构建日志 SHA-256：`0d4915d2aa52ea010dba4ca7206104a3089a81dadb50faa8dfee05468fa2f133`。
构建未通过。
宿主 5 个程序及 Python 23 项通过；普通 PE 482,304 B，Live 1,032,192 B，超出 512 B。38,155 B 资源清单及三份 include 独立复核通过，旧清单拒绝；ISO、USB 均未生成，未运行该组合客机。
资源 SHA-256 a52da42a0926c911f939991964ac811d4f98c5e6b669968bd68c88c53e85b40a；检查日志 SHA-256 1967f6a062b797f369f9218c9f722dfddd5b931900059e1b2ca69720378b897b。

```text
bios_image.py: error: PE exceeds the BIOS payload limit (1031680 bytes)
make: *** [Makefile:1126: build/live/bios-kernel.inc] Error 2
```

## 资源 + 系统语言（small），2026-12-24T09:52:07Z 至 2026-12-24T09:53:09Z

`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 CONFIG_LANGUAGE=1 all check iso usb`，退出码 0。完整构建日志 SHA-256：`8a37ab27ed6b6a0741ad5d565f65216ab57cd8fb6324728538c47cabfea8eed7`。

5 个宿主程序、Python 23 项、ISO 和 USB 构建通过。普通 477,696 B，Live 1,022,464 B，余 9,216 B。
只读核对 El Torito、USB、双 FAT 与内含 EFI 字节通过；检查日志 SHA-256：`2a9c5d7c923b748ecfc7e20f3e770695ae56863ece5c0ed7f333b01d522fcf04`。
RSC 与独立源计算和重生成的三个 include 相同，旧默认和通知版两份清单均被拒绝。

```text
79eef50582e68ba71cc282185fbff57545647cdc2b788817c2f80d1670b88340  build/esp/EFI/BOOT/BOOTX64.EFI
ffa26e1a7e125f0b3ea0ab03fc2e1873aad97f8e59d5dc9dad8ceda8750aa8d8  build/live/BOOTX64.EFI
0d22a021491a162f4576edaa5b3836634558d99a4bc8ab3a7eea6517ff78a76e  build/kernel.pdb
16b4f4754df2ace1511be7afb1ca231873900976b8c262b201b2ac45e9cdd9f5  build/live/kernel.pdb
5f5e7f0994f39b5172073f2ba8aa64961e1739d522f231d7690a5c8a9a1e108f  build/meridian-bios.img
a96b6635df840f77998449aa96664f3d7e869c5c2f9c9d21cf82e66cf403b0ed  build/MeridianOS-x86_64.iso
694ddb5bf8c3840ccad3da6311f2f56c5e294f5ae41548bc8446093a6df9fe8f  build/MeridianOS-x86_64-usb.img
04d2beca057c56e5acd9e50a7c8c43538c4ab43c07c0b94b2217daa8e646c2e4  build/live-resources/MERIDIAN.RSC
```

## 资源 + 单页（pages），2026-12-24T09:57:57Z 至 2026-12-24T10:01:17Z

`nice -n19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 LIVE_RESOURCES=1 RAMFS_PAGES=1 all check iso usb`，退出码 0。完整构建日志 SHA-256：`ad70f776c41effa2b9ace6dfdbf125f3730d37224cc20c8285390d0cb28cba65`。

5 个宿主程序、Python 23 项、ISO 和 USB 构建通过。普通 481,280 B，Live 1,029,632 B，余 2,048 B。
只读核对 El Torito、USB、双 FAT 与内含 EFI 字节通过；检查日志 SHA-256：`87d6cb64191e48af6a34546c06a397fb3fde675dc92880cb83e2cee73c4575a2`。
RSC 与独立源计算和重生成的三个 include 相同，旧默认和通知版两份清单均被拒绝。

```text
6c8cb5516898c0d8505c1107b3bd0ed199dc9b447df1f40f8080ddd2d1e56d5c  build/esp/EFI/BOOT/BOOTX64.EFI
e928f55128cb0bc384faba50c0680d07c5ac4d3de5a36861dec1672fc28854fd  build/live/BOOTX64.EFI
67ef169e92de50ec7f6d64d8cfbac327bc7874a13fad1a536c1395d8af8447ad  build/kernel.pdb
2a58401645b73ac3bdc9bca2ce14f3a7fb0018cca567112d5977a914ebc72209  build/live/kernel.pdb
98ca16d9a7e5cdaa5af161eb9e239f6da07e880381f3165796c19a5714e22b59  build/meridian-bios.img
771944f756ab479ace7f702c7d591540f22a3e6b17261be3ef0fe769e99ee270  build/MeridianOS-x86_64.iso
b63941a3d0a9306ba535ba8a8f143ba360f96635365007487b18fb33ed5c4ada  build/MeridianOS-x86_64-usb.img
41e0272f7c135e66db02417cdac4fa2881eb7bfacf84fa97218e0ac24852a606  build/live-resources/MERIDIAN.RSC
```

## QEMU 双固件验证（TCG，非真机）

Q35、TCG、单核、256 MiB、关闭网络和 KVM，逐例独占。普通使用固定 qemu.py --build build --firmware bios/uefi smoke；Live 使用独立 live.py 输出目录 bios/uefi build 选项 iso/usb，原版媒体只读、临时测试盘。屏幕取自 QMP；本批不另上传图片。

- default-t1 / bios-iso / 2026-12-24T09:55:32.591895+00:00：PASS checks=26 bytes/file=1024 free KiB=255884/255884 zero write/flush, read delta=0；完整运行日志 SHA-256 617edcac117b80b86b5dcfa97fbd717a776df55dfe7830ad58728f363f1bd928
- default-t1 / bios-smoke / 2026-12-24T09:53:43.964958+00:00：PASS cold boot/reset; exact scanout, PS/2, #UD and disposable virtio restore；完整运行日志 SHA-256 e734871ed795df29d5247e957677b35f6c522f73fdd4cc987d94876913b58931
- default-t1 / bios-usb / 2026-12-24T09:55:57.185793+00:00：PASS checks=26 bytes/file=1024 free KiB=255872/255872 zero write/flush, read delta=0；完整运行日志 SHA-256 1507e7154cf92b6e140cca737294d5d6754ed80182736ea03063c698ea11164a
- default-t1 / uefi-iso / 2026-12-24T09:55:37.980764+00:00：PASS checks=26 bytes/file=1024 free KiB=207664/207664 zero write/flush, read delta=0；完整运行日志 SHA-256 b4bb7be722e144a61dd9016b5837faee63f605c18a1f58a161cb08367b4cc9b4
- default-t1 / uefi-smoke / 2026-12-24T09:54:01.143328+00:00：PASS cold boot/reset; exact scanout, PS/2, #UD and disposable virtio restore；完整运行日志 SHA-256 79b27582c00d663870baab7554bbc986328f2548311f30f0bf5ba8245a6ee507
- default-t1 / uefi-usb / 2026-12-24T09:56:05.657349+00:00：PASS checks=26 bytes/file=1024 free KiB=208868/208868 zero write/flush, read delta=0；完整运行日志 SHA-256 bb43e77cc659f31e3775b43349d53971c1d910b757ade9d8129d2c5dc0c79326
- pages-t1 / bios-iso / 2026-12-24T10:03:00.679112+00:00：FAIL: RuntimeError；完整运行日志 SHA-256 fdc55617cb4d287e33a14a61b7e6a976ce0b48a2969d81c040d6d937e6e3b72f
- pages-t1 / uefi-iso / 2026-12-24T10:05:38.237199+00:00：PASS checks=69 bytes/file=4096 free KiB=207624/207624 zero write/flush, read delta=0; RSC v1: media copy verified; font+locale bytes=38014, RSC v1: glyphs=media, RSC v1: messages=media；完整运行日志 SHA-256 5bbead67e8bfb850d5b78f755f006740033f5933c905b70b8be87103af6c08e6
- pages-t2 / bios-iso / 2026-12-24T10:07:00.968759+00:00：PASS checks=69 bytes/file=4096 free KiB=255864/255864 zero write/flush, read delta=0; RSC v1: media copy verified; font+locale bytes=38014, RSC v1: glyphs=media, RSC v1: messages=media；完整运行日志 SHA-256 f78959faf0373b332be084200f4c0e562c91810175fd6e04dc2638f6a5b0024e
- small-t1 / bios-iso / 2026-12-24T09:56:43.544755+00:00：PASS checks=26 bytes/file=1024 free KiB=255836/255836 zero write/flush, read delta=0; RSC v1: media copy verified; font+locale bytes=38119, RSC v1: glyphs=media, RSC v1: messages=media；完整运行日志 SHA-256 7e5b09814cc886239053e99504a58abe75225f04ab7f34a1ea4081c3ca4f2194
- small-t1 / uefi-iso / 2026-12-24T09:56:52.391434+00:00：PASS checks=26 bytes/file=1024 free KiB=207596/207596 zero write/flush, read delta=0; RSC v1: media copy verified; font+locale bytes=38119, RSC v1: glyphs=media, RSC v1: messages=media；完整运行日志 SHA-256 7c605d8ff14fa336dabd87662b1c9e8cc768d16b10f926dd2497dcb91a14829d

### 首次 BIOS 4 KiB 读回超时

第一轮 pages-t1 的 SeaBIOS 在 cat /full 处超过外部 40 秒等待。退出前留存的串口已有完整提示符，沿用原匹配式读回恰为 4,096 B、逐字节与输入一致；未走到副本和最终计数，仍按失败保留。其串口 SHA-256 4917554c90e0ffb2a19ddaca01a02176cf4ab82bb369bd4955dd82e635304aaf；复核日志 SHA-256 992314d57b24726adab866a77f4588d6a35d6519d781f99965195b70d660f86d。UEFI 首轮通过，不重跑。只为同一 ISO 的 SeaBIOS 重试把外部 cat /full 和 cat /copy 等待从 40 秒增至 180 秒，断言、输入、测试工具缓存和七件产物均未改。

### RAMFS 单页串口复核

每种固件以 32 条 127 B 文本和换行写满一页；再追加 1 B 被拒绝。VT1 的原文件和 VT2 的副本分别与 4,096 B 输入逐字节一致；固定追加接口仍拒绝超 1,024 B，写短后清理两个临时 RAMFS 文件，槽和实页归还。原始检查日志 SHA-256 0fae517e19624bc96fcf7188cdd0065967d06eba6c409c2fd6fe10529427c3c6。

- 4096-byte test payload SHA-256 50ae1c4e2fe0e097f9569fc77e0b611cf867616ae460c9cd4e71476fe3752b4c
- PASS bios 4 KiB + copied 4 KiB exact, +1 and fixed append refused; bytes/file=4096; slots [0, 1, 2, 0] free KiB [255864, 255860, 255856, 255864] media both tables
- PASS uefi 4 KiB + copied 4 KiB exact, +1 and fixed append refused; bytes/file=4096; slots [0, 1, 2, 0] free KiB [207624, 207620, 207616, 207624] media both tables

## 屏幕及原始记录核对

- default + small：6 个真实 Live 屏幕各 14 行，按相同源码中、英文字形独立重算；469,440 个像素逐字节相等。原日志 SHA-256 1feef879dcdbe492212cad7f9ac0de771f2f55ab3a10d0b28fc776c1c9021bc1。
- pages：2 个真实 Live 屏幕各 14 行，按相同源码中、英文字形独立重算；153,600 个像素逐字节相等。原日志 SHA-256 1faa6e4fe729ff0cec6e24d810b4503cf019053b6039eb0fcaa9bb60a38b6b0e。
- 临时人工抽查第一次以宽泛通配符查文件时匹配到另一组 cwd-vt1，不是客机显示差异。按确切的 vt1/vt2 及 restored 文件名复核，两固件四对 PNG 逐字节相同；固定 smoke 内的像素校验首次即通过。

- default-t1-raw.sha256：32 份串口、内核、QMP 等完整日志的逐件 SHA-256 索引；索引 SHA-256 b521227cdf67e8835e6d5e04b9585365a728720c7c640e5035760d480efdd51a。
- pages-final-raw.sha256：15 份串口、内核、QMP 等完整日志的逐件 SHA-256 索引；索引 SHA-256 24bc89f6a2e38c69c6b616d2a6fb637116453ac74c62acb0130c9ab4f9ab3f49。
- small-t1-raw.sha256：10 份串口、内核、QMP 等完整日志的逐件 SHA-256 索引；索引 SHA-256 033bc243009fcda532eff4c0054a813f0216946a11ba2db8e83201fb94938274。

## 源级核对日志摘要

独立核对：以 python3 -B 运行临时的 audit-source.py、audit-manifest.py、object-deltas.py、compare.py、media-check.py 配置名、guest-check.py 组名 介质列表、match-frames.py 组名；单页按固件取原始 UEFI 和重跑 BIOS，用 guest-check-final.py、guest-pages-final-proof.py 和 match-final-frames.py 核对。

- audit-source.log 84c79e8cbee9166135af9b812bd48db056b985256425896a731cbcb347252e61
- audit-manifest.log 78d86cca021ab20bd7259fa87a69b3defd31ebc54f71b3ab07d29bd4468a6512
- object-deltas.log d675cfe4450b7922ae74ec574d85eca1a81f073975b60ee4e954c022cb02c027
- default-compare-partial.log c66590c6f2fe0a40c462fa19fc421577b7164dc6013c12e989bb2110ca649a37

只记录以上实际组合。未新增系统磁盘写入、程序执行或授权路径，未扩容、未裁剪默认功能，不涉及 3B。
