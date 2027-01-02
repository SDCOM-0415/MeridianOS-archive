# 根卷首读：单块复核与逐位 GPT CRC 的组合对照

- 日期：2027-01-03（UTC+08）；主仓基线 `a32c85144baa0c6b285c6badb45f4078dcd62154`。实验未更改 main。
- 独占 QEMU q35/TCG、1 vCPU、离线，独立 SeaBIOS/OVMF 每档每固件 3 次冷启动，四档共 24 次。同样的固定程序、同样的只读 ROOT A 合成账户与输入；每档重新封存且每次启动使用新的一次性独立开发档材料。不是历史 ISO、不是旧盘。
- 运行 `make VERSION=dev INSTALLED_DEV_VALIDATION=1 INSTALLED_MOUNT_TRACE=1 … installed-root-programs`，确认相关对象重新编译。用同构建 `manifest/pack/check-system/seal/verify-system`，普通 GPT/ESP/Legacy 回读匹配、`e2fsck -fn` 通过后，按 [run.py](run.py) 交替冷启动。四档全部保留现有 Virtio 暂存拷贝、现有 READ 原截止、授权检查与诊断。
- `single` 只把 ext4 封存复核的连续读取上限从 8 块改为 1 块（每块 4 KiB），并非单扇区驱动。 `bit` 只恢复存储代理使用的 IEEE GPT CRC-32 逐位计算，不改变 ext4 CRC32c。 `combined` 同时应用两处 [私有补丁](combined.patch)。未注入延迟，也未修改原批准机制。
- 首读四段依次为入队到第一轮检查、第一轮检查到介质样本头、样本头到第二轮检查、其后到首读返回。求和不含 BIND 和 READY；整机 QMP 读/flush 不归因到首读。READY 不是普通登录或 HOME 验收。

## 首读及就绪对照

| 固件 | 档位 | 重复 | 首读耗时 / 分类 | 三服务已就绪 | init 退出码 |
| --- | --- | --- | --- | --- | --- |
| bios | control | 1 | 9 拍（0 / 8 / 0 / 1） | 是 | 未见 |
| bios | control | 2 | 25 拍（1 / 23 / 0 / 1） | 是 | 未见 |
| bios | control | 3 | 13 拍（1 / 11 / 0 / 1） | 是 | 未见 |
| bios | single | 1 | 31 拍（0 / 29 / 0 / 2） | 是 | 未见 |
| bios | single | 2 | 18 拍（0 / 17 / 0 / 1） | 是 | 未见 |
| bios | single | 3 | 13 拍（0 / 13 / 0 / 0） | 是 | 未见 |
| bios | bit | 1 | 8 拍（0 / 7 / 0 / 1） | 是 | 未见 |
| bios | bit | 2 | 10 拍（0 / 9 / 0 / 1） | 是 | 未见 |
| bios | bit | 3 | 8 拍（0 / 7 / 0 / 1） | 是 | 未见 |
| bios | combined | 1 | 21 拍（1 / 19 / 0 / 1） | 是 | 未见 |
| bios | combined | 2 | 12 拍（1 / 11 / 0 / 0） | 是 | 未见 |
| bios | combined | 3 | 15 拍（1 / 13 / 0 / 1） | 是 | 未见 |
| uefi | control | 1 | 12 拍（1 / 10 / 0 / 1） | 是 | 未见 |
| uefi | control | 2 | 9 拍（0 / 8 / 0 / 1） | 是 | 未见 |
| uefi | control | 3 | 9 拍（0 / 8 / 0 / 1） | 是 | 未见 |
| uefi | single | 1 | 15 拍（0 / 14 / 0 / 1） | 是 | 未见 |
| uefi | single | 2 | 13 拍（0 / 13 / 0 / 0） | 是 | 未见 |
| uefi | single | 3 | 13 拍（0 / 12 / 0 / 1） | 是 | 未见 |
| uefi | bit | 1 | 10 拍（1 / 8 / 0 / 1） | 是 | 未见 |
| uefi | bit | 2 | 9 拍（0 / 8 / 0 / 1） | 是 | 未见 |
| uefi | bit | 3 | 11 拍（1 / 9 / 0 / 1） | 是 | 未见 |
| uefi | combined | 1 | 无完整首读时钟 | 否 | 未见 |
| uefi | combined | 2 | 13 拍（0 / 12 / 0 / 1） | 是 | 未见 |
| uefi | combined | 3 | 13 拍（1 / 11 / 0 / 1） | 是 | 未见 |

## 分布（拍）

