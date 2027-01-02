# 根卷首次读取：双固件的原截止边界分类

日期：2027-01-03（UTC+08）。源码基线 `70c0b902c7e2de9f50f28670c4560e816f5b2f97`。隔离云容器独占 QEMU q35/TCG、1 vCPU、SeaBIOS 与 OVMF，各自冷启动，只挂 128 MiB 合成只读 GPT / ROOT A。三个档使用同一批固定用户程序和相同的合成账户记录；每个精确封存 PE 使用自己的授权输入，每次开机一次。未使用用户凭据、真实盘、生产保管方或 ISO。

运行 `make VERSION=dev INSTALLED_DEV_VALIDATION=1 INSTALLED_MOUNT_TRACE=1 … installed-root-programs`；只在独立工作副本应用 [private-instrument.patch](private-instrument.patch)，分别不传 `MRD_LOCAL_DELAY` 或设置为 `before` / `after`。在已受理的第一条 184 B mountd READ 中，永久控制台分别在实际介质采样前（进入窗口后）或采样返回后（已关闭通知窗口、尚未重取保护）等到原有截止时钟。等待不改变期限、请求、采样过程、答复、授权或内容，不共同计入设备本身延迟。使用严格同版工具生成、封存并回读合成盘，通过 `e2fsck -fn`。每次 QEMU 运行见 [run.py](run.py)，原盘前后哈希相同；仅记录完整日志的 SHA-256 和下方关键段。

## 有效对照

| 档位 | 固件与重复 | 首读结果 / 样本时钟分类 |
| --- | --- | --- |
| control | bios-1 | 按期返回，8 拍；三服务就绪 |
| control | bios-2 | 按期返回，12 拍；三服务就绪 |
| control | uefi-1 | 按期返回，8 拍；三服务就绪 |
| control | uefi-2 | 按期返回，15 拍；三服务就绪 |
| before-effective | bios-1 | `7 1 2`；第二次 pending 超时，init 退出码 17 |
| before-effective | bios-2 | `7 1 2`；第二次 pending 超时，init 退出码 17 |
| before-effective | uefi-1 | `7 1 2`；第二次 pending 超时，init 退出码 17 |
| before-effective | uefi-2 | `7 1 2`；第二次 pending 超时，init 退出码 17 |
| after-effective | bios-1 | `2 6 1`；第二次 pending 超时，init 退出码 17 |
| after-effective | bios-2 | `2 6 1`；第二次 pending 超时，init 退出码 17 |
| after-effective | uefi-1 | `3 6 1`；第二次 pending 超时，init 退出码 17 |
| after-effective | uefi-2 | `3 6 1`；第二次 pending 超时，init 退出码 17 |

两种延迟都走了真实 READ 的第二次 pending 超时分支；采样前延迟使样本头已到期，采样后延迟使样本头仍早于截止。盘通知位表明采样确实访问了 Virtio，不等于单笔 I/O 超时。受控注入证明了日志能区分这两种已知条件，不解释旧事件，也不证明正在使用的磁盘驱动有相同延迟。按期对照到三服务就绪，不是正式登录、Shell 或 HOME 验收。私有补丁未推主仓；事后仅修正主仓文档对启用档的描述。

## 失败记录

最初的 8 次候选对照无有效注入：实验守卫同时要求永久控制台的保护深度为 0、停泊谓词的深度为 1，互斥；实际启动仍能正常完成。修正私有守卫，只要求原永久控制台上下文后重跑；最初 8 次不计为时钟分类通过。两次构建对照都保留了原鉴权/截止，未自动重试真实挂载。首发工具运行中的普通命令路径错误转换为绝对路径后通过静态补丁检查。

## 完整日志哈希

