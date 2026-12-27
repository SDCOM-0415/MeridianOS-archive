# 3A 子项：Shell 前台 CLOSE / WAIT 错误回复校验

2026-12-27。仅宿主端 ABI 及交叉构建。没有运行或签封来宾，没有 QEMU、截图、真实任务、账户、文件落盘或调度阻塞证据；没有修改路线图、内核、权限、认证、超时、成功结果语义或默认安装档。不能据此声称普通登录、进程抢占、真实 IPC、持续写入或阶段验收。

## 源码、候选和基线

- 已合入主仓 `a5ece7229277364488cd192d17f7727d487c9edb`，精确树 `22758dbd6511285757364ee27bebedca1926a3ab`。

- 正式 main：8242af2c884f334b4744bc40789c3d19cc45aead，树 5d22ac6f9a90b4710cbc918e01180a684bbe65f7；从其 Git 对象单独检出，不使用其他候选工作树或索引。
- 独立候选树 22758dbd6511285757364ee27bebedca1926a3ab，补丁 shell-reply.patch SHA-256 fcb0c8242b44f57d3f9531e18358fe1e2f1714ceb76d3a19b1069f4690342e2b。仅 src/user/shell/loop.c 与 src/user/shell/README.md，+15/-4。无需先合登录代理等候选。
- 先对干净基线执行 git apply --check，再应用、git diff --check。使用单独临时索引 read-tree HEAD、git apply --cached、git write-tree 核对上述树；原始检出 git apply --reverse --check 通过。另以未改动基线索引 checkout-index 导出，重新应用补丁和全新构建，四个 ELF 均与候选增量构建 cmp 一致。
- 锁定输入：AGENTS.md cb1005182b0e09ab565059831310a928df4ea1d7c26c4a74b53b31a6da8a4550，docs/roadmap.md bb9d64213040616f55932f3eadd3a93d55f9fd16662c83c863460968bdd3ac5e。

## 结论及控制流核对

1. docs/native-process-abi.md 与 src/kernel/native_abi.rs 的 os_native_reply_valid_v1 规定 D-028 v1 错误仅允许状态 1..16 且 value 为 0。按完整 64 位比较，不将含高位的返回值截断后看作合法状态。CLOSE 的 HANDLE、WAIT 的 CHILD 仅在满足形状时作为终止错误。原版以状态号直接判断，导致非法错误也可能提前处理下一个操作或符合自动重等判据。
2. 候选 loop.c:430–455 在清理原映像或 PID 之前拦下畸形错误，保留原操作并返回对应 PENDING + INVALID。成功创建后，尚待处理的输出和待收的 IPC 标记保留；本轮不继续读输入、接收 IPC、报告、发布或重复启动。原先创建失败的逆序清理仍先放弃暂存，再尝试关闭映像；重复关闭不再次放弃。库层仅可由拥有者继续同一会话，不能复制活动上下文。
3. 成功回复与错误回复有意分流。status=0 操作可能已消费结果，不能盲目重放。成功 WAIT 的退出字不合规时，原有 meridian_native_unpack_wait_v1 拒绝、清空本次待收 PID、命令协议错误 125、放弃暂存，收尾一次。成功 CLOSE 带无效返回值仍按已有 close_error=INVALID 收尾，不发布；若子项同时成功则命令值为 1。固定 IPC 档在有效零退出后收据缺失或不符，按既有协议报 125；这不是重取子结果或重启子项的指示。没有承诺异常队列必然能再次使用。
4. PID 范围：loop.c:330、366 的来源仅为原有非零、成功的 SPAWN 回复。WAIT 的返回值从不作为 PID；形状非法的错误回复不能替换、清除或添加 PID。Shell 无权自证 PID 归属；内核 installed_command.rs:309–351 在每轮按当前 leader、请求 PID、直接父子关系、command、权属与 native_bytes 校验，消费前复核已脱栈及回收。没有添加 PID 入口、IPC 授权或替代父子查验。
5. 错误收尾的下游是静态核对而非来宾实测。固定前台 program.c:177–186 仅对 WAIT_PENDING 且 RETRY / CANCELLED 继续；INVALID 诊断后返回 125，其他未处理的停止原因也返回 125。x86_64/mrdsh.S 入口返回后走 EXIT。进程退出的 process.rs:492–523 执行 detach 并将孤儿转交 SUPERVISOR。native_sessions.rs:104–131、installed_session.rs:95–106 的领袖撤销清除映像、撤销输出与 IPC；installed_output.rs:73–94 的 discard/fail 不把未完成事务当作提交。installed_session.rs:258–271 的监督轮询先调用 installed_command.rs:355 的 collect_orphans，仅由监督者接收已转交且脱栈的子项。未模拟这些真实调用。
6. 观察边界：未构造 WAS BLOCKED 或真实阻塞/唤醒，未调用内核派发、任务、进程创建或认证，未运行 program.c。宿主 retryable_invalid 仅按该前台的判据对返回状态归类。真实 wake 只在内核 PARK_WAKE 后记录，并须同时满足使用量切出、真实退出、回收和后续 IPC 等观察条件，见 installed_command.rs 与 installed_command_trace.rs。本记录不计入该验收。

