# 3A-3：已发布只读根命名空间与原始 PE 预期的复核

2026-12-28（UTC+8）。主仓 `d9d203a053a3fb990ab3fa35c777241442aa52e3`、树 `8912ac106facd24a9f5f5af4ebb0af067c4d95ae`；对照 `8385e7d2da8eed52f6be468851ff21b31b0d2b6d`。Linux x86-64 隔离构建容器，GCC 14.2、Clang/LLD 19.1.7、Rust 1.85.1。没有 QEMU、真实设备、部署输入、登录或放权。

入口把原先从受保护 PE 读取的预期同实际已发布视图比较，分别在访问固定路径前、归还 VFS 引用后核对。检查清单、ROOT 和 HOME 标识、A/B 路由、两处决定路由的 VFS 函数地址及同一视图号，不把镜像上的值反用作可信预期。其余调用槽仅查非空。失配走原失败路径请求撤销并退出正常启动流程，不会继续程序预检。没有额外探盘、数据内容读取、签发或重试，没有接入真实可信凭据方。

## 宿主结果与静态结果

- C 夹具包含真实部署入口，只以无授权的内存回调验证顺序。GCC/Clang 每种：defaults 关闭 28、开启 30。包含 A/B 正常读取、缺 MOTD 允许、失去视图、变代、错 ABI/错入口、模块借用或归还失败、最后默认值复验失效后清零、重复进入不覆盖前值。没有执行真实 VFS 或物理 I/O。
- Rust 直接测试生产比较函数及真实 ABI 空状态：O2/Oz 各 A 266、B 279 次预期拒绝，另核正确 A/B 和合理新代次、普通 `/home2` 与 B 子路径路由、无已发布视图和无效指针形状。不调用任何发布或授权函数。
- 已安装模板静态链接：无专门选项、显式 EXT4 探测、defaults、授权加双观测四档通过（前两者日志相同，配置选择复用同路径）。部署模板差异预期，不能复用旧核准。最重模板 654,336 B，`.mrdroot` 逻辑 256 B、原始 512 B，全零只读；SHA-256 `4c212937ad68dcada60440d7417d2ae8cdfcc5ab77acfde90385b196b0b807ab`。
- 相同普通配置的基线和候选分别净构建后，普通 UEFI、Live 的 PE、Live ISO 三件逐字节一致。未启动其中任何来宾，也不计根卷接管或服务就绪。

## 复验

用项目已固定的 Linux/UEFI/裸机 Rust sysroot 和原构建所需介质工具。在候选检出根目录执行：

```sh
# 对照和候选的普通介质分别构建，再 cmp 以下文件。
make -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 uefi iso
# 比对 build/esp/EFI/BOOT/BOOTX64.EFI、build/live/BOOTX64.EFI、build/MeridianOS-x86_64.iso
build() { make -j3 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 "$@" installed-root-programs installed-root-base; }
build
build EXT4_PROBE=1
flags=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EXT4_PROBE=1 EARLY_ELF=1 EARLY_RUN=0)
build "${flags[@]}" INSTALLED_DEFAULTS=1
build "${flags[@]}" INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_MOUNT_PERIODIC_TRACE=1
bash <evidence-dir>/host-test.sh build
```

## 发现与修正

初稿真链接出现 `undefined symbol: memcmp`；来自新增结构等值比较引入的隐式依赖。改为显式字段比较，保留全部核对项，不添加 libc 或放松边界。宿主 Rust 初次测试宏未显式从 std 引入；宿主 C 初稿没有显式返回值，Clang 在 freestanding 模式拒绝；仅改夹具并重跑。普通介质试跑一开始 PATH 未包含本地 FAT 工具，报 `mkfs.vfat: not found`；装载既有的介质工具路径后前后复建成功，没有下载新工具。未发布任何二进制或测试全量输出。

```text
4d21fa74bf0e35e942b5ff38cd624f81761301b6e8db2d427d0529aceea08711  final host replay
335ccf15fadcf1aa5dc6c40beb3acd99e66919262dc2bc244c35fbb39acc0ac5  C host
7f473a6a2a257a3d73a6b6e08479fbfb85e7fd01d1741bc037805c0b6b96cb35  Rust host
206563c7342a57720a21a7bc52544875b37ab1b7f8db453e89dfa120a50fa1a2  first C fixture
5233eec22d035b25a9f8dd9999d359c070fbba1a958c1ed1ae1208355831ca9e  first installed link
7685ef8edf0a533c495afa391fc9c2de30651711624a8fef7a20c2b974bba18d  installed baseline
5781641d7c61db7ad6b026e828ec35a0a987e85a2fc7d570f0189985a285965b  installed base and ext4 final
8cade27567e6dd8d4ffbfb586256b0c1b586e702405cdeca0cb4a0d7f3b99b9f  installed defaults
1288ea82aca1a5dc9391cec112ccb63031857ee2285c15ba3ef4870d5ed2ab5e  installed authority traces
ac697d871029da21629867c1f2382e7ace99341b52ce1909e224f8d61d088fc5  first ordinary ISO build attempt
051f75d9524e59f5bdbaf34783c6f709b9b4a965c2edca5e3733708d0c2fd566  ordinary baseline final
10d4a16304fef8bb7d8993114bd80353808b055dc32b28251f414b01e0bf7f99  ordinary candidate final
```

无截图。不验证真实根卷切换、系统服务就绪、登录或持久化；3A 无新增勾选。