| 档位 / 重复 | 完整串口 SHA-256 | 完整 QMP SHA-256 |
| --- | --- | --- |
| control/bios-1 | `ee4cb1e7db10c3a0e694cc2a52d5ba94de67960b02bdde2224908588b8defe67` | `6a93b672b696d454d81c5ada65faa8ec7a45c5bdeaed03f2d6d4084f8df9f692` |
| control/bios-2 | `f79879564834892f5d16c165874991a2b8143fe683416d83827f1c4710372954` | `bae4d61a7c8e3c25f7a78acb25e24d34793f8e4af86346e07c89a55e4071b21f` |
| control/uefi-1 | `4498bac1507398f203d1ee07e52296b67974cffce363138fce45cf7a3af63af4` | `5cc2e4851f94b1bebf69e85d8a819078948c36dbadd48843348df45b9113a004` |
| control/uefi-2 | `4bd7595b1427f7505973f4d98ddafdd78657e27ae7c9861062554e758cc51352` | `2ecb4dd7ab0012791134627c48a1c89498e0fe310082fded351cb6d5ab121bbd` |
| before-effective/bios-1 | `c10f49c22fb7a43b42d8ccc777cf44849bf33449eacdb30832c4770eecff9daa` | `a646697bb1245d2860b1483d48144caae069b88f0b9b5230ed6fbc6a2b42b04e` |
| before-effective/bios-2 | `95113eaf940844b0c8b1de1c0da7f01dbe456ec5619cfa1d346adb522d4bf48e` | `cbd767d9882277562d0fbae46e9088cd8cf22b953758c2fd3be2935ed76eecc4` |
| before-effective/uefi-1 | `728dc74554256f74f931b0be00d4dc3aa3ad55d206c8eee866642559f2374549` | `fd2937ae3a158f52cf106a0bb224d0b4113769662287ccdf8f2d1eb20005316e` |
| before-effective/uefi-2 | `728dc74554256f74f931b0be00d4dc3aa3ad55d206c8eee866642559f2374549` | `f4615083fe52d30ff4b6ff47afd67358f07c688f58e2afd0e6595bc7830921e6` |
| after-effective/bios-1 | `c1d43232607c7602921ac0d7e669d258800f97b3429ab6754788c988e7f86894` | `1797745167f534d47c1825f3227431fe308f789cd896347b6a1c9c0cfdf9608a` |
| after-effective/bios-2 | `c1d43232607c7602921ac0d7e669d258800f97b3429ab6754788c988e7f86894` | `f13d2f85afa65ef560e9534dbafd5cdf38e54f19af8f34d69d61380104c09ce4` |
| after-effective/uefi-1 | `2c1445ff2465561c4c4f29c71038e6664e036f9e801f6c5443500a98be821c9c` | `8ac15358011981a619cc50b5d12f299420623affbbce67902336929753df59d6` |
| after-effective/uefi-2 | `2c1445ff2465561c4c4f29c71038e6664e036f9e801f6c5443500a98be821c9c` | `28bf52774c18ec95a64a416eaee26bf497b1373b6da1b8e07a865469aa255abf` |
| before/bios-1 | `f23e97dbb963e71c62cdb0c916b7a839d802d9ec0b4582a789a843525924fff4` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |
| before/bios-2 | `247c5a27c6df835289f463d9c70d143d88fede33c6830ba6649e207420054d81` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |
| before/uefi-1 | `576c92e5336e21154585dcdef774e3b45b159a782cd03ce28be2be9c1f1d8153` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |
| before/uefi-2 | `576c92e5336e21154585dcdef774e3b45b159a782cd03ce28be2be9c1f1d8153` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |
| after/bios-1 | `eab2e1461a3cc93560a1e66987ad41c7e52051aa5e44f0f384394f37dd53ed43` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |
| after/bios-2 | `ee4cb1e7db10c3a0e694cc2a52d5ba94de67960b02bdde2224908588b8defe67` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |
| after/uefi-1 | `ad6fe9b1ff66b840f71b7f839d178a7d4dfc4ced050d1b17b75084c3ac48cdfc` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |
| after/uefi-2 | `facd4bee7795b81c22fb9d8d29f7e2f79634cebe9ccf964bf6cf3fdc4cd46aa4` | `591aece042018dd487aaec5f884ee3480c2a788a6e6d0a1271587f1c24c62ec9` |

| 档位 | 原 PE SHA-256 | 封存 PE SHA-256 | 测试盘 SHA-256 |
| --- | --- | --- | --- |
| control | `fdb10b5b8f5311a79225b02a568d34eb6fc2ba3ee9bfec818eaea097df60d0aa` | `d705d4088ec492459a0d06543aa2cd30104638ad4fa6b5b2d0fa2232c7dbbd25` | `95c5015cc82ecd88e86f3bc1214e8837d5d16bbe2ff0ebbbb49859688bc8c234` |
| before-effective | `d6fcbe67bbf60b4f9b7de23a3e1439bdd30a8ea7b79fedaf0f4e0a10bcd2ee94` | `8dc41fe7c040773d62c15f68370fb975fc478f4ed53393b35596419505f3833c` | `8ad766c58234560c6c5b0679fa436141a6645e9d86d7fd49b07b5222b39233d1` |
| after-effective | `4661512a80256b62a71e5b2f58fd4dd33605262f32ffd3b4e0ca4aa73657f29c` | `4fe1ab1f0bcef06d2c7e05ab1f42b1b7cfbc3f1345cff89c5e98164d38989045` | `3dfe2a66b3cbc1b111644684a016cc5f128b63fc498c942c2a486da47881c4d9` |
| before | `c8b91e1cbff093fd83c84c59e2e137e6f4e4fdfa49c89cdf7422fa79290be27e` | `b0d24688ca8bfe3b8880ddea11796fa0e9e715f4447871c257019e566086a921` | `ed8f23887846e0d4d2c08f846f0862b1fd32b50fd1a63ad682dd955ceebf709d` |
| after | `a5e3ec1b7aab7c5c728648434b2c298045e3200ee312c6ecd9646408dd1251cc` | `0770efb339a8283f9b524e7f00191578902fa11a539a8b9d8d78313b9e294ee8` | `5a177618856c217acd8921e6852a3b3c6c2ae4aca9a6380c68a9fc1f89b40588` |

详情见 [关键段](excerpts.log)。两张 PNG 对应两个固件的采样前实测；采样后截图逐固件与其字节一致，未重复入仓。超时阶段以串口为准，不从图像推断。
