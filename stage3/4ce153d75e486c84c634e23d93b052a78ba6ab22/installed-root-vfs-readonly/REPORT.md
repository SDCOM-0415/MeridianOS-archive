# 已安装部署的真实只读根与 HOME 验收

2026-12-26 UTC。主仓提交 `4ce153d75e486c84c634e23d93b052a78ba6ab22`。

### 宿主：部署版只读 VFS 的发布与失效

基线 `2ede34e48490aec627cd9c4817b31d5450392b3b`；待验树 `3bb2e0410fc897469884298d8a75cdbab6887a3e`。独立 Linux x86-64 容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2、NASM 2.16.03、e2fsprogs 1.47.2、sfdisk 2.41.5。宿主检查不运行目标程序，不代表来宾或真机通过。

- 干净构建：`make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-base installed-root-tool root-layout all check iso usb`，固定工具提交 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。通过：部署模板 549,888 B（SHA-256 `dff1560a800db66cc2a75375aee7fd3686c5316d1a87fbf656a92f8bd4eda3af`），普通 PE 476,160 B，Live 1,018,368 B（余 13,312 B）。5 个宿主测试程序和 23 项 Python 通过。独立干净源码目录以相同公共参数执行 `installed-root-base`：`EXT4_PROBE=0` 454,656 B，只剩 provider unavailable 路径；`SHELL_RAMFS=0 SHELL_FAT32=0 INSTALLER=0` 427,008 B，保留独立根发布路径。两项仅构建、检查对应诊断字串，不声称运行。检查 27 条相对链接路径、`git diff --cached --check` 及路线图勾选状态均通过，未新增勾项。
- 独立人工普通文件：64 MiB GPT，ROOT 与可选 HOME 各 8 MiB；按预定 UUID 建单组无日志 ext4（4 KiB/256 字节 inode，`mke2fs -O none,filetype,extent,64bit,extra_isize,metadata_csum`），`e2fsck -fn`、`sfdisk --verify` 通过。挂载点 `/home` 0755，B 的底层目录为空；`/root` 0700。5 个程序角色只是惰性文本；另 3 份取实际默认配置、许可和语言字体资源。独立编码 1,680 字节清单与宿主工具逐字节相等。两组均经 `manifest`、`pack`、`check-system`、`seal`、`verify-system`、`installed-root-iso`；产物前后 SHA-256 相同。
- 外置宿主适配器：Rust `-C opt-level=2 -C panic=abort -D warnings`；C17 GCC `-O2 -fsanitize=undefined -fno-sanitize-recover=all` 与 Clang `-O2`。用只读普通文件代替物理传输，提供串行上下文、设备几何与库存回调；真实 GPT、ext4、模块注册、清单、VFS、部署入口的 `inspect_namespace`。两编译器输出除标识外一致。A/B 均读取实际根 9 项、各自 `/home` 1/3 项、`defaults.conf` 41 B、清单外 `/etc/motd` 32 B 并核摘要；另外分段读回 `/notice.txt` 32 B、`/home2/notice.txt` 25 B、`/home/notice.txt` 17 B（A/B 分别为 `Ordinary home A.` / `Ordinary home B.` 后接 LF），B 另读 `/home/readme` 19 B；逐字节、stat、目录结束、EOF、关闭均通过。包含启动观察的宿主流程 A/B 分别读取 2,054/2,946 个 4 KiB 块，零写。不是来宾 I/O 计数。
- 复测上一批的正常目录形状：只存在固定系统树、没有新要求的真实挂载点时，两布局均可完成清单核对，但根发布失败。发布前路径不可用，显式 RAMFS/DATA 与写打开拒绝；发布后测试适配器报告设备库存离线，下一次打开得到 IO，旧句柄 STALE，恢复库存也不能重绑。未测试真实热插拔，不能宣称后台监测或冻结协议。
- 调试记录：早期专用 VFS 对象未继承普通模块编译标志，出现 `undefined symbol: os_vfs_ramfs_watch_stop_v1` 等；统一对象标志后通过。双后端裁剪曾缺 `os_vfs_provider_directory_v1` 等，改用共享模块适配层后干净复测通过。首次多配置命令指定其他 BUILD 路径，被 `REPRODUCIBLE=1 requires BUILD=build` 正确拒绝，改为各自独立源码目录。xorriso 提示 ISO 主文件系统不含单独的 EFI/BOOT 目录，实际使用 El Torito 的 ESP 镜像，不将部署光盘宣称为 USB。
- 范围：仅静止受控单盘、只读 VFS 启动观察，不含程序依赖、从硬盘引导、登录、写盘或用户态服务。

