# 3A-3 / 3A-4：只读根、HOME 布局与启动依赖的证据边界

2026-12-28 UTC，仅比对源码和既有公开记录。主仓 KSL-SERVER/MeridianOS `fbd96bd59add31ec94ca4ba2aff168fd92e6c027`，树 `f4dd51b2141409ae880133c230bff29861edcd1f`。存档仓 SDCOM-0415/MeridianOS-archive 索引固定到 `b7559399bbaa1360e8d57e632a9452306a23ff86`。下面每个 stage3 目录的 40 位名称为当时的主仓提交，**不是当前提交的来宾结果**。没有运行新来宾或修改部署、路线图及旧证据。

## 分区与设备不是一回事

- `docs/roadmap.md:324,471–474,508–509,549–558`：A 为根分区内普通目录；B 为独立分区、独立文件系统，按稳定标识挂在同一棵树的 `/home`，没有要求第二块设备。B 失败不得把底层空目录给普通用户当作已挂载 HOME。已发布只读视图不等于已从硬盘独立引导；账户、写入、恢复与服务各有验收条件。
- `src/kernel/installed_view.rs:75–86`：常规部署只接受一块受控只读盘，独立 HOME 必须仍在 ROOT 所在盘。`src/kernel/module_services.c:2127–2139` 的存储、ext4、VFS 是必要内核依赖，不是用户态守护进程。
- `docs/home.md:160–173`、`src/boot/installed/main.c:287–311`：另设备双盘只读复核是互斥实验档。即使复核成功也交还后停止，不发布根或服务；不应把此档当作 B 模式或普通部署的准入前提。

## 已有来宾证据

1. [stage3/4ce153d75e486c84c634e23d93b052a78ba6ab22/installed-root-vfs-readonly/REPORT.md](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage3/4ce153d75e486c84c634e23d93b052a78ba6ab22/installed-root-vfs-readonly/REPORT.md)：QEMU q35、单核 TCG，SeaBIOS / OVMF 分别跑 A / B。只读部署光盘引导，单块 64 MiB 传统 Virtio PCI 人工 GPT/ext4 数据盘。真实 VFS 已发布唯一只读根，根目录 9 项；A 的根内 /home 1 项，B 的同盘独立 HOME 3 项。读到 41 B 默认配置和 32 B motd。介质摘要未变，零写、零刷盘。不是硬盘独立冷启动或可写 HOME。
2. [stage3/4f962fad0e1fb45389f66591985109b15aaf685e/installed-service-admission/REPORT.md](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage3/4f962fad0e1fb45389f66591985109b15aaf685e/installed-service-admission/REPORT.md)：同类 A/B × 两固件。五程序均从真实 ROOT 读取、匹配独立构建，挂载及设备查询通过但没有向进程交付。停在 `init not published; status=4`、`no service grants; launch denied`。不是 mountd 首次 READ。
3. [stage3/13d1310a750fc858d62d53688ccff75ffec4e32e/installed-security-admission/REPORT.md](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage3/13d1310a750fc858d62d53688ccff75ffec4e32e/installed-security-admission/REPORT.md)：A/B × 两固件。未登记受保护终端，明确报告 `protected console unavailable` 后拒绝发布 init；没有认证、用户态服务或会话。
4. [stage3/ea20b2188cb8bc793cb8447d9075864759831905/home-pair-boot-precheck/QEMU-REFUSAL.md](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage3/ea20b2188cb8bc793cb8447d9075864759831905/home-pair-boot-precheck/QEMU-REFUSAL.md)：双盘专档实际只接光盘，未接数据盘。两固件均因 `independent pair sources unavailable` 停止；只验拒绝，不是两盘成功挂载。

需分开记载的旧对照：[stage3/78e97e2e23ec527db05a3601acec228862b12394/login-runtime-preview/MOUNT-SNAPSHOT.md](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage3/78e97e2e23ec527db05a3601acec228862b12394/login-runtime-preview/MOUNT-SNAPSHOT.md) 的 A 布局临时诊断树 `35205e01508f2b5de7e5716597aadebecd143eb7` 曾在双固件观察到首读和服务就绪；[stage3/934a5262b2af7aa987b95911e33f95a2539992c4/login-runtime-preview/MOUNT-TAIL.md](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage3/934a5262b2af7aa987b95911e33f95a2539992c4/login-runtime-preview/MOUNT-TAIL.md) 的另一临时组合树 `d4c7d16d9b27305cc3992f5f984e546689a318c5` 一轮 Legacy 到就绪，UEFI 设备服务绑定逾期。两者都不是对应主仓正式树，也不能为当前正式部署、稳定性、认证或持久写入背书。不可据此断言当前根因或把所有失败都归为挂载首读。

## 当前交接条件和非敏感检查点

1. `docs/installed-system.md:364–371,387–393,403–431`：仅在独立审定且版本、开关、五程序、模板、严格工具、早期镜像、MRDSYS 和各布局 D-029 交接均匹配时进入来宾验证。观测档会改变构建，每档须分别审定，不复用旧交接或临时核准。开关或链接成功不产生授权。
2. `src/boot/installed/main.c:183–195` 只可选登记受保护终端后登记授权者。`git grep -n os_process_boot_credentials_v1 -- src` 只有声明和定义，没有调用。提供者在授权者开始登记时冻结（`src/kernel/installed_authority.rs:342–350`）；`src/kernel/installed_providers.rs:47–73,84–98` 要求同代真实独占终端和可复核、撤销、解绑的可信认证后端，缺任一项时拒绝。正式接线及独立核准仍是前提，不是向使用者索取密码、私钥或账户资料，不以模拟提供者、维护终端或放宽检查替代。
3. 条件满足后才用相同 q35、单核 TCG、隔离断网、只读部署介质及一块受控传统 Virtio GPT/ext4 人工只读盘，分别复核 A/B × SeaBIOS/OVMF；不需向登录界面提供输入。逐次区分 ROOT/清单匹配、唯一根与 /home、五程序匹配、init 发布、挂载 160 B 绑定和第一条 184 B 观察、设备与登录服务的真实 READY、init 的 READY 或首个失败。保持既有绝对截止，核对介质前后摘要及零写零刷盘。若失败，只有已排空且实际产出的匿名失败行可解释该次请求，分段缺失不是零时延，无失败行也不证明成功。完整就绪仍不等于普通登录、Shell、文件保存或跨重启。硬盘自举与可写持久化须另验。
