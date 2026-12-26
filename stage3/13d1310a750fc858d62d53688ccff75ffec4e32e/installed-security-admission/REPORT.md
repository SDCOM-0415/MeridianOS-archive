# 部署常驻授权、受保护终端与普通会话交接

2026-12-26 UTC；主仓 `13d1310a750fc858d62d53688ccff75ffec4e32e`，基线 `e8d0b636d827e375d0755ef35e693a0d40c04954`，独立整合与实际来宾的确切树 `d925ee7eb913ac0373e495cef178f3a83c3cf0bf`。

宿主分别复核常驻授权链、终端租约和普通会话交接。真实来宾只跑没有受信终端和凭据源的拒绝路径：没有发布首任务、没有启动服务、没有普通登录或用户态 Shell 执行。没有用宿主合成授权代替来宾来源。

## 独立构建与测试范围

Linux x86-64、Clang/LLD 19.1.7、Rust 1.85.1、GNU Make 4.4.1，固定版本 dev 和 SOURCE_DATE_EPOCH=1798050328。默认部署构建 556032 B，另执行宿主 check；启用 PROCESS_TASKS、SERVICE_TASKS、NATIVE_CONTEXT、NATIVE_GATE、EXT4_PROBE、NATIVE_SESSIONS、NATIVE_HANDLES、PTY_PAIRS、NATIVE_STREAMS、PROTECTED_CONSOLE 和 INSTALLED_AUTHORITY 后整合部署构建 662528 B。程序清单五 ELF 与前一次正式主仓逐字节相同。默认构建不含受保护终端拒绝入口，组合档出现该入口。此处不称默认 PE 也实跑来宾。

[启动授权独立宿主](authority/REPORT.md) · [受保护终端独立宿主](console/HOST.md) · [会话交接独立宿主](login/HOST.md)。各报告对应各自受测源码和宿主边界，不能累加为相同来宾结果。

## 双固件只读来宾

QEMU q35 单核 TCG，无 KVM、不联网。SeaBIOS、OVMF 分别启动两种人工 ROOT/HOME 布局；每次只接只读光盘及一个人工 GPT/ext4 只读普通文件盘。五个程序均从真实根卷读取并匹配本次构建摘要。受保护终端未登记时系统拒绝，不进入凭据验证、任何用户门或进程执行。介质前后相同，零写入与零刷盘。

| 布局 | 固件 | 光盘读字节 | 数据盘读字节 | 写请求 / 刷盘 |
| --- | --- | ---: | ---: | --- |
| A | bios | 690176 | 10405376 | 0 / 0 |
| A | uefi | 843776 | 10405376 | 0 / 0 |
| B | bios | 690176 | 15878144 | 0 / 0 |
| B | uefi | 843776 | 15878144 | 0 / 0 |

关键启动日志：

```text
INSTALLED: ROOT static ELF and build matched: init mountd deviced logind mrdsh
INSTALLED: storage queries checked: mounts and device; no process delivery
INSTALLED: protected console unavailable
INSTALLED: init not published; status=4
INSTALLED: no service grants; launch denied
INSTALLED: storage view only; no services; stopped
```

## 合流与原始记录摘要

授权早期补丁与终端构建规则的上下文不能直接叠加；以保持两档条件的独立增量重放后通过。早期组合先链接终端 v1，再按相同依赖重放要求真实设备与可信核验方同时存在的 v2；只对最终树制作双固件受测介质。