宿主原始日志 SHA-256（仅留摘要，失败与结论见上）：

```text
eccfbb763d731737e2efca105487117ee2dc3d9662f960af1eef75884bb50bde  early-build.log
7814f5ad8a6efab7c97281ac27e7ed36719e54bc6b7a9768e0d071ed7eea0b4c  trim.log
95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502  profile-initial-noext.log
9ad742d096a556abf4977d665f0c5a8130b7ff085f7a3a083be25ea27c4b6d27  clean.log
51fff237e5e7a6640963a64b0acf98d42347a7663bdf9b45e18a32a8cf305da2  noext.log
5ab01dcea1d1c627ac758b8ac1d7b48a20b204f67258d282f485c3b22f83b1fb  noshell.log
f4e184521cc97572fad7978bcc08a487b1df6d301514877cf4c599ffece2b6f9  fixture.log
e6cfed4fb55da0889a698e7b65e815780b17ae2a3aff92c5e0c7e6d31fa52a4a  previous-shape.log
71bbeb3b7f7ed2eaee0f4014dc4b146081ab91da3842d4511b1b4cbde32e64e1  host-gcc.log
9b17933bfeb5afba90ed83f0825a6f0897fb0d67280546021a8b12b2ec4b7018  host-clang.log
bc39aaa90a360ed09d97c817c3b8c00fb37406f3771334a136e2be09db31af41  media.log
e1fd5e3acfa32e60e40b91dc2235728b2236da2ef7b96af25b100ab56cd0fc59  entry-gcc.log
966a78cff9427944bda8f2b600162f2caf35237bad25ed87edeab47d8ef2c9ab  entry-clang.log
2f7e777274946a3770e1103dc82d4392491221c6242f1016d293cc974e3a6ae3  checks.log
```

额外独立构建：启用 VFS_EXT4_DATA=1 RAMFS_PAGES=1 的 installed-root-base 通过，部署模板 557,056 B。全量日志 SHA-256 `0436ddaa8c57d326ae24ef37c711439ec33911f5c997b4552430bd6b530f8b9e`。仅编译，未运行该档来宾。

## 双固件实测：部署内核通过真实 VFS 访问只读根卷

2026-12-26 UTC，2026-12-26T13:55:59.095309+00:00 至 2026-12-26T13:57:11.154767+00:00。隔离 QEMU q35、单核 TCG、SeaBIOS 与 OVMF。各自启动封装部署光盘并接一份 64 MiB 人工 GPT/ext4 只读盘，传统 Virtio PCI，无其他盘与网络，UEFI 变量为临时副本。QMP 确认两个后端只读，每轮前后光盘与数据盘散列一致，无写入或刷盘。来宾在存储视图检查后停等，QEMU 由 QMP 正常退出，不把它称为来宾关机。

| 布局 | 固件 | 实际 /home | 光盘读字节 | 数据盘读字节 | 写字节/写操作/刷盘 |
| --- | --- | --- | ---: | ---: | --- |
| A | bios | ROOT directory entries=1 | 577536 | 6572544 | 0/0/0 |
| A | uefi | ROOT directory entries=1 | 708608 | 6572544 | 0/0/0 |
| B | bios | HOME ext4 RO entries=3 | 577536 | 9646080 | 0/0/0 |
| B | uefi | HOME ext4 RO entries=3 | 708608 | 9646080 | 0/0/0 |

