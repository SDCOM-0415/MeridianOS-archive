# 3A-2 普通前台程序的限权单向 IPC（宿主）

2026-12-27，基线 `92ca1df3ca5c62110c02259aabcbc8b4d4882227`，本轮独立复核树 `1ce0c01bc161475c099a9ebb0169c4cecaedc17f`，主仓归档提交：`8b328733aedf6b536ba30abf233a9359a6414c47`。若随后另有合入，仅以下述源树为本次执行范围。未修改路线图勾选。

Linux x86-64 容器，GCC 14.2.0 -O2 + UBSan（遇错即停）及 Clang 19.1.7 -O2，Rust 1.85.1，LLD 19.1.7，e2fsprogs 1.47.2、sfdisk 2.41.5。无模拟器加速，未运行 QEMU，没有来宾截图。进程账本、普通会话、源自内核的调度/映射/IPC v1、真实 Shell 和 mrdargs 的 C 代码直接在宿主测试；HAL 以合成上下文模拟 CPU，登录后授权由测试提供方合成，不接收密码或真实凭据。输入仅为临时普通文件，不访问块设备。

## 构建

```sh
P="PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 EXT4_PROBE=1 INSTALLED_COMMAND=1"
for ipc in 0 1; do
  for out in 0 1; do
    make -j2 BUILD="$B" $P INSTALLED_COMMAND_IPC=$ipc INSTALLED_OUTPUT=$out installed-root-programs
  done
done
make -j1 native-mrdsh-command native-mrdsh-output native-mrdargs
```

四档复用一个独立构建目录，未启用的选项取默认 0。工具缓存逐文件核对 11/11。用 nm 检查策略登记/取消两个私有导出仅在 IPC 两档出现；与基线对比，原命令版 Shell、输出版 Shell 及普通 mrdargs 三件逐字节一致。无命令档单开 IPC、非法值 2 均按预期拒绝；默认计划未纳入 IPC。文档 14 处链接、围栏、git diff --check 与独立索引补丁重放通过。

```text
base kernel.base 669696 SHA256 ae0f5c964e5d2c35a94a7a20f9d5ee5322ffd06aee1ee5431ff5d9fa7fd9a22b
output kernel.base 677888 SHA256 5d75cbd0f1b9ea96a7646e8b8bd0694540fe7592f705bfd8879dd2fd7c633528
ipc kernel.base 675840 SHA256 00d94ad250fc9af687bb8aebbf04c9fab0a9c70902a4c0d1b324ea8073422e4a
pair kernel.base 685056 SHA256 6c5c919e56fe4ba29bbbfbd9ad74c1c797dec4f1e0e0c4ef55e1145ef3217f61
mrdsh-ipc 20480 SHA256 b1cafe48b2681390783eee2ef3158c3fa6ebd48d4e27320077eebd368e1ee824
mrdargs-ipc 5971 SHA256 2144beaf50d98678a8606a0af99532bd6948a87774fec1aca9fa8ef2d6888d96
```

## 宿主验证

联合档通过 manifest、pack、check-system、seal、verify-system，用 64 MiB 合成 GPT 文件分别放置 A（ROOT 内 /home）和 B（同文件上另一个 HOME 分区）。三个 ext4 都通过 e2fsck -fn，两表 sfdisk --verify 通过，运行前后 SHA256 相同。B 不是双物理盘。命令中的 QA 是独立宿主夹具，B 是上述构建目录，H 与 S 是临时结果目录；测试代码不在主仓。

```sh
B="$B" python3 "$QA/host/fixture.py" . "$H/fixtures"
bash "$QA/host/compile" "$H/host" "$B"
bash "$QA/host/link" "$H/host"
bash "$QA/run" "$H" "$H/results"
# S 复用 H 的合成输入和相同的 Rust 宿主对象，另链增补 C 夹具
bash "$QA/scoped/link" "$S/host"
CASES="RAW_ACCOUNT RAW_IDENTITY RAW_PTY_CHANGE RAW_RELOGIN RAW_RECV_TIMEOUT RAW_EMPTY RAW_SCOPE" bash "$QA/run" "$S" "$S/rerun"
```

基础 21 场景 × A/B × 两编译器 = 84/84；增补 7 场景同矩阵 28/28。每例校验工作栈及映射回收、主体池可再完整分配、退出队列和旧 PTY 已释放。普通 mrdargs 只写标准输出；mrdargs-ipc 显式委派新方向，等待取消不重启，回执 MRA1 长度 8，先 WAIT 后接收排空。队列深度 8、1–64 字节、跨页、收发阻塞截止与取消、关闭唤醒、退出未关闭、父方先退出、端点不足回滚、禁用策略与无 CHILDREN、HOME 方向及重定向隔离、陈旧号码、账户和 PTY 代次变化均作断言。服务或 HOME 控制通道不承载普通消息，未测试真实文件写入。

每组四条统计一致，摘录其中一份。expired 为该例局部的失效/权限断言计数，不是超时次数。

