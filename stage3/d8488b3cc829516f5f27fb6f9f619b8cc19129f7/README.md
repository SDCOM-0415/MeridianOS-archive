# S3-CONFIG：可信内核显式导入 RAMFS 普通文本

源 340d111db3fd557df05091ca62a5fb16d2319699，Git 树 fb11db264c310d1e5ec8d9853c625f9708a6aa49，父 8e63a45fe1d961208f7bdcfb8c9baec01aab7c97。日期和环境工具在 build/tools.log；持久执行机 x86-64、TCG，无 KVM、真机或远程 CI。使用 Make 固定并复验操作脚本的 SHA。日志中本机路径脱敏；不含任何真实配置。

可选 CONFIG_IMPORT 扩展现有 v1 配置表，在可信串行内核中使用，不依赖事件尾部，依赖 ConfigurationSnapshot 和 RAMFS 普通文件描述符。显式路径，无默认读入；只读经已发布的 RAMFS FD，不能路由到 ext4、DATA、绑定根卷或设备。必须完整读取已捕获长度、确认 EOF、关闭，才对版本、名称、区域三字段应用正常整份验证及再次检查期望代次。单个代次的合法发布沿用实际事件；非法、旧代次、过长、截断及快照错误不发布，无额外事件。不改 Shell 命令、默认启动、权限、账户、认证、服务、语言切换、磁盘或执行；无生产文件格式、固定路径或自动配置重载，未完成整个 S3-CONFIG。

复现：
1. 精确源树的清洁检出中，固定缓存按 make -s BUILD=BUILD tools-dir 放置，仍由 Make 复验。四个 build 目录分别执行 make -j3 --jobserver-style=pipe BUILD=BUILD OPTIONS all check，和 make BUILD=BUILD OPTIONS smoke。OPTIONS 依次为空、CONFIG_IMPORT=0、RAMFS_FDS=0、CONFIG_EVENTS=0。tools/screens.py 将真实 smoke QMP 帧转为无额外元数据 PNG。现有 stock smoke 含原样 Virtio 写自检和还原；专项 Live 不含此写入测试。
2. 在该源树执行 bash tools/host.sh EVIDENCE。真实 C 导入器和 Rust 配置/事件服务，RAMFS FD 行为用受信任宿主夹具提供，包括早 EOF、上报长度不符、虚假 EOF、故障、丢租约防漏、截断所有位置、4096 种错误编码、满载与模拟另一合法发布使最后代次变旧。没有攻击或可执行内容。负例是函数预期结果，不是重复写入或绕过实现。 tools/regression 下附旧 RAMFS 普通文件 FD 的独立宿主回归。
3. 在同一精确源树的另一洁净检出执行 bash tools/fixture-build.sh EVIDENCE PINNED_MAKE_CACHE。只临时注入 main 的受信任核心调试夹具；它用已发布普通 RAMFS API 构造合成资料，未写磁盘。产品入口真实打开新的快照；旧描述符读取的旧快照仍未改变。验证所有错误、占满槽位后释放、>64B 多次读、真实配置与事件更新、旧代次与事件裁剪、前缀保持。
4. 各 build 变体顺序执行 python3 -B tools/guest.py EVIDENCE/guest bios|uefi FIXTURE_BUILD live|import-cut|fd-cut|event-cut。实际输入用 COM1、PS/2 切 VT 并检查只读 hostname/env 和 lang 不变。专测盘是隔离合成盘，Live ISO 只读；QMP 计数和总哈希均核查。最后校验 CONTENTS.sha256 并运行 tools/audit.py。

归档工具首轮因客体测试数据中明确的 DATA 保留路径触发脱敏检查并正常停止；核实仅为合成负例后按确切字面值放行，见 failures/package-preflight.md。
