# S3-INIT：服务映像借用前的周期观察让行

- 日期：2026-12-28（UTC+8）。主仓：`f53b46e3a85604e1f8202cef5cfa6f43b01f2720`。原始基线 `22b7268bad8e94e8b3c6c0157c47ecfe75ab0e0e`，候选树 `062b5fa03df4a223dd8c2507abbbc81d1c628f16`。
- 范围：宿主 x86-64 Linux 容器；Rust 1.85.1、Clang/LLD 19.1.7；无虚拟化、来宾、真实介质或签发输入。只编译未封装模板，不生成授权、不调用部署服务。没有图形输出或截图。
- 对比：旧控制台只为 logind 创建前的 mountd 周期 READ 让行。新增 deviced 创建前的 mountd，以及 logind 创建前的 deviced；同一创建仍合计至多四轮，保持原 FIFO、期限、身份复核和停止规则。只有此前已在队列中的相应周期 READ 能建立提示。

## 宿主时序

从候选主仓根目录执行（`TEST_DIR` 指向本记录目录）：

```sh
TMPDIR=$(mktemp -d)
for level in 0 s 3; do
  MRD_SRC="$PWD" rustc --edition=2021 -D warnings -C opt-level="$level" -C overflow-checks=yes \
    "$TEST_DIR/loan_wait.rs" -o "$TMPDIR/loan_wait-$level"
  "$TMPDIR/loan_wait-$level"
done
```

直接包含生产文件 `src/kernel/installed_loan_wait.rs`。测试只提供无权限的时钟、队列元数据、完成类别与撤回事件，不创建真实授权或模拟通过准入。三档各自结论：

```text
admission combinations=540
deadline, retirement and wrong completion cases=951
event traces=26244 deferred FIFO passes=69228 maximum=4
dual per-role receipt/retirement/expiry scenarios=6
PASS: host scheduling hints only; no deployed service or I/O
```

包含：创建目标与就绪掩码组合；零/过大期限、到期、余量一周期边界；原流水号/代次丢失、角色长度、错误与重复结果；两个依赖单独撤回、到期与退场；四轮九类事件组合，验证截止不重算、完全没有在途提示时不取时、不让行、已结束提示不会由迟到结果恢复。计数是合成时序，不是进程数或实测启动时长。

原读完整交付后进入 `StopPoll`，仅一次零期限停止轮询得到空结果（`AGAIN` 且值为零）才进入 `Clock`。这两阶段即便 FIFO 此刻空闲，也可为等待原工作者恢复而用掉余下轮次；没有新提示，原工作者取时即解除。它与创建时完全没有合格 READ、直接借用的情况不同。

## 构建及源码核对

分别从上述基线与候选的全新目录开始，顺序执行以下目标；编译器选择按仓库所需平台提供对应 sysroot：

```sh
build() { make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 "$@" installed-root-programs; }
profile() { build PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 "$@"; }
build uefi
profile
profile INSTALLED_AUTHORITY=1
profile INSTALLED_AUTHORITY=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_MOUNT_PERIODIC_TRACE=1
```

基线和候选四档都通过。默认档比较普通 UEFI、早期镜像、五程序、部署模板和配套工具，共 9 项 SHA-256 全部一致。另三档早期镜像与五程序各 6 项不变，进程对象、部署模板及固定其摘要的严格工具变化符合预期；部署需重新独立核准。最后双观测开关档两套模板的 .mrdroot 均为逻辑 256 B、原始 512 B 全零。使用 git diff --cached --check、补丁双向 git apply --check、git write-tree、sha256sum、Python 源文件区段/相对链接路径比对和 PE 节表读取复核；文档 228 个本地链接路径存在。

静态容量：最多 2 项只读提示共用 4 轮；不新增请求槽或栈预算。仅在 x86-64 Linux 宿主使用 `rustc --edition=2021 -D warnings -C opt-level=s` 与 `std::mem::size_of` 比较原五字段 `Option<Drain>` 布局和生产 `Wait`，48 B → 88 B；不是来宾实测或整个账本大小。显式三档模板文件分别增加 1536、1024、1536 B，默认档差异 0 B。

```text
default equal artifacts 9 kernel.base 559104 => 559104 sha256 59fb897c5650f9849f51f1fc93cdd371405e97a6cf7c12a5274694dba2b9e5f4
private equal artifacts 6 kernel.base 624128 => 625664 sha256 6027e212bef82cda59b49f13e6de569a8b18cf9e6f3a91798fe163c339db7ba7
authority equal artifacts 6 kernel.base 648192 => 649216 sha256 40fe288a59df30254fb8620b2ee078ef6213e93dab60223b4bd2001955b19e74
trace equal artifacts 6 kernel.base 651264 => 652800 sha256 0c55076139b20503ed4010f41e8faa9be9a0bb33a0ab5dd547c3c51bbb79d38a
```

- 源码核对：先 `demand` 验证真实创建请求，返回后仍只进入一次 `io::poll`。待答项仍以最小流水号选取；新模块不持有进程、授权或缓冲区，不接触存储及派发，不创建或重放请求。取消、解绑、该工作者取时只解除本角色提示。这些接线与授权条件是源码/编译检查，不是宿主实际运行部署进程。
- 限制：未执行来宾或 QEMU，未验证真实启动、服务就绪、根卷读盘、历史超时是否消除或登录。未验收路线图条目。贴近截止时仍可能超时。

## 全量日志 SHA-256

```text
fde4f82ab62ceb5fce06ffe6e539946abe53fd3b75f38b561e71bbbf7abecdb5  base-authority.log
0f1f15b7a85490ed69aad3d2e07cd4fe5f9e1e4f20bc432410f6ab27c0fb7209  base-default.log
08e8f652a3f60e792556c162537a98e515b925496398e8ec1601bfebd79d6e39  base-matrix.log
bcb6ebc66156439f86fa11db87603be0b86a917a841683e27677e337e8132868  base-private.log
db47513360e12c6e59a52e5723c429294fcfde7ce86538c4debd5ad79d3a99af  base-trace.log
f0cf1706d655e9b21519aa58538bb88871766d374dd726855763842eefdc700c  host.log
13c620634c74503e97c8f80872242888fbc99a4a596a02f8c520943784fd0ef4  src-authority.log
a9a9663cd4552bf9dd3b92971f61924d74b0951075ca0c929dd3bfef02e2ff9c  src-default.log
3b27f3ab4663f776cd41f155cb4ced595fcb9be9bb8d4de2ae80c0a66fef10d0  src-matrix.log
159a66f8c2b90009ee9ac5d5790db6ae59816af11c902fe8a6ecfb9da4fd6d76  src-private.log
8cce8193dd7c77adbe0baa46f6af9f17e8cff35f52f1243abb983f06d9b8d8d6  src-trace.log
24ec01e3d35ecb977ab1744aef057320dc6a9bbc643713fd3ced5d37b5a61fb5  verify.log
c76949413b1d60a3fb81f65cccd6c40f1ed3f6c09fda3c0b74474bbd33a031e7  sizes.log
```

根代理独立检出并复核 Git 树，再运行全部三档宿主时序；完整输出 SHA-256 与表中 host.log 一致。