```text
MAIL case=OK starts=4 waits=4 sends=3 recvs=3 closed=3 expired=0 cancel=0 wake=0
MAIL case=WAIT_CANCEL starts=4 waits=4 sends=3 recvs=3 closed=3 expired=0 cancel=4 wake=0
MAIL case=RAW_DETACH starts=12 waits=12 sends=96 recvs=96 closed=12 expired=11 cancel=0 wake=0
MAIL case=RAW_RECV_CANCEL starts=1 waits=1 sends=8 recvs=8 closed=1 expired=1 cancel=1 wake=0
MAIL case=RAW_SEND_CANCEL starts=1 waits=1 sends=8 recvs=8 closed=1 expired=1 cancel=1 wake=0
MAIL case=RAW_EMPTY starts=1 waits=1 sends=0 recvs=0 closed=1 expired=0 cancel=0 wake=0
MAIL case=RAW_ACCOUNT starts=1 waits=0 sends=8 recvs=0 closed=0 expired=0 cancel=0 wake=0
MAIL case=RAW_RELOGIN starts=2 waits=2 sends=16 recvs=8 closed=1 expired=5 cancel=0 wake=0
MAIL case=RAW_RECV_TIMEOUT starts=1 waits=1 sends=8 recvs=8 closed=1 expired=1 cancel=0 wake=0
MAIL case=RAW_BLOCK_TIMEOUT starts=1 waits=1 sends=8 recvs=8 closed=1 expired=1 cancel=0 wake=0
MAIL case=RAW_SCOPE starts=1 waits=1 sends=8 recvs=8 closed=1 expired=9 cancel=0 wake=0
MAIL case=RAW_LIMIT starts=0 waits=0 sends=0 recvs=0 closed=0 expired=0 cancel=0 wake=0
PASS=84 FAIL=0
PASS=28 FAIL=0
```

## 异常和边界

- 增补首轮 24/28，RAW_RELOGIN 四项均在检查第二个会话的 HOME 方向时失败。原测试将 HOME 提供方已注册误作所有账户均获准；主仓 installed_output::pair 仅允许 1000:1000。修正夹具要求第二账户 1001:1001 两个 HOME 方向均为 0，同时重新独立核准普通子项 IPC，原委派、原收件和旧子项的发送号失效，未读数据不跨账户。主仓代码未改，增补全矩阵重跑通过。
- 早期独立候选（非本次源树）曾有裸机链接缺少 Rust core 格式化/切片断言符号及重绑定夹具中止；不把早期失败作为通过。恢复后重放当前补丁并在上述基线重新构建，重绑定四组和主矩阵均通过。重跑准备时外层查看日志命令 tail 参数错误，且首次检查时链接尚未结束；测试在两个宿主链接均成功后才启动。
- 默认未登记普通收件箱签发者。实际部署需要在首个进程发布前登记与已授权会话及卷视图匹配的策略，独立授权普通前台程序并重新封签。未验证 Legacy/UEFI 启动、真实普通用户登录、Ring 3 抢占恢复、跨重启持久化或通用 IPC 服务发现，不据此认定 S3-IPC 或整个 3A 验收通过。

## 日志 SHA256

仅保留摘要。final/results 与 more/rerun 为按文件名字典序拼接该套完整逐例日志后的 SHA256；run-plus 为修正夹具前的 24/28，run-rerun 为修正后 28/28。

```text
final/results 449287d5c09dbb9c5743bb42fd2aab0a80e2f0a45ad949603a8e743ff30eedb5
more/rerun 3a1e990065e8beaae9a41cae10aedef5c52e283c2619626f6fe848fd447833b1
audit.log 4d7c9dbb08bfb3228aaa0c5264b026b8de7168f7f835e0201e678abee37af45d
base.log 61a5be777e323b0e26e97d37f780b312db7714218ad05a93bd8462a7e640aa73
compile.log acdf733d9e3b33cb0c11b4b138d9840cfe0382d3a07def345895db55a57fdf5f
fixtures.log a76523457ac1bb10c7e95ab052b693739ec922c30344c4cd278add87150323e7
ipc.log 66bb1405a5705005f83024c0e27734d694104f8d6da6cbf2719998cd71a94840
link-plus.log f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d
link-rerun.log f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d
link.log f5ab7f9fb0ddc295ed8b21f7606763720804ec989aa3d2ff53a3820f50cdc65d
output.log c1c1f1e7f83cb20cab1e7dea518c6fd2c7ddaf963373ba1eb9c70f2dbeea956a
pair.log d34af2960f807a77a31d47c88e27260f28a64343327435274c7e02870e8105fc
run-plus.log cd8a228fd4a28855e90ea933e5235f6ab56fa2cbb1cd7859b293299210bec8a4
run-rerun.log d082d5829dabe1bedfadd984d14f227e560e5af29f570f78b2196137fe07944d
run.log 7c0d187132b369779b63d49bc7bc3714567376971ee8fc22107f0e5a1b54920a
early-link 508ea95923550cb416b73358020e14ec19710a408e8ebc68d7505854f9a9daad
early-rebind 248ee7ae6d830a51118551d1657b3d1ea5923069c00079f53ef52d032a4916d0
```
