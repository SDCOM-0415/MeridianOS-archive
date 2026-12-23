# 维护 TTY 从易失配置只读显示主机名

源提交 1265be72eed73d25da971157b98130518147a52c，树 49aabb6247ac66af883ee6a5512a2255d443d888，父 b926deea58fb8f6262e223ce9815f853cadb5c5d。测试日期、环境、版本在 build/tools.log；x86-64 持久执行机，QEMU TCG，无 KVM、真机和远程 CI。日志路径已脱敏。

产品的 hostname、env HOSTNAME、无参 env 和 echo -v 从同一可选 V1 快照取只读值，按命令获取并释放引用，使用按值且有界的副本，重复引用不再次取快照。未配置、缺失、停用时为 meridian；不能确认有效载荷的异常显示 ?。whoami 保留 kernel-shell，无真实账户；LANG 仍由既有 locale 模块负责。未引入配置入口、用户 ABI、持久化、账户、启动/磁盘、权限、设备或执行变更。没有勾全 S3-CONFIG 或 3A-4。

验证与复现：

1. 在精确树的干净检出，固定工具缓存仍经 Make 自带 SHA 校验，把缓存复制到 make -s BUILD=build tools-dir 返回的目录。执行 make -j3 --jobserver-style=pipe all check、make smoke。另在 build/cut 以 CONFIG_SNAPSHOT=0 执行同样两步。tools/screens.py 从真实 smoke QMP 截图保全无元数据 PNG；stock smoke 的 Virtio 自检按既有规则测试并恢复，专门 Live 检查没有该写测范围。
2. 先构建生成 os_build_version.h，再执行 bash tools/host.sh EVIDENCE SOURCE。用 ASan/UBSan 与 provider mock 验证版本/大小匹配调用、借用次数与释放后副本、不可用、空/不终止/长度与脏字节、约 8K 压力向量，和裁剪无 provider 调用。真实模块校验的版本/名称错误另外由下面双固件覆盖。
3. 在相同源码的独立洁净检出运行 tools/fixture-build.sh EVIDENCE PINNED_MAKE_CACHE。夹具只在临时 main.c 接收隔离 QEMU 的 COM2 可信测试步骤编号，通过项目真实配置接口提交/停止/重启；不是维护 TTY 命令、产品接口或生产权限。EARLY_ELF=0 避免无关程序启动，另构建 CONFIG_SNAPSHOT=0 的同一临时夹具版本。对 build 和 build/cut 分别执行 python3 -B tools/guest.py EVIDENCE/guest bios|uefi FIXTURE_BUILD live|cut；按顺序执行，客体使用只读 El Torito 介质和合成 Virtio scratch。COM1 与实际 PS/2 执行 hostname、env 和 echo。可信读回需校验设置代次、失败保留旧数据、63 字节、stop/restart/default 和重新设置；英文 LANG 与配置中的 zh-TW 仍独立；两 VT 主机名相同但普通局部变量不串，Blind echo 关闭和开启不变。
4. 每路 Live 采集 QMP blockstats 并验算介质前后 SHA-256；要求 guest disk bytes/writes/flush 都为零、到提示符后读计数不变、实际 QMP framebuffer 有像素。执行 python3 -B tools/audit.py 复核。失败保留：宿主固定交叉编译用 Clang 不含宿主 ASan runtime、后缺 host fixture locale stub；Live 串口测试初稿误期待 LANG=en-US 和 UTF-8 键入原样回显，实际既有行为是 LANG=en、非 ASCII 键入用问号回显而输出字节保留。修复只在外置测试。