## 宿主差分和回归

测试仅以不对应任何真实对象的整数标记进入 msh_run_v1 的待处理分支。原样链接用户循环、SDK、解析对象和独立 Rust 纯编解码器。操作回调只检查形状与顺序，无任何服务、身份、输入或输出内容；若出现 SPAWN 或 SEND 等非预期操作直接断言失败。各档针对共享循环的合成状态，不等于该编译档已经通过真实入口取得对应功能。固定命令的会话级映像关闭仍在独立 end()，未改动。

每个编译器各自得到下列结果，不把重复编译和配置数当作不同需求：

- GCC -O2 UBSan / Clang -Oz 各运行 stream、command、output、ipc 四档。前三档各 316 例，IPC 档 392 例，共 1340 例，含 1020 例非法非零错误、320 例已定义错误和 status=0 对照。各错误形状同时交纯 Rust 编解码器判定。未知状态和定义内状态搭配 0、1、2^32、UINT64_MAX；另覆盖高位非零、合法子进程最大退出码、故障、终止、错误退出字。
- 原版失败基准：非零错误中 51 例错误推进，另 918 例保留事务但错误明细不规范，51 例已按 INVALID 保留。54 例符合错误自动重等判据、3 例提前收取 IPC（为上述类别子集，不重复相加）。原版测试进程正常返回表示预期差异已复现，不代表原版通过。
- 候选：1020/1020 例返回相应 PENDING + INVALID，错误推进、错误明细、错误重等、提前收取均为 0。18 个合法自动重等判据保留。1275 例按相同操作连续两次暂停，再以合规的 HANDLE 或 CHILD 单次终止。480 例错误保留待处理写标记、240 例失败逆序清理只放弃一次、60 例保留 IPC 待收标记。
- 每档追加 60×60 对 CLOSE/WAIT 非法错误组合，各配 5 种最终退出字，共 18,000 条抽象序列。每条先暂停 CLOSE，再成功 CLOSE 并暂停 WAIT，再以合法取消和重试复核不重复关闭，最后接收一次退出字。每档 108,000 次纯形状核对，36,000 次非法回复保留，36,000 次合法重等判据，18,000 次只结算一次；其中 7,200 条损坏成功字均为协议错误 125，暂存只放弃一次。
- IPC 档追加 29 条无效或缺失收据的负向路径。29/29 非法 WAIT 没有提前收取；之后在抽象有效退出字下，所有缺失/无效收据均令本条命令为协议错误 125，未重取退出结果、未读取下一行。只核对计数和状态，不提供、读取或记录消息内容，不证明 IPC 已通。

## 构建和复核命令

