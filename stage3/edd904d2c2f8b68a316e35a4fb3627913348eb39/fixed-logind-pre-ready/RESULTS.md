# 固定 logind 就绪前交接：独立候选验证

2026-12-31，Linux x86_64 容器；rustc 1.85.1、Clang 19.1.7，纯宿主和交叉链接，无虚拟化、无图形画面。主仓最终提交由归档的 40 位 SHA 标明。本页记录独立候选，基于 `6ff38e18b254fd86617faecd9a372998a68a9d73`，不把独立对象的散列当作整合版本散列。

## 复跑

先备齐主仓规定的交叉编译工具及固定用户程序，再在仓库根目录运行（`$tests` 指向本组存档夹具）。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 \
  NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 \
  PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 INSTALLED_LOGIN_FILES=1 \
  INSTALLED_MOUNT_TRACE=1 installed-login-password installed-root-base installed-root-programs
bash "$tests/host.sh"
```

工具链以 `RUSTC` 指向已具备 UEFI 和裸机目标的编译器。测试只在临时源码副本内附加夹具，用本次生成的程序作为五个映像标识。生产路径包括 D-028 解码、固定角色的启动授权及实际 IPC、子服务分派、挂起队列处理、C/Rust VFS 借还、存储两服务的绑定、首次读取及就绪收件、已挂载观察和交接编码。模拟外部调度、时钟、目标页映射、设备及认证提供方、VFS 模块注册、分区与 ext4 回调。没有实际用户账户、密钥或授权凭据，任何创建会话的回调均中止测试。不代表双固件、真盘、登录或实际服务组 READY 验收。

## 结论

- 布局 A/B × O0/O2 × 50 个独立进程，**200/200**。每组先对两项存储服务完成 BIND、READ、SEND 和父进程实际 RECV。角色 5 的 READ 仅交接 184 B 元数据，不会自动发送就绪或生成会话；夹具另行模拟显式 SEND 和父进程 RECV，并断言服务组仍未获得登录许可。
- 仅处理已绑定角色；错主体、句柄、长度、读目标、缺失来源、终端或认证撤销、未提交或已停的存储服务、PE 与挂载不符、借用或归还失败均不复制。失败可在原有效范围和期限内重试，不得换期限；复制成功不得重取。测试了别名避开终端与凭据租约号码。
- 到达调用者或父进程期限即拒绝；在取得 VFS 或短保护解除时到期均不读卷；实际采样中或归还时超时，不交付。父等待序号、原期限改变或 STOP 到来，无论采样中、归还后或显式 SEND 之前均拒绝。只有显式 SEND 后父进程真正取走消息才置对应收件位。
- 基线安装内核 692736 B；独立候选链接 700928 B，SHA-256 `a19fd45e1c417e33ae521879b762cf7636061196223f306caaa001c210cc789d`，未生成 ISO。

关键行（status 是本轮**首次** READ 结果，samples 是本次采样的卷访问数，copied 是此时的元数据交接数；11 的同期限重试另行断言）：

```text
host profile opt=0 layout=a
scenario=0 status=0 samples=1 copied=1
scenario=3 status=6 samples=0 copied=0
scenario=11 status=4 samples=1 copied=0
scenario=15 status=14 samples=1 copied=0
scenario=20 status=14 samples=0 copied=0
host profile opt=2 layout=b
scenario=23 status=11 samples=2 copied=0
scenario=40 status=6 samples=2 copied=0
scenario=44 status=6 samples=2 copied=0
scenario=45 status=0 samples=2 copied=1
scenario=49 status=11 samples=0 copied=0
```

## 先前失败与修正

- 初版交叉链接失败：`copy_from_slice::len_mismatch_fail` 未定义，改成固定长度迭代，不加 panic 依赖。后续四轮链接通过，命令日志相同但产物随代码变化。
- 宿主夹具初次缺少 `meridian/native.h`，补入 SDK 搜索路径。第二次 `E0282`，指定指针元素类型。第三次 A/O0 38 例通过。第四次 O0 两布局 76 例通过，O2 因 `meridian_installed_root::Deployment::decode` 静态库顺序而未链接；补列在 reader.o 后，第五次 O2 两布局 76 例通过。第六次扩展到 196 例通过，第七次加入释放短保护后到期，第八次调整关闭档的判断次序，两轮各 200 例通过。
- `bash "$tests/off.sh" "$pristine"` 只对上述基线和独立候选的进程对象比较，`$pristine` 为该基线单独源码树。两者使用同一组程序和 native-clock。初次关闭 LOGIN_FILES 后，条件表达式次序使 `os_process_init_poll_v1` 指令变化（关闭授权档 text 58902→58899 B），严格逐字节比较失败；隔离副本调整成功状态与交接类型两个纯布尔判断的顺序，再对实际独立候选复跑，两档均与基线逐字节相同。未比较其他内核对象，也不声称整合产物相同。

```text
AUTHORITY=0                         71b0c6e3c68353e3b41a9d74a2cbd417b18d4ccc09f5343dfff1307d14d32dd9
AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 de9ae2febf5e4817a9457fdeb93db93141a6d30804cb62cfa4083f554473fd31
```

## 全量日志 SHA-256

只保留关键段及完整日志的散列，重复的编译命令日志不等于产物相同。baseline 为基线，candidate 至 candidate5 为历次独立候选，host 为宿主，off/compare/off2 为关闭档初测、隔离对照、复跑。

```text
2997c7d1e81bf6452e6e4868b31d87c42d70cf6242cd9b5d7e3ed2641aaa8c6b  baseline.log
91e51ff89e5a50871e2e6dc1ad1b36a532539299b865841c9986c8e394660993  candidate.log
d3dcef056fc6832257e6596b9ce23434505063806773f2f848ecf299b1c055ea  candidate2.log
d3dcef056fc6832257e6596b9ce23434505063806773f2f848ecf299b1c055ea  candidate3.log
d3dcef056fc6832257e6596b9ce23434505063806773f2f848ecf299b1c055ea  candidate4.log
d3dcef056fc6832257e6596b9ce23434505063806773f2f848ecf299b1c055ea  candidate5.log
3d16627ed0c55fc754d3365479a32672f3fb10cc94b086ddb43adb575defb2cd  compare.log
0bfa02ed2e297f72d71732e3b2e36666af95b3f3ab09cdf36f69a2daeec8d963  host1.log
639c6b2c43acc292fcdfb57e830166e78882e162544116ea759d34b80a1690da  host2.log
0557ba1ad4999b0d7fe9d94d930de2f16285a20afbc599874668b8959a799634  host3.log
6f3810a20305b2456493bc289b528854b20ebf3283bddd30e41cd12be26d85a2  host4.log
1c9e80aef985ffdd6e4d2b4857b6ce4da581fbc3ae79520b7857b9c50bb970af  host5.log
155ed7ffe05025ad528707fe4bbb105b5315fd905f453d7d2b5953ce4d24da1b  host6.log
f703295c04ea100eb10265758a61715931cd507dc8f669041701c075b0ee1b47  host7.log
f703295c04ea100eb10265758a61715931cd507dc8f669041701c075b0ee1b47  host8.log
ee0c3767feeb6d28099a0fd379647c8dc43666495f5ce92669d49b254cbfbcd7  off.log
0396d52593de1699562e02806276179d0646c98e22cf2cf4d3dad308a6e17fa2  off2.log
```

## 主仓整合复验

主仓 `edd904d2c2f8b68a316e35a4fb3627913348eb39`，树 `37955888afbb131072fcc0534788aa002f71081e`。整合已发布的常驻登记入口与固定程序纯解码器后，按相同部署档加 `installed-login-owner` 独立构建，未封装 PE 700928 B SHA-256 `c65b7afa72cff5d3a52b0bd53a1cd2164f8eb00dd1f3fb83dbb9de93930484f2`；生产解析器重查空白 .mrdroot、early 及五个角色 ELF。主仓整合交接复跑 200/200，整份日志与上面的 host8.log 完全一致。另运行 `FRAME_SOURCE=src/kernel/installed_login_frame.rs bash "$tests/frame-check.sh"`，O0/O2 各 2166 个解析边界加 512 个生产编码器和固定程序解码器直接对照；输入格式不证明来源，解码器不构造可用运行期交接。

- 原始整合构建日志 SHA-256 `378b8d8cab98150afead5a2a91576aa6d85afb3cad84938edcb6e7eb60a082df`；解码对照 `94f9922e4861eae9469fe2e2f1f5ff282e9d4c8457ee1f8663588b67f728b796`；产物解析 `dc31d4770727ca1b757dcb6429777e683388c91b580552922958fa6ba92e88be`。解析夹具复用[前批 read_inputs.rs](https://github.com/SDCOM-0415/MeridianOS-archive/commit/2436be12a44c91b92682ca63f86c3e89f09eaff1)。
- 根代理首轮测试统计预期值误写为 2142、实际 2166，测试在末尾统计断言处失败，日志 SHA-256 `2a9097c3118cff56795ed74464aeaa5677c5473d11488ae55a3c075a3208e9da`；重新逐组核对后改测试数字，未修改生产逻辑。
- 没有实际保管方、受限登录运行适配器、启动介质或来宾试验。不能由本记录推断首读超时根因，或勾选 3A。