两条固件各取得相同的布局结果。从真正的根视图枚举 9 个根目录项目；A 的 /home 在根分区内（1 项），B 的 /home 来自独立 HOME 分区（3 项），没有把根卷上的占位目录当 HOME。两组均从真实 VFS 读取 41 B 默认配置以及清单外 32 B /etc/motd，逐布局核对完整 SHA-256。只描述来宾观察到的公共只读路径，不访问普通账户的私有资料。关键串口段：

```text
INSTALLED: manifest and 8 system files matched; no execution
INSTALLED: VFS unique / published; read-only ext4
INSTALLED: VFS / ext4 RO entries=9 /home ROOT directory entries=1
INSTALLED: VFS / ext4 RO entries=9 /home HOME ext4 RO entries=3
INSTALLED: VFS defaults.conf bytes=41
INSTALLED: VFS /etc/motd bytes=32 sha256=
INSTALLED: storage view only; no services; stopped
```

| 证据（全量仅留摘要） | SHA-256 |
| --- | --- |
| A-bios serial.log | `3395596fd54020f8188b34a3a9d14a9bd0ba840494210be9716b08381c8231ce` |
| A-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| A-bios qmp.log | `b5ed6a1d5a34210fc400e1fcfc00abc1dd8cfcc7d27bff0a35e8e4a5a1f0774c` |
| A-bios screen.png | `2f7dabdf57d1bd41ce78de2c75b5498af5e5a384cc1d1b5de97817222e5b703a` |
| A-bios results.json | `b9dd4b6eeddf39ad1e7db84ca7bf54400bc393ed01dfdc2cbce4d0048e9b6662` |
| A-uefi serial.log | `69656d07cdc0fc9bd933415116ea36ac755bc654bd9b8658884d56572c3e2d5d` |
| A-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| A-uefi qmp.log | `9e1e784c21f76743644bf8fce59c00e9c5661aa6bd510a507192df134291e969` |
| A-uefi screen.png | `09aa1cd0a9fb74621a1ba6217e0f9f37a75e1002a191adb1ccc7cb64b3640b6a` |
| A-uefi results.json | `527d07154b7d9136bf48de187d08e6b424c53e376ae9cede248dc90ba86a99aa` |
| B-bios serial.log | `1d58378f6df50068ed76b73c1daca04ece74d1fe288257ba74921ead0ec9405a` |
| B-bios kernel.log | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| B-bios qmp.log | `febaf906a870fd0f9ec7f9547a475b2b28c3d49634a28db5987fe2e7056d1d9d` |
| B-bios screen.png | `d8f807dcffadcfb1a69efda02cbd9508dc32f2a96a0050a14e2a5cfb43ff4210` |
| B-bios results.json | `70db307daabe42fe443435806e3261535a0dcadd848b26dd38a2eec3d134764f` |
| B-uefi serial.log | `740e6f730f2e8fd8ee3e08eff35d1189eec91ec583f0af43089741bc620c3d81` |
| B-uefi kernel.log | `b2ec7c64583884b4d898d3c6edf1ecebdd05e59200ecd0b3e1bce3c295f1cd1a` |
| B-uefi qmp.log | `0e1700a92d5c27e4d4171f738b2294617d4257db456306195a27004ca69bd9d3` |
| B-uefi screen.png | `68dd363b133cbf610b99b882f108f1bf7af013720276650aa1864ffd227f8948` |
| B-uefi results.json | `5398644fadb11d64f9ed3b709bc68aecc70fb8eb53eaf8fd9cf8a683e1cf739e` |
| installed-vfs-run.log | `d56a91d212cc0c3d34fe43b82b460ba40ddc6f7c086496b103022a23aa675972` |
| installed-vfs-smoke.py | `b7fef45e6e7409883bb7f233c63bade212d2ef9e1d3ed654c1f4cc8d6af9a096` |
| installed-vfs-preflight.log | `4654f42e005ca9abbdd17286f1d054066fc082e3e80186a6ac8378659ce351e4` |

本次发布的是受控已安装部署的真实只读存储根，不是可执行系统根。没有执行服务位文本或其他程序；没有 init、登录、文件写入、断电恢复或生产硬盘安装证据。两张代表性 PNG 另私下交付。
