# 3A-3 双盘：一次性只读启动槽与撤销

主仓：`733b04733c24b0042c12ea97b092a661849274ad`。受测基线 `fe4dbe8fe577ee9a68618faa916c6f2cb96e2b47`（tree `34dcb5917e8d74418ea99d5b907199a070c72afc`）；受测候选 tree `61cae4f25a570d51a3d0fae201fc775083d6c925`。

2026-12-27 UTC，隔离 x86-64 Linux 云端容器。Rust 1.85.1、GCC 14.2.0、Clang/LLVM 19.1.7、e2fsprogs 1.47.2。仅宿主内存介质及 x86_64-unknown-uefi COFF 试链，无 QEMU、硬件加速、真实磁盘、账户、密码或截图。

**结果：** 仅验证默认关闭的启动槽、独立核准借用及原队列复验。两种编译档各通过 1651 例，零写入、零刷盘。实际排他所有者、独立核准签发方仍由测试夹具代替；不能据此认定物理独占、根挂载、服务启动、用户登录或文件持久化。不改变路线图状态。

## 复核方法

在基线展开后的独立工作目录，按 `docs/home-pair.md` 的独立复核档编译。只在 `meridian_provider` 加 `--cfg os_home_pair_owner`。下列为本次使用的临时宿主夹具命令；不将脚本或产物放入主仓。

```sh
bash ../qa/fixtures
bash ../qa/build
bash ../qa/cross
bash ../qa/host
bash ../qa/lifecycle
bash ../qa/late
bash ../qa/compat
bash ../qa/guards
bash ../qa/check
```

- Rust 参数：`--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1`。实现原双盘记录、GPT、ext4、MRDSYS、Virtio 与部署读者的源码均来自受测树。C17 使用 `-Wall -Wextra -Werror -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_PAIR_WATCH=1 -DOS_INSTALLED_PAIR_ENTRY=1 -DOS_INSTALLED_PAIR_SYSTEM=1`；GCC 加 `-O2 -fsanitize=undefined -fno-sanitize-recover=all`，Clang 加 `-Oz`。
- 造盘前固定期望的布局 B、队列身份、部署记录与八个合成正文，MRDSYS SHA-256 `57b86c144cd3eb01332270ed408ebb0b3201bdef5bbaca11deb516154cd2f8fa`。以匿名内存文件及 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4` 制备系统盘和 HOME，`debugfs` 填入合成目录及正文，`e2fsck -fn` 只读复核。每盘 131072 扇区，数据分区第 5 槽、LBA 2048、6144 块。模拟控制器、DMA、时间、受保护引导边界和独立设备所有者。读数不含每例驱动初始化的两次读取。
- 测试进程每次只模拟一次启动。变换控制器顺序、ESP 有无和介质初始计数。检查重复预留、重复发布、空闲撤销、已发布撤销、显式交还、预算到期及丢弃；记录实际锁和所有者释放顺序、次数。启动槽撤销只置标记，不提前释放现持有的锁。
- 每个核准点单独撤销一次；另在指定边界替换 14 类核准字段。检查撤销后无新读取，原读者不复活。单独在全部数据返回之后、交付之前的最后一次模拟 PCI 采样切换介质计数或队列代次，两种盘序、两台设备、初次发布及续读分别覆盖；首次拒发，续读交付为空且整个目标清零。另复核首次输入无效后以有效输入重试仍拒绝。
- 关闭新档时，在宿主及 UEFI 目标分别对比基线的默认分区库和原独立双盘复核库，两组各两份汇编逐字节相同。原单盘、双盘、观察、日志与回调库元数据编译通过。每目标 9 个无效配置及 1 次直接调用旧打开入口均按预期拒编。使用 `clang --target=x86_64-pc-win32-coff` 和 `lld-link /nodefaultlib /noentry /dll /opt:ref /export:check_preflight_v1` 试链，保留 13 项平台及 4 项外部所有者导入，不引入宿主 memcmp、panic、挂载、写事务或登录依赖；未执行该试链产物。

## 关键日志

```text
GCC + UBSan / Clang -Oz 每档分别：
checked open reads=352 polls=715 continuation reads=258 polls=522 eight body copies
lifecycle 1633: refused=897 retired=704 valid=12 invalid=8 pending=8 dropped=4
lifecycle reads=494566 polls=1006051 revocation=1237 supersession=252 binding=96 main=48
late 18: refused=8 retired=8 invalid=2 reads=7696
total 1651 reads=502262 writes=0 flushes=0
PASS independent index replay
PASS documentation links 32
```

宿主冒烟使用的成功样例未额外累计。以下完整日志每项均通过；拒绝项为预期结果：

```text
feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f  build-1.log
c262c1e8ccfd918099d7b233084ed7b7c92c30fe561f7414bd25882ca9257618  check-1.log
6a65542a3fd5c5258bbf88dee2a72333681aea6f1fb7cfef8adc266ebb7e5891  compat-1.log
8347e6814ce4d5f9afc18b10abdeb5ee6007dae8e2216548bdf6b8204148c357  cross-1.log
f427dd0f73ba47cd30d14092d11cc4bf57a2f4e6b3770cfdadcf365f073e7b21  fixtures-1.log
4285680ee8bebc79a9fb6b2085756696133fa87c6acbf3890cc06b8960f0890e  guards-1.log
ff19c98e564f245c14771c26706509aad1f87644f37b38311843c95ebd86f714  host-1.log
525914764e5d2361a5f36849756752432378b31972689e4ffb751d0f307f329a  late-1.log
e2083e8a5005f4f8371f0843917f468f181797c0c36a404bbcbf7c5dbce1d9c9  lifecycle-1.log
```
