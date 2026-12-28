# S3-INIT-1：区分等待服务创建时的取消与错误

2026-12-28，主仓基线 `1e41e406ac5ec16ba27d944cf2ddd121c15b9128`（树 `7eb1b1a240125e07407db95cef37cd91fd572bb3`），测试树 `4b6b2ed7475b8dde4ff76a708145b556bc5ffc62`。x86-64 Linux 隔离容器，GNU Make 4.4.1、GCC 14.2.0、Clang/LLD 19.1.7、Rust 1.85.1（UEFI、none 目标库）。固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 由主仓校验。未运行 QEMU 或真机，无加速与截图。

## 宿主检查

私有 `installed_children::spawn` 在创建等待非正常唤醒时可返回 `CANCELLED:0`。此次使用宿主进程内的传输替身，链接实际 `init.c` 和三项 SDK 源码，不执行目标 ELF。输入分两种：完整 354 B 参数入口、进程内已解码绑定。数字仅用于验证请求顺序，未登记任何服务、身份或认证提供者。以下每项在基线和测试树各执行一次，`TEST` 为归档的 `init-cancel.c`，`OUT` 为新的临时输出目录。

```sh
flags="-std=c17 -Wall -Wextra -Werror -pedantic -Isrc/user/init -Isdk/include"
files="src/user/init/init.c sdk/src/start_data.c sdk/src/start_pack.c sdk/src/bytes.c"
gcc $flags -O2 -fsanitize=undefined -fno-sanitize-recover=all $files "$TEST" -o "$OUT/gcc"
clang $flags -Oz -fno-builtin -mno-red-zone $files "$TEST" -o "$OUT/clang"
"$OUT/gcc" > "$OUT/gcc.log"
"$OUT/clang" > "$OUT/clang.log"
cmp "$OUT/gcc.log" "$OUT/clang.log"
```

- 基线两编译器各 640 次均有 **66 次错分**，程序按预期返回 1。36 次为 **ABI 合法形状** 的创建等待取消，期待取消（12），实际创建失败（8）；30 次为 **仅宿主注入的非法形状**，存活轮询 WAIT 返回 CANCELLED 并夹带非零值，期待等待错误（10），实际误报取消（12）。后者不表示正常内核会发出该回复。这些是测试矩阵中的分类次数，不是来宾故障频率。
- 修订后每编译器 640/640，退出 0。校验挂载、设备、登录三个创建位置；已取到 PID 的子项按逆序各一次停止、等待。未取到 PID 的失败请求不重试、不纳入回收；非零错误载荷不作为新 PID 或退出结果。创建、就绪接收、轮询中的非零 CANCELLED 分别为 8、9、10。原有成功启动、主动正常停止、提前退出、拒绝、无效 PID、时钟失效、停止失败与清理失败路径均按对应优先级保留。收尾 WAIT 的 RETRY 仅按原期限再等一次，未收取优先为 13（每编译器 198 次），不再停止尚被依赖的子项。
- 两编译器结果逐字节一致。修订前后逐条比较启动、就绪、停止与等待次数及预期，只上述 66 次的实际状态改变。代码不改变调度、等待期限、授权或撤销。

```text
before: runs=640 mismatches=66 spawn-cancel=36 wait-with-payload=30
after:  runs=640 mismatches=0 spawn-cancel=0 wait-with-payload=0
```

## 构建

```sh
base="-j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328"
first="PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1"
full="$first NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1
INSTALLED_AUTHORITY=1 PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 TRUST_RDSEED=1
INSTALLED_PS2=0 INSTALLED_COMMAND_POLICY=0 INSTALLED_COMMAND=1 INSTALLED_COMMAND_IPC=1
INSTALLED_OUTPUT=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1
INSTALLED_MONOTONIC=1"
make $base tools
make $base $full installed-root-programs native-init
make $base $first installed-root-programs
make $base all check iso usb
```

- 基线按组合档、首任务档、默认档顺序构建；原位修订后按首任务、组合、默认档逆向构建，再用无产物的干净测试树独立复建组合档。原始比较脚本全目录遍历，首次组合档比对失败：切档后多出较早首任务档的普通 mrdsh。核查其 SHA-256 与首任务档一致后改为按配置比对，并复核干净目录没有该文件，组合档其余所选文件、PE 和严格宿主工具与原位复建逐字节/哈希一致。不是切错 Shell。
- init 从 8377 B 变为 8401 B。两种配置仅 init 及固定其构建摘要的部署模板、严格工具改变；其他所选 ELF、早期镜像和 TTY 资源不变。未封装模板各一处 `.mrdroot`，逻辑 256 B、原始 512 B 均全零。所列摘要均为 SHA-256：

```text
30117a96b6f295aa85109066d0388cb46864f83534bdffec9fee9ccda06838fe  init (before)
c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3  init (after)
0d19aa07249d509e19aa4afa340867d6fe2eb0b50352ca9cf3c73515c391e2df  first kernel.base 621568 B
fa6cf2cc46d9160f6753c2325daac5b6f3635facf8c8f28285b7b112c5c4b79d  full kernel.base 719360 B
56796f839c58eeedc80b80c651b604de0f2b002455cb94171292a12253f6e28e  full mrd-installed-programs
```

- 两侧默认构建均通过 5 个宿主程序与 23 个 Python 用例。13 件默认产物 SHA-256 清单相同（普通与 Live 的 PE、PDB，BIOS、ISO、USB、两套 MBR、stage2、早期镜像及 virtio 测试盘）。
- 本项仅验证用户态 init 的进程内分类及构建。不涵盖独立部署核准、介质封装、双固件启动、挂载读超时根因、内核实际取消、真实用户态服务或登录，不作路线图勾选。

