# 挂载／设备服务：有限期空接收的同轮复核

2026-12-27，x86-64 Debian 13 隔离宿主，Rust 1.85.1、GCC 14.2.0 + UBSan、Clang/LLVM 19.1.7、NASM 2.16.03。**宿主联测与离线链接记录，候选未合入。** 未运行 QEMU 或真机，无来宾截图。不能由此认定真实启动的首个 READ 超时根因已解决。

- 主仓基线 `a5ece7229277364488cd192d17f7727d487c9edb`，tree `22758dbd6511285757364ee27bebedca1926a3ab`。
- 旧候选在同一基线复放后的 tree `b4eafbb8cd2cae641bf2457cba32c27529cab27f`；修订候选 tree `0d4aee79168f0bf91e4ecb53a43857d9059ac568`，补丁 SHA-256 `1f01c22269c4945247b235e8abf1a3fcb78318fbd063f8f5c5a8283f4666bb0c`。只改 `src/kernel/installed_child_io.rs` 与 `docs/installed-init.md`，完整索引检查通过。

## 修订与主要结果

已有候选让有限期空接收保留原停泊，避免反复入队挤占真实请求。本轮补上首次空答复到 VFS 归还之间的同轮复核：在原绝对期限、权限、挂载代次、接收区等已经变化时，不再多挂一轮；已绑定接收缺少 VFS 成功返回时拒绝。init 的本地预绑定空检查仍允许，但不授予绑定。每轮仍只处理最早一个待答请求；对端 SEND 尝试只触发重查，不是送达；零期限、登录控制、READ/BIND 与权限不变。

实际 Rust Registry、IPC 和 D-028 编解码连接真实 C mountd/deviced 宿主对象。夹具模拟时钟、硬件、存储回调、任务与身份发放、地址空间及调度。A/B 是两种模拟卷布局，不是双固件。每编译器 × 每角色 × 每布局：基线 53/53，旧候选 244/244，新候选 244/244。旧树各有一条 Clang 条件触发宿主夹具 3 秒看门狗，使用同一可执行文件、同一限制单独复跑通过；新候选无失败，没有放宽产品超时。独立检出复跑 GCC+UBSan/mountd 与 Clang/deviced，各覆盖 A/B：两档各为基线 106/106、旧候选及修订 488/488，与主矩阵重叠，不相加。

另以真实 C init、mountd、deviced 同场模拟创建和 WAIT，每树每编译器 48/48。在两个服务各 READY 一次后、登录服务创建前显式发 STOP；先停设备后停挂载，两者都返回 0，init 返回预期的取消码 12。这不是登录，也不代表实际启动完成。对 32 轮连续无数据，基线入选／空唤醒各 32 次，旧与修订候选均入选 1 次、空唤醒 0 次；存储轮询仍 32 次，无新增模型介质采样。

```text
park  VFS-return deadline-expired:  still parked
new   VFS-return deadline-expired:  wake, TIMEOUT
park  bound VFS return unconfirmed: still parked
new   bound VFS return unconfirmed: wake, DENIED
new   C init cancel=12 spawned=2 stopped_mask=3 joined_mask=3 samples=8
```

## 复核命令与产物

隔离副本宿主夹具按各树运行 `bash qa/prepare` 和 `bash qa/batch independent base-gcc-mountd park-gcc-mountd new-gcc-mountd base-clang-deviced park-clang-deviced new-clang-deviced`，逐组要求零失败。七档 x86_64 UEFI 对象交叉编译，data、BSS、未定义符号不变；两档非安装模式去 COFF 时间戳后字节相同。

修订树 `make -j2 check`：5 个 C 宿主检查、23 个 Python 检查通过。使用匹配 Rust freestanding 目标工具链串行链接独立部署模板：

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 \
  PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 INSTALLED_COMMAND=1 installed-root-programs
```

未封签的 6 节 PE32+ SHA-256 `ea1b1f0513c81b2ab1682e929f8ff651953c9bc23d634bb3312b1c457f8f568a`；命令 Shell SHA-256 `565d9c1eebcfaa8cf3c887a62c879032f024bf80aaa6023e102266b0f4a43a6b`，与基线一致。当前正式路径缺少真正的凭据提供方登记；宿主替身不能作为来宾授权。实测须用同树、同版本程序集的独立授权与新封装。没有验收真实根卷服务启动、普通登录、原生子进程或重启读回；不勾路线图。

仅存原始日志 SHA-256：

```text
0f933fedb3ede40c5356f8970e5c4639f06a00d0dacdff1eacd411553db72e50  make-check
f4e8fcda14416d5f11faa95246e9d90772c079ab6f88b06e8ce9d5a2b4d57909  installed-template-link
ede914f4057f9f3efe722d9e461493f5f1fb472821232329318e616344b63372  independent-base-gcc-mountd
5d5aa730484ec04439d72ecceaf40bb8be0760a138414e1c6e9e7adefd1462f7  independent-park-gcc-mountd
f6711d922f671e566a0e9211357f56af5e87ee9c986b2f8d7305f85a5a32cfec  independent-new-gcc-mountd
b245933fcd69f59627f70149eb8cec2d8f5a35fc28df4bfed102c276659b90c3  independent-base-clang-deviced
f36465fa499038fd54ef88b147fef735bcdcc36267731485a73f41ef50ffd686  independent-park-clang-deviced
09631880a55c7f4b6030991ad155e4e7a6952943f8bd80f38aaefac805cc2018  independent-new-clang-deviced
9e0b987a699bb68413b522b44941aa64118f12c9fab0e9dc4ae9c792a1ee350d  matrix-audit
8f6a49e05d7f54324766187afc58cc241bb05ef8fb49e2ffca5403fb0726f608  combined-new-clang
e15f900a30ae806eb54b96d66a9977384b61b576e7437d62fab2fac77d56e29a  combined-new-gcc
```