| 固件 | 现版 | 单块 | 逐位 CRC | 两项组合 |
| --- | --- | --- | --- | --- |
| bios | 9–25（中位 13，3/3 有效） | 13–31（中位 18，3/3 有效） | 8–10（中位 8，3/3 有效） | 12–21（中位 15，3/3 有效） |
| uefi | 9–12（中位 9，3/3 有效） | 13–15（中位 13，3/3 有效） | 9–11（中位 10，3/3 有效） | 13–13（中位 13，2/3 有效） |

- bios 同轮组合−现版：12, -13, 2 拍；两项组合差额减去两个单项差额：-9, 9, 7 拍。小样本不作统计显著性推断。

未分类的一轮：

- 组合档 OVMF 第 1 次：在约 11 秒观测内，串口停在 init 已调度，既无首读返回计时，也无三服务 READY、init 明确退出或首读超时行。QMP 查询正常、只读盘哈希不变。此轮不可归类为历史首读超时。

24 次中 23 次首读按期且三服务就绪。有效组合档首读 12–21 拍；延长复测另一次为 30 拍。均未出现已确认的旧式长采样与超时组合。正式登录与 HOME 读回仍未验。

## 额外延长复测

下列复测把最长观测窗扩到约 35 秒，独立重开虚拟机并换用新的一次性开发准入材料，不纳入每档三次的时延比较。两次都按期进入服务就绪，未复现那次未分类状态。
- control/uefi：首读 8 拍，三服务就绪。
- combined/uefi：首读 30 拍，三服务就绪。