Linux x86-64，GCC 14.2.0、Clang/LLD 19.1.7、Rust 1.85.1、GNU Make 4.4.1、Python 3.13.5。使用既有 x86_64-unknown-none 交叉构建配置（本地目标包装器 SHA-256 95d6737834eb18b2bab5b92e33eb3fc7ad76cfa78799a10a61a569c1d71a4901），宿主校验器使用原生 rustc。以下在相互独立的正式基线及候选副本根目录执行，TEST_DIR 仅指包含 check.c、sequence.c、mail.c、replay.sh 的外部测试目录；不将这些文件放入主仓。

~~~bash
git diff --check
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 RUSTC="$TARGET_RUST" \
    native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc
sha256sum build/native-mrdsh{,-command,-output,-ipc}/mrdsh
# 原始基线使用 prior（断言原版差异），候选使用 fixed（断言修订后行为）
bash "$TEST_DIR/replay.sh" fixed
~~~

replay.sh 原样列出编译参数：rustc --edition=2021 --crate-type=lib --emit=obj -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes 用于 src/kernel/native_abi.rs；C17 使用 -Wall -Wextra -Werror -no-pie，GCC 为 -O2 -fsanitize=undefined -fno-sanitize-recover=all -fno-omit-frame-pointer，Clang 为 -Oz。仅运行宿主测试程序，不运行目标 ELF。四个 ELF 还核对 ELF64 小端 x86-64 ET_EXEC、3 个 4096 对齐 PT_LOAD、R/RX/RW 顺序、RW 文件大小 0、工作区不超过 5 页、原文件不超过 65536 字节。

## ELF 对照

四档文件大小均未变化。所有 SHA-256 已发生变化，部署时必须按新文件重建并审核绑定；未签封，不能复用已有部署签封或摘要。

~~~text
原版
c7e1df58599f7c8972e01ae46937c4c7749d937ef453a97a0b42ea9dd874f11a  build/native-mrdsh/mrdsh
 bytes 16384 rx 9981 fill 2307
26f12602208084de7a02d5f9c287434b7609fb9a3c3c50d6b813b969a8bdbd65  build/native-mrdsh-command/mrdsh
 bytes 16384 rx 10573 fill 1715
6972009ea7c9bb46bbe8e875059ea7e60bac7d3b6863ad23ef878151d493a415  build/native-mrdsh-output/mrdsh
 bytes 16384 rx 11581 fill 707
b1cafe48b2681390783eee2ef3158c3fa6ebd48d4e27320077eebd368e1ee824  build/native-mrdsh-ipc/mrdsh
 bytes 20480 rx 12733 fill 3651

候选
26d9db8765a8a59f3f8ea10a2bd81b738c3b97232ca14443826d5d17d3135906  build/native-mrdsh/mrdsh
 bytes 16384 rx 9981 fill 2307
565d9c1eebcfaa8cf3c887a62c879032f024bf80aaa6023e102266b0f4a43a6b  build/native-mrdsh-command/mrdsh
 bytes 16384 rx 10589 fill 1699
11770e0ee4177568419e486c7b1ff2bb04dda9741310e565aac31b78821b8c69  build/native-mrdsh-output/mrdsh
 bytes 16384 rx 11565 fill 723
dec5987a807c20fe398222d1ed49bb131e8f4becc77ddacda40409b7a771de64  build/native-mrdsh-ipc/mrdsh
 bytes 20480 rx 12685 fill 3699
~~~

## 可复现文件和完整原始日志的 SHA-256

仅保留关键结论和全量日志的散列，不归档全量日志、二进制、打包文件或本地构建路径。两次干净构建的编译命令日志相同并不代表输入文件相同，实际 ELF 摘要见上。