| 原始记录 | SHA-256 |
| --- | --- |
| A-bios serial.log | `c285663d3159ece98c06b801d50e3b5030d82fd36ac2b0d65b3d43aad632461b` |
| A-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios qmp.log | `df5cc5ae96f9fb7a6aa5cfb40a1a98f4c4aa94bb73096729347332f95ec11a89` |
| A-bios screen.png | `75c0b2b734b7f8d2fad40872623b0000bc4faf6fdeb0e1778965627eebcbd197` |
| A-bios results.json | `ae302d9aa0760592476b588f148712fb531f4e09e057f6f938a7b83cfd404edd` |
| A-uefi serial.log | `df588e06de7b28f0b24938f209ae03c06ff3b5baf0c3987a73cd22db9084ae7e` |
| A-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi qmp.log | `9a602b3568500b6b8a577f620d72b07932b7ea49032539792c684a9ff7c93e44` |
| A-uefi screen.png | `d58b55af1a263566eae9d54081e23f0faa388900d043154a4752667c3272c830` |
| A-uefi results.json | `f8453d2b6b0308581faee754e087791c18ccc6117f733c91413041c94abab599` |
| B-bios serial.log | `51adaa48c091af22156eb2a5ac2ac92480d86683dee37673c9337019de6dacaa` |
| B-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios qmp.log | `1d4682020119c26c168795e5b1f155fd5a956e6100b86e3718e135d7260f5167` |
| B-bios screen.png | `3703b12c746167b00b5637cd1800dca83e705a751cc890ed53e1288debc4d01f` |
| B-bios results.json | `27e3bc6ae660de5d24f184c4433fc64cd5dc6b32ff879e013ba0a7674bc10545` |
| B-uefi serial.log | `f1ce4c482aaf23127762582f875844bd22e55f44494e8e4728855ce696536cc9` |
| B-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi qmp.log | `c0800985e220b55e3ef6dc78b89fca856e4ead9e5a29cd15984cd761fcbec961` |
| B-uefi screen.png | `5446eaf82e7ad81e9078f177ed863f849da091d15b689d3b68344879eebda2f9` |
| B-uefi results.json | `796137a48e2e3677ed9288f933fda848cbad3558e6b7f4ff26c5dcfbabb8a325` |
| target.log | `4feb4f89a98a12dbc48412ae02ee2e2352e36857276fcf651da87b243fe85650` |
| security-integration-build.log | `a04cf71e6f385d0193e3cc8af1c5288f7117dce99e0ce0771ff4adda940479c8` |
| security-final-build.log | `5d225349b7cf5bad021d90eb3ddc00f00b683dc8f9f4a4fbf040c87f94166a72` |
| security-default-v2.pe | `11808531d366f46a6cf3f5eadd0bb53c052822b6ab32b21ebe558d87a10de487` |
| security-enabled-v2.pe | `aa92f588a06e7f1c0c40b54fd4cd61bed599a37e4a41e5e12ee6745ae66c3b8d` |
| security-fixture.log | `b3fd782880b8ba5d0d05921ec78d55f7877eec001acbf73b59266ca3038f8047` |
| security-iso.log | `191118df59af4dbbc9bc6a25b5ce71621834a3527ab1d219b462886cfdaa4f22` |
| security-preflight.json | `6e8d2a2e9839c6cc32ff8ea081ed6162003369a53bb746499106ac9abb9fd7ef` |
| security-preflight-verify.log | `6a2525819e7f9f53b8b8636496309bab0e6313df582db4c249e920a13047d37f` |
| security-qemu.log | `fe2037c609ecf66c48f16f7468c62c3ab2d2d68368300b518a80eee31953ed90` |
| security-qemu-verify.log | `6a2525819e7f9f53b8b8636496309bab0e6313df582db4c249e920a13047d37f` |
| A deployment.iso | `29ecd1450355ec685c441b713e118ef298ba8ac57cee5dc111574f7ceb789744` |
| A medium.img | `f6e1684d868786b8ced066ebe01dbf3019946576747440585470f5411e038ee5` |
| B deployment.iso | `fd06c03747497a71a4b3ba493b8a59634a2235d74b1da49809d65619391f6fcc` |
| B medium.img | `8dee72cc6fa4e059bfe72a74eb3e0eb6f7399b85bfa355a5363e3d7fb59b4aae` |
| installed-security-guard-smoke.py | `f339c01ab756291f0021fb992ec5657eb2cc41a5132f1804848f5f750c324bf3` |
| run-security-guard-window.sh | `217c9a10de19f5e43bb19782e272d1111c20f3ddc8241a9ade0f1bf2d1a4ca70` |

公开存档保留范围、关键日志和摘要，未附镜像、原始日志、宿主测试夹具或验证包。两张最终来宾画面私下交付。真实设备输入、部署启用及原生登录 broker 不在此验收，未勾路线图。