历史 75–99 拍来自[旧 Legacy 的已测片段](https://github.com/SDCOM-0415/MeridianOS-archive/blob/924086caac14d650dc4a037efbe57f6e7e4ac754/stage3/ea20b2188cb8bc793cb8447d9075864759831905/login-runtime-preview/ULTRA-LEGACY-INPUT-GATE.md)，指采样窗而非整个首次 READ，也不是纯物理读盘时长。本轮对照未还原其原盘、介质或完整构建。

## 日志指纹与截图

| 档位 / 轮 | 完整串口 SHA-256 | 完整 QMP SHA-256 | 完整运行摘要 SHA-256 |
| --- | --- | --- | --- |
| control/bios-1 | `eab2e1461a3cc93560a1e66987ad41c7e52051aa5e44f0f384394f37dd53ed43` | `b3693b9ffce31cafd319157897537fbbb15f9f8b8003807d146cc7bddafe7590` | `8593bea2f23e0b879d212ea7940fb7342ac80a4ece84e5fe994ad9b52e04c1a4` |
| control/bios-2 | `73df6b04eec2ef50711e9803e0d25305197b3acb112e08c361cf5ee1529fc404` | `17b5c3200f7748c7845adb30e4a88768ffb68d00d12fb19fb7aca50d603b4446` | `f86342a0dbea2fafe2a53f82ba2e7dd90bfc8fffb2f3a6297ef158474b3af9e5` |
| control/bios-3 | `eef1030140c6d5ddeb3997b4721f5a8b3d922b5190eaac07d962772d65000dca` | `c5c502118f58073704aecd054f150b75f2d79beac243384da1a0c52688876617` | `8ffc76c67138839466843088ff0a36064833b54cf19b41289a5c38de074e1dfa` |
| single/bios-1 | `06f08a53e753c9f1fbcfa1fc08ff434b84ae70dacd3501bb68e27287428d618e` | `74c555321a8ebf42183d5b1f4fabc7bacfc31ff3250d2f398db90c90d0324dbb` | `f56ce27a05fe4d606d9b060ba20194aa3ffebdb9e242595f70dd009662751cef` |
| single/bios-2 | `7d313fc12c9c212c64a3fe1fea5446918f71293893cebc73b3cd2103fffb23c9` | `718567301b04f3724499491cc7eed7fdd3a54ee0fc673a008238cab0e3185a35` | `61a99438608cd867543ff0c4f3faac83e4f23c9af52144facf156d2d6d94655d` |
| single/bios-3 | `dba5707213e6faa27d1ddf4ac3df53056611a2a313a8d74fcc371bc7fefdc61c` | `4deb8b9dd5aa750766fde186a752de985de8f898397c7b14261c86a7a865fb1e` | `327e328ec8d3fadd80786f4a647c5bd1b812b6a19a4c5322457eef2f57d62142` |
| bit/bios-1 | `ee4cb1e7db10c3a0e694cc2a52d5ba94de67960b02bdde2224908588b8defe67` | `c7c3956bbc557ca71e17e88bf35611b57d5dcd3d4e4862c8a3a2db6c5bcde668` | `3cdb1abeb2bcfbe0a91a081b803289d1aeaa208fe5c1e484f40a3271af3ae2b3` |
| bit/bios-2 | `b4a64fcc84c82ab129e661228edae4b98528a989512093af001da6bdc83691c4` | `449b17da8d640d22ff32e167e3d8f34edb8921c64df41c78de035798dde4b491` | `1c3ee1f768ca1be3eadea9cc62e85e92bef904258eb2d2b521b6e5bf79304d92` |
| bit/bios-3 | `ee4cb1e7db10c3a0e694cc2a52d5ba94de67960b02bdde2224908588b8defe67` | `bad59d839093d55d526ec94c1bafacadf0298b39d0b129252fc7adb5498ee443` | `3cdb1abeb2bcfbe0a91a081b803289d1aeaa208fe5c1e484f40a3271af3ae2b3` |
| combined/bios-1 | `f30b173f3e8f1c9993f1adea749e9c7a686c6064b98b56fbc44df846979149dc` | `7989dd2a813f43784588917b0c1258e6c18fdec9aa4544ded72f857ba857a7dd` | `cc9a3a5bc9ffd320a2bf54b41d0218f59f36fcbb1398163557609488967e8e8b` |
| combined/bios-2 | `311c0c49d18462417a4ceb6e5ed4442a0bdad639e5a7cbe7085eeef6d73a5ae5` | `3220a395d07830f08b51fe78d39ce3732453343087eda067fac433bd09ced560` | `5da328f27b83891ee693d7746e079bdffde13cf76cf970c88accbb1090a5c33d` |
| combined/bios-3 | `440582cc1c35e1c2b5403a855225cb22d24dc512a1feb490db6cdb777b1d5179` | `b1e8be0f6d5a659aa4c5d479a1a501821e29d9a5eb2f67dfd3db6cd310d9979a` | `3eb988c7ba5abfbc0aa65eccc3235aaaeb64e21161bd311503109f06b4742a01` |
| control/uefi-1 | `778772ef716de156ae8a03b05aa7a859a6b181e0e3e063ffde7e809de2771706` | `f4063546f3ae33579ba35a584404a00992e638e4c74c481347f6353c34874f56` | `136ede74d21e421dc7553073cfeaa7656ca8f56a1b9870bc3fce145862ea45fa` |
| control/uefi-2 | `78799b11afad02dbc71c6961b3c5e2e84351c578d9991c8d09b2471e6dfe80ae` | `ec0593cb37532ffec7e28b96251cff6235359bbaa0d89b91d81f4149975b3048` | `25fbb1d25b16fdeee154b363e743d02d775434bc64a6990ef2c40a3218da8dc1` |
| control/uefi-3 | `78799b11afad02dbc71c6961b3c5e2e84351c578d9991c8d09b2471e6dfe80ae` | `e02a2beaf7a18b4ea3a7737f3e16f99dfc3b5ba7c3de9767abc2f5583f5840e1` | `aed270eb215d0da76c8ebcda267e9cde291df0fcca58e6ecddff5de2f0445c86` |
| single/uefi-1 | `4bd7595b1427f7505973f4d98ddafdd78657e27ae7c9861062554e758cc51352` | `d9f47d20c9f0399ba6da6b13cb107ce521f5409973e11de2442b8c0a27562754` | `e3aab53ab2d170d2e21f0fada8d858a4e91b1de0b1bd103dc02ccfc3c1b65623` |
| single/uefi-2 | `b4f60746b819cbf1825ea816fddc5cf2a8144257ef36ed8f0334ab569feab9a4` | `a72b02154287daae9f5dfdd2bb74d2da87a1afdbee523beb3b90d71612cc5e59` | `3a61724e2321348ada40e092b723965111fda8a8c9aa42fb84933081c5af7545` |
| single/uefi-3 | `6efb2d5f5eeb3782f6e75dc6e8b1e3ec57e03ad9655a943b72ef5e2b0a261dd6` | `946a6af98fdeaf5944090b4dfa118ae40ff187bf1e6576f2295d63cc19965892` | `ba4d13fecaab513855902d45dec16053c631311acbdf31514ae5e2d0f70f0f65` |
| bit/uefi-1 | `c5c1cf95dbfc7af6934408f66f6c2324b95f429ecb57f478467da7ed1b549290` | `26c8b288c02a23c58af6031eded55ee09fa04d1d503dd13dd83ffccfe66460a7` | `492e5a90ffd647294d341230063580e19fa3d2f4e6e0b3544b91ed1804bbeff0` |
| bit/uefi-2 | `78799b11afad02dbc71c6961b3c5e2e84351c578d9991c8d09b2471e6dfe80ae` | `527608a9605b5bc691202f0c668452bc8188d9d6fc90726417e2d362ccce57e9` | `e6fdcf42f2faa913fc18e0a51ca43e4f4da1db86b3c2474ea1322fae98348a53` |
| bit/uefi-3 | `6432f89bae50e1080cf17ff67f6e60c2151666c3b8cf03349e1e8c481577bf61` | `04767f43472cdd954c0c430e6208d547fc8bc671c5ce1bc35b5ccbdf15e050d8` | `56982989bb1eafb99a5cd3964d1a12da4d67e9a2075ea73bba2e207ceb8e62e3` |
| combined/uefi-1 | `2ea12cd65a9a10c96de37f64d5652f02d50d4ac7bf76848b1b961551d5dee8e6` | `b0bdc52b86f52f351e9cf40ab4e69c66498b2dceaeeee50dba8c34ad170c59cc` | `a8942a39ad3f20c1db25c711e4813e2540810a46d3f9c34ba6a73ccb7f4780f7` |
| combined/uefi-2 | `6efb2d5f5eeb3782f6e75dc6e8b1e3ec57e03ad9655a943b72ef5e2b0a261dd6` | `99a403e91839c9cd8a1e50c803ddab74750aa4a8f7b56d4fb0fc555f952a2e79` | `6945379b7425314131a6117a5b093a92993834c7c4e7db6cb84ebe30b1cd3a85` |
| combined/uefi-3 | `5ed211580619da6f283145f34f67452b2805d5237c83161b3e0a109fc2cd9568` | `c5963859ad946c374e583772c35717d389ebb3d840aab08fe98182eae86d54a7` | `dbfdaedb09f5171b07eb895da5828815e0cddd99eb8863a95e4371947bb367fa` |
| confirm/control/uefi | `4498bac1507398f203d1ee07e52296b67974cffce363138fce45cf7a3af63af4` | `2ba327917f43501999135726f59be2279fb8ab944e7e8ac45878ef554c154168` | `28c02730e2053054589a9faf9f15c5f796e49da5bd2fe6841da70e8f84743541` |
| confirm/combined/uefi | `6c6778896ed4127de26ebaf5ff8a156eb4ac4373c486c5aead9dbec03a89a404` | `0e405c089bdc1c93bb94b18d5f1cceda08f33c17484609b02bf28184c0dd690e` | `86636edbba4c69a925d3b7a95cb2024f796100ce40838a5f3e0133820bf02fd0` |


| 档位 | 原 PE SHA-256 | 封存 PE SHA-256 | 测试盘 SHA-256 |
| --- | --- | --- | --- |
| control | `b4761801fdf19ff918376d627e35d4bfc8970deb5ce229afd95392f79cf6bb78` | `9797705400aa900e91d4c9f630ef0533ee40bab6248167e383a57d651346985d` | `86048641154b55cc51cff3b55137ceb9ce4291a2925156ee7f8f857dfa7364d9` |
| single | `2fa1e3ce0cb73db8050d6a52dc09aa1496d9c8de86b0eba0fa9b3cc310f277b1` | `1ce55780fd292d44498276f44f6a92cdaf24e080876897ea73201c2a8f467c09` | `6eac5d7c62c61470782509965de9f79ba8d71ae37887c87d192da8e3b484ad9f` |
| bit | `0dfb87e516f726e79e89e536096f98fa58a4a86e785491b03e6ea8e89622f19b` | `d14fca9c01cf6e3e9ad9858f403ff571a32a1d163278df6f80c88f1e1165ee6b` | `5226e785ca06cf6c26ecffae5b4aae2bb11b0593a3175cf9257782e67341871d` |
| combined | `e93ff42d968aab4a456e431a7faa86fd6c5710ed10d43699ca50ce49855c2a08` | `8cac24250466f92915964857c73cefd572c687f5e10ec1dbfc73fea73da09d23` | `15d9bc1d075e11abe8834b85786557ecf3dc9ca472709a1a8d5e6fb87028d183` |

[关键段](excerpts.log)。两张 PNG 是组合档第 1 次的实际固件画面；要区分 BIOS 成功与 OVMF 未分类，须以串口为准，不能用截图代替。