~~~text
e19704107c02e8b3289203870929c6c2d751006ee360ee775a540ed420d78ba9  h/check.c
92a0ba7695da93fe2e6ff0dc80747ec8099bb428117bb1f39c1cb1cd48abce36  h/sequence.c
7a74a5dc6c6bd5595cca36fd064a58baa100412ecb9de58643c6d6308b30cffb  h/mail.c
f5cd1ac57c230c244c334b4e878860e49caf1717e4b93b2d843af33ed0a951a5  h/replay.sh
a5e34898dbbbc616d1497a8c048e912cd1f20011c39d5cfdc6e0512040d53b34  log/prior-make.log
cd5484af7f432bb9ce3aab69550346fb7e7a53bac61d73dbf9908cae74916ae6  log/prior-elf.log
350ce8ce138606a5ed2b2bc6934600688ff3d2a81e065dcb58ca0ce2934a2aa2  log/prior-model.log
8534d7c82a3feb6ba4b87880dc177890150b6694341792f1a2e5ef31b30f8d23  log/fixed-make.log
f4f563795ca3910936c26b26afe3e4a2a43651b6c41e7201cf5348c634e29b64  log/fixed-elf.log
3ca150ba6a5ce6584ffdc7d4a1b18c89ddc38e780f70bdcabd82c4313418a9bd  log/fixed-model.log
18fa8ece7c1df9ce7062f1484bced7375e9315aac4eb7d2482943a8b8dfe7de0  log/fixed-chain.log
7cf41d4500cd33555f59cf835098d762932e168cba578e868c933944e6bb4745  log/fixed-receipt.log
a5e34898dbbbc616d1497a8c048e912cd1f20011c39d5cfdc6e0512040d53b34  log/clean-make.log
f4f563795ca3910936c26b26afe3e4a2a43651b6c41e7201cf5348c634e29b64  log/clean-elf.log
a08c165a8d27c52b298e79acd9540c6e641115d87cfec8014b7f1259cd518c9a  log/reading.log
00970cb0d21bfc0dd6cb9c6e0a3f5d6033eda7aa69dd51d57f624afb85d01098  log/final-check.log
1a9ac5bde07755a9461c128a75f8dc3ce755b0e0fbcdc1167b570456623e7b9b  log/clean-replay.log
~~~

纯净候选副本以独立 replay.sh 复跑 18 次宿主程序，结果与三份候选验证日志依次拼接后逐字节相同。

## 独立复验与默认档范围

从官方基线再做一份干净源码树，核对补丁 SHA 与候选树；独立编译 ABI 编解码器、四种 Shell ELF 和原版/候选两套 GCC+UBSan/Clang 宿主程序，四档结果同上。`make -j2 all check` 五个 C 宿主程序及 23 个 Python 用例通过；固定工具的 11 个摘要逐一复验。默认维护 EFI 和 BIOS 与前一已双固件验过的 `8242af2` 构建相比，只在 `RSDS` GUID 中各差八字节，合成 Virtio 盘逐字节一样。默认档未运行第二次 QEMU，因为执行内容没有变化；这不代替安装档重新签封、真实运行与验证。

```text
f4f563795ca3910936c26b26afe3e4a2a43651b6c41e7201cf5348c634e29b64  log/root-fixed-build.log
3ca150ba6a5ce6584ffdc7d4a1b18c89ddc38e780f70bdcabd82c4313418a9bd  log/root-fixed-model.log
cd5484af7f432bb9ce3aab69550346fb7e7a53bac61d73dbf9908cae74916ae6  log/root-prior-build.log
350ce8ce138606a5ed2b2bc6934600688ff3d2a81e065dcb58ca0ce2934a2aa2  log/root-prior-model.log
f39641f63fcf949167a0b1d83067fc32f9c9cabb7566074a8b6ad3c1d577caed  build/esp/EFI/BOOT/BOOTX64.EFI
7290cf2987b2cc95941edbd6fd3620f9aa41935cf7eae8ba0a92887720abe08b  build/meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  build/virtio-test.img
afa0d681c46b56a27caa07c4913373cf4189d3c210c6791676e249ff78297c00  root-default.log
```