## 日志与摘要清单 SHA-256

初步复现另在 9a0100d69afee11bae4cf81d4938e141d0754970 上进行；其宿主对照结果、未封装产物清单及默认产物清单均与正式基线和对应修订一致，初步构建日志另标为 preliminary。

```text
7c2e08493fdb923389f1f1fbbcc5bb2bc21289fd54b62967e20a89fda06e4b3f  check-release.log
17ca9903c0527b472f419c3697e13ff21f0834367da7592812214a8c20856ce8  preliminary-check-release.log
9a2e3d8ef43af4df5b2f403651a72c45164aef486c0e42db39f86e0f7f479598  clang-after.log
a5a27e02d597fa1a6aad95764e15f7813f7acad33096d6524061925c1c4d11bd  clang-before.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  clean-tools.log
023fa9b88139365c1188d5179e229097b7393420d295780cbdf20a3de17a78a5  default-fixed.log
94c8e0fcf160d80f23772a4a33cddbbbe3936332154ea86882f501539e006161  preliminary-default-fixed.log
3952caa93223e8df551e253e367c6fc74a33420c9b2640bc972660472a3acbaa  default-fixed.sha
800f6f26b9b07bcd22fe9841cd5b9956fab81e02642045554fd03ac9952e76de  default-origin.log
c129af7ed96c9ac3a8f6414306c95c3d0bde407d1262657dbd165c7e6a7aedbc  preliminary-default-origin.log
3952caa93223e8df551e253e367c6fc74a33420c9b2640bc972660472a3acbaa  default-origin.sha
6744ccf4bb28f47a5baca73bb6a26f9dcb468c40efd1dc616c20e1fdaf38547d  first-fixed-pe.log
6fd61ca8618289777b667d3cfcfa734488751c8e5f21b918091d6622cea258f3  first-fixed.log
148620dfe5e39a28f9476bf8138e328a2daa9d139253477d1ef3a77464b83df3  preliminary-first-fixed.log
58b4e8b5851d2f8cd3263332241a1317bb4cfcd1adcaf7951188c963a137a8c2  first-origin-pe.log
5f0cda4a04fe5c1fdf8c35c4d0d6f96d13f3e4c08ee59a969f4a653ac5d894ed  first-origin.log
be3a202f5c0fe53ae7479a97602cbe1c1cfe8fd691d8f7d94512ad78c55de333  preliminary-first-origin.log
15e24460d91d399ba3c56aae25a2eb79b4c3e928764166d05d0c54dbabf1c90f  full-clean-pe.log
7c7fd076ddecf02cac4007af36f79b6e4c574219b9ba8f4b21e1965b97bb0a19  full-clean.log
d2f283e0d6152e3565d83e610f24968c922044f2e6d5e28eacf9ae628f95d295  full-fixed-pe.log
16863c47e502dcbd8c4f118fae93a04697cec37024f369f1e0acad8d771bc484  full-fixed.log
a374e9676a38bdbf2b079a5abc799c594bb06310c96371be25557a5705918c12  preliminary-full-fixed.log
92be2dae2805636dc8d7cfd7f49d7a726d48350138a35913dca6c07aab5ede68  full-origin-pe.log
ef50cf403402296edbe91edd4b7e295b1e4a317050ce077365f44b00fe5d67ab  full-origin.log
387d5ad654a535845e6ee390921a90761de35f1effea343d65fa7abfdc347f2a  preliminary-full-origin.log
9a2e3d8ef43af4df5b2f403651a72c45164aef486c0e42db39f86e0f7f479598  gcc-after.log
a5a27e02d597fa1a6aad95764e15f7813f7acad33096d6524061925c1c4d11bd  gcc-before.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  tools.log
```

发布复核：提交为 `6a17bb67914f6e2c55e27e25682e11e7c5308218`。在另外一个干净检出独立重跑 GCC+UBSan、Clang 各 640 例，修订前各 66 项错分，修订后均为零。同一目录先后构建默认 `all check`，宿主检查都通过，EFI、BIOS raw、受控 virtio 磁盘逐字节一致。另编带 `INSTALLED_DEFAULTS=1 INSTALLED_HOSTNAME=1 INSTALLED_MONOTONIC=1`、不带正式部署的标准流模板（636416 B，.mrdroot 逻辑 256 B、原始 512 B 全零），只算静态链接，不算真实服务启动。

```text
e67cb2b7711f8ee7df2e1b548afbbe310bb6112bc96b2ad8e03399cf0bc09671  .qa/template.log
576ccaade9dc359832a3fdf923d53eb013a5983fa9e40c2b797204e4de96f4fc  .qa/default-before.log
4b2656856b21174258eb72294f2c8768e0daf79ae50c5483cf48d0b767982b26  .qa/default-fixed.log
a5a27e02d597fa1a6aad95764e15f7813f7acad33096d6524061925c1c4d11bd  .qa/base-gcc.log
a5a27e02d597fa1a6aad95764e15f7813f7acad33096d6524061925c1c4d11bd  .qa/base-clang.log
9a2e3d8ef43af4df5b2f403651a72c45164aef486c0e42db39f86e0f7f479598  .qa/fixed-gcc.log
9a2e3d8ef43af4df5b2f403651a72c45164aef486c0e42db39f86e0f7f479598  .qa/fixed-clang.log
cf300e2769e57cd3fc6605e6849bea17ac5914dcadacaa50578d283aaa0b97fe  build/installed-root/kernel.base
fdda7f5be3a7c30b1c0891c21c4567a31a6111198d61e545c62e80e374b15bab  esp/EFI/BOOT/BOOTX64.EFI
8068002431d83b27d1e76b3c7b79e5249192b7c83060f325cc96221c03074520  meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
```
