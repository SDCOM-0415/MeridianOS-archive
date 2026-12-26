# 独立部署 PS/2 与专有显示通道：宿主证据

2026-12-26 UTC，Linux x86-64 隔离容器。基线 `13d1310a750fc858d62d53688ccff75ffec4e32e`，主仓提交以本报告所在批次目录为准。仅验证设备登记、隔离和退役，不验收账户、登录、普通用户进程或完整的 3A。未连接真实输入设备、真实账户、磁盘、串口或网络；宿主无来宾画面，不伪造截图。QEMU/双固件、介质配对和系统整体构建请另见该批来宾记录。

## 结果

- 原始设备候选树 `888a5079f6c473197f9cae89acf22c8620173268`，仅将构建选项校验块移位避开另一批次后树 `c50cef8e64c5bf03b76bd94d8de4914e643bc633`，与独立账户文件树 `e50c8ce38070d61c06ef25f6ee09a8974f10f113` 合并后为 `b48440a57a729120077ee38d4f1155e5873655bd`。前两者驱动及宿主测试覆盖的源文件与合并树相同；488 项在第一棵树上跑，合并树另做部署链接，不把它算作再次执行宿主矩阵。
- 宿主运行真实设备模块、IRQ 所有权注册表、受保护控制台、TTY 输入、PTY、PCI 枚举、文本/像素绘制和日志移交。替身只提供静态设备和 I/O、启动记录、内存扫描面地址映射、调度/服务身份、卷、凭据判定和会话连接等依赖。没有取用宿主输入，所有键、应答和身份均为合成测试数据。使用配套 5 个 ELF 的摘要作为服务固定值，不执行用户程序。
- GCC 14（C: ASan+UBSan、禁用 LSan）、Clang 19.1.7（C: -Oz），Rust 1.85.1、C++17 像素编解码器。各编译器分别跑 q35 和 pc，按组每轮 122 个独立进程：HOME 两布局循环 2、无核验方 1、目标标识逐字节不符 32、路由/设备/既有所有权负例 35、控制协议 11、错答和缺答各 12、租约后失权/错误 15、启扫错误 2。合计 **488/488**，末行 `PS2_HOST_PASS`。
- 8 个正常循环组各领取 8 次，合计 64 次；各组超时、撤销、任务消失、取消均各 8 次，合成投递/销毁各 16 次，普通 PTY 输入 16 字节。核对事件前后 1,228,800 字节完整画面，名称和秘密输入不回显，普通输出连续滚屏 90 × 64 字节不覆盖顶部标记。切换时丢弃预输入、修饰键、扫描前缀及未完成 UTF-8，退回精确隔离画面。全程私有输入串口输出为零，随后单独验证普通诊断仍可用。
- 失权后不得继续访问不属于自己的硬件。IRQ1/12 替换所有者、票据错配、ISA 身份改变无额外键读取；VGA/紧急显示失权但键鼠端口仍归己时只停扫排空，两字节积压全部丢弃且未转发，不写已脱离控制的显示面。意外中断、辅助字节、奇偶错、坏前缀等均退役，无法复领。缺独立核验方时停扫，拒绝领取且不再读设备。
- 配置 12 个负例均拒绝。原设备候选同目录 q35 → pc → off → q35，部署模板分别为 663040 / 663040 / 662528 / 663040 B，首尾摘要一致。显式配置不含维护队列、VT 入口，设备对象不依赖串口/日志输出；关闭选项及普通编译对象保留原键盘和 VT。合并树账户文件 + 独占设备模板链接 676352 B（样例目标，非来宾签封镜像），含 `os_x86_installed_console_v1`、`os_log_handoff_scanout_v1`、`os_irq_exclusive_v1`、`os_console_source_v1`。

## 复核

在独立源树内执行，测试文件目录 host、输出目录 out 与源码目录同级；使用主仓文档要求的本地配套交叉工具。下列固定标识仅为**合成夹具**，不是实际机器授权。

```bash
export MRD_PS2_TARGET=q35:112233445566778899aabbccddeeff00:102030405060708090a0b0c0d0e0f000
flags=(REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 VERSION=dev PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1)
mkdir -p ../out
make -j2 "${flags[@]}" INSTALLED_PS2=1 build/installed-root/boot/{ps2,ps2-interrupts,ps2-log,ps2-irq,main,modules}.obj
make -j2 "${flags[@]}" INSTALLED_PS2=1 installed-root-base
bash ../host/run.sh
bash ../host/options.sh
# 与独立账户文件组合后
make -j2 -s "${flags[@]}" INSTALLED_LOGIN_FILES=1 INSTALLED_PS2=1 installed-root-base
```

## 关键片段与完整日志 SHA-256

- objects01 `ec22cbe98b185157a9ef79a204fb6b2de57cd38a94f10cd9499b2d7daa9822b2`：初版 6 对象编译通过。
- link01 `1171199d0a5c7a462600cc83220b2488ffd9bf5c049b5a9fe624ea7cd81a10e6`：初版部署模板链接通过。
- host01 `68efef857c4f1af603b7bb4d24aee8e739e084a583fe2f95a1d35864b96b179a`：**失败**，`loss 13 / check failed: line 151`。早期夹具将紧急显示移交后、仍持有两条 IRQ 的必要停扫排空也判作非法访问。修正夹具为只允许已持有的端口停扫、禁用后排空，并断言无转发，未放宽设备所有权要求。
- host02 `df1f2c9cd6caeae0b7c652194c2291bda15a0c715d2d688da1540bf2da3aa4b8`：修正夹具后通过，此后再收紧应答、状态和显示检查。
- host03 `ea6bd58550a62b7384714f50bd82ce53fe57439d9b0bf2308e14b93a3ba25960`：上述 488 项通过。例 `board=q35 home=0 holds=8 timeouts=8 revocations=8 task-loss=8 cancels=8 deposits=16 discards=16 pty-in=16 private-log-bytes=0 checks=25634`。
- options01 `df529e01963ef7053b150cdaeb27095169f61e8a5d41a3bf054e5761bc4e477e`：`PS2_CONFIG_PASS`。q35 `e597f12a7e1d7a1bb2365b844110d84635a1bb85c7bf0a97f00df0861ede816e`，pc `fe53ed5028c50f984bc2c0bc8d746f4d462f5762bedc45052c7a73f008e67740`，off `99e36fd03269cd21ff95d7f2de20765453afa506d2d403ca5f683108d465c47f`。
- combo01 `70ba1bdfdb9afd312cb04dcd54d3c162bcbcbab8c39c03da7ca09e4d29f7c555`：`COMBINED_PASS`，合并样例模板 `222e14a23c24083b49329eb70f605c2c96284b32cb68ad501641336a09cd0bfb`。
