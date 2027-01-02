# 独立 HOME 首次只读接线：宿主和交叉构建

北京时间 2027-01-03，`ed533e2a091e13dd6cd49d516c398b361ebc1e9c`，Git 树 `2f255b4ad9ae5eadb4de77f36d695e1665e28f68`。仅独立编译档：双设备原守卫持续独占；本次 ROOT_B 用原 D-029/MRDSYS 路径建立一次封存；HOME 检查时仅借其第 0 页（两次）并核对 UUID、超级块、校验和与精确几何，最后用原封存复核 ROOT。单次观察对象不能授予挂载或权限。超时/撤销、队列变化、盘与源别名、短读/校验失败均关闭原观察，不换盘，不写入、刷盘或回放。

## 验证

- Rust 1.85.1，Linux 普通文件构造两份明确合成 ext4；Debian 签名校验过的 e2fsprogs 1.47.2。ROOT 为无日志 64 MiB（原已确认的合成 MRDSYS 与五程序，空 `/home` 与 `/root`），HOME 为 64 MiB EXT_ATTR + 内部日志。另一份 32 MiB HOME 使用同 UUID 作为范围拒绝例；一份含额外正常文件的 HOME 用于证明内容不被纳入身份。所有镜像先 `e2fsck -fn`，只是制备普通文件，不接触磁盘设备。
- 原 Rust guard 和实际 ext4 检查链接到宿主模拟双设备桥；桥的观测读头从完整普通文件取页，Root seal SHA-256 走 OpenSSL 标准库；不是设备实测。以原驱动每次两盘 GPT（包括 HOME 标记）11 次读的口径扣预算，-O0/O2 各 19，**38/38**。正常与初始反序能过，已存在不同 HOME 文件内容能过；不同 UUID、缩小卷、坏 CRC、短读、错 GPT、错误引导记录、同核准对象、两盘别名、共用队列代次、队列变化、已读后的 GPT 失败和撤销均拒；重新观察时 ROOT 页变化、换序或失效均退役；第二锁不能取得时归还第一锁；同启动第二次 open 均拒，验证 HOME→ROOT→owner 的释放顺序。检查阶段没有写/刷盘入口，也不读 HOME 正文。
- 示例：正常两次观察 ROOT 读取 1017 页、HOME 4 页；宿主每个独立窗口依模拟 GPT 开销计数峰值 446/512（不是实机时延或真实 I/O 数）。ROOT 内容变化例在复核中拒绝；HOME 比较只保留身份。
- x86_64-unknown-uefi 新库与旧普通、owner、admission 读侧四配置交叉编译通过。真 C Virtio 只读对象用 `OS_INSTALLED_PAIR_REVIEW/SYSTEM/ENTRY/WATCH=1`（并保持 `OS_SHELL_INSTALLER=0`，早期 ELF、工具与探盘开关符合原限制），admission 0/1 均产出 step/visit/inventory/links。新 Rust 读库不导出四个普通部署入口；错误组合编译必须失败。普通 `make all check` 通过，23 Python 测试通过；框架的假固件输出不是实际执行。
- 预检失败记录：新 guard 初次移位的导入写法、旧档未用 import、以及仅指定 REVIEW 但未关闭默认安装器均被编译或原有编译门拒绝；修正后复跑。源码只读安全复核确认无 HOME 写入／刷盘，旧 guard 的顺序未改变，额外入口及混编门已回收。

## 重放与范围

在独立空目录复制本报告同目录的脚本，提供已按 D-029 工具核对的**合成** `MERIDIAN_CHECKED_STAGE`（包含 `root/` 及合成 `installed-root.v1`；可用前期开发验证记录的 MRDSYS 制备步骤，不带账号、收据或实际部署介质），经签名核对的临时工具目录 `MERIDIAN_E2FS_TOOLS`。运行 `python3 fixtures.py`；另复制该次 `home.ext4` 为 `home-mutated.ext4`，仅向私有文件镜像放入合成文本 `/fixture.txt` 后 `e2fsck -fn`。设置 `MERIDIAN_SRC` 为本提交的干净检出，Rust 与 host libcrypto 可用后运行 `bash matrix.sh`。测试脚本使用真实源代码路径，从未登记生产持有者。

未从真实启动入口调用该库，**未启动 QEMU**，因此无来宾截图。没有实际 HOME 挂载、登录、会话、持久写入或重启读回；历史首读超时也未因此定位。后续须在独立受信启动接入真实双设备所有者，再做双固件只读验收；不能把宿主模拟冒充它。

## 完整日志 SHA-256

```text
ed85c80762bc5ba20e937ed656746c084a9746a66abd4d93201f67cbe2569319  fixtures.log
76c7cf36377f68d48aa86a3a5ca44a2edcf9bbc120c1f138e91b8336a1023892  mutated-fsck.log
1d914aa57ca1270ec1483b6e637379c674856c9da0944cc9b78af52ae79a4fc6  final-host.log
d309811545d9112242498f5978f9419faf778d5c6fe4725ea701dbbe83caeb87  final-cross.log
f16bf800f115b7fb2a052af33996cf589a272f596c281652b380a916038d954f  driver-macro-fail.log
b606c34f1afaf1e802d8c6d22a9ed09a1185bdc86f57ad81ed2da984566ac5e4  final-driver.log
9092d5bc36f4978216b0e922b918fc3c465059ab4256e7bbc90c3ce7c4e817c8  make-all-check.log
87cff55988a6460fb242d59de5353805034742b63b55b4c750c3a29dbc218095  cross/denied.log
cd0d8a6ac87128a627b1811a90d1e2c385b52876207ac61af5f3f21460160845  cross/writer-denied.log
```
