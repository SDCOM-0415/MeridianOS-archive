# 3A-3：核准双盘窗口内的 MRDSYS 全表复核及固定正文取回

- 主仓：`fe4dbe8fe577ee9a68618faa916c6f2cb96e2b47`。主测基线 `92ca1df3ca5c62110c02259aabcbc8b4d4882227`（tree `c07d5d92cef828c3ee79a4c73af7cf4b20afb4a3`），受测候选 tree `4369171486a824cd6815658402c6d6278134e3e3`。在 `8b328733aedf6b536ba30abf233a9359a6414c47`（tree `1ce0c01bc161475c099a9ebb0169c4cecaedc17f`）上独立索引复放为 tree `34dcb5917e8d74418ea99d5b907199a070c72afc`。上游新增 18 路径与候选 11 路径无交集，复放差异逐字节相同，未在复放树重复整套运行。
- 2026-12-27 UTC，云端 x86-64 Linux 隔离容器。Rust 1.85.1、GCC 14.2.0、Clang/LLVM 19.1.7、e2fsprogs 1.47.2。纯宿主合成内存介质，另做 x86_64-unknown-uefi 编译与 COFF 试链。无真实磁盘、密码、QEMU、硬件加速或截图。
- **结果**：GCC + UBSan 与 Clang -Oz 两档均通过。仅验证显式选择的短期双盘只读库和驱动窗口；核准方及硬件边界为宿主夹具。没有向 VFS 发布根目录，未测试挂载、程序加载、服务、登录、账户、写盘、故障恢复或双固件。不勾路线图。

## 方法

在源码及相邻的临时测试目录运行以下命令。原始日志、脚本、测试对象、介质均不进主仓；验证报告只保留关键结果和日志 SHA-256。

```sh
bash ../qa/fixtures
bash ../qa/build
bash ../qa/cross
bash ../qa/host
bash ../qa/matrix
bash ../qa/extra-host
bash ../qa/extra-io
bash ../qa/compat
bash ../qa/parity
bash ../qa/check
bash ../qa/replay
```

- 按 `docs/home-pair.md` 的独立复核档：部署记录库启用 `mrd_system_manifest_v1`；`meridian_pair_reader` 和 `meridian_provider` 均用 `--cfg os_home_pair_entry --cfg os_home_pair_system`，后者另加 `--cfg os_home_pair --cfg os_home_pair_watch`。Rust 库参数 `--edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1`。C17 读者和 Virtio 均使用 `-Wall -Wextra -Werror -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_PAIR_WATCH=1 -DOS_INSTALLED_PAIR_ENTRY=1 -DOS_INSTALLED_PAIR_SYSTEM=1`；宿主 GCC 另加 `-O2 -fsanitize=undefined -fno-sanitize-recover=all`，Clang 另加 `-Oz`。
- 在造盘前按规范独立固定布局 B、Site、两组控制器代次与身份、PE 槽和 MRDSYS 对照；清单 SHA-256 `57b86c144cd3eb01332270ed408ebb0b3201bdef5bbaca11deb516154cd2f8fa`。8 个合成正文依序为 4097、37、8191、5714、14258、7273、1、65536 字节，不是程序。以 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4` 创建匿名内存文件中的两卷及对照，用 `debugfs` 写入合成目录和文件，8 份均由 `e2fsck -fn` 复核后只读供给夹具。各盘 131072 扇区，数据分区第 5 槽、LBA 2048、6144 块。交换盘序、加减 ESP、变更初始介质计数。
- 实际执行仓库 C 驱动初始化、Virtio 队列、双 GPT、部署读者、原有摘要接口及 Rust 记录、双盘、日志和 MRDSYS 代码。模拟 PCI、PIO、DMA、时钟、受保护分页及早期借用、调度上下文和外部设备所有者。所有者从独立状态提供授权，不从枚举结果反推；检查实际加锁次序、部分取得、逆序释放及恰好一次销毁。夹具建立时的写入和初始化时每例两次读取不计入核准窗口统计。

## 关键结果

```text
GCC + UBSan / Clang -Oz，每档各自结果
checked open reads=352 polls=711 continuation reads=258 polls=518 eight body copies
主矩阵 2637  valid=24 dropped=4 refused=1401 retired=1208 reads=820640 polls=1659435
I/O 错误 93  refused=53 retired=40 reads=29228
窗口预算 1  reads=1022
合计 2731  reads=850890 writes=0 flushes=0
PASS independent index replay
PASS documentation links 31
```

- 初次完整打开后执行一次 `current` 和八次读，逐项比较长度、完整正文和零尾。最后一次成功即收回。裸目录、清单本身、其他程序、路径变体不能构造文件选择。失败输出全零，恢复模拟设备和授权后原对象仍不再读盘。主动收回、重复收回和直接丢弃均核对释放次数。
- 遍历首轮 711 和续读 518 个核准检查点，逐点撤销；另 252 例在选定边界替换记录或控制器、分区、视图、租约等核准字段。拒绝点后读数不再增长，包括最后一次数据已到达但尚未交付的情形。独立窗口测试中，无窗口和无批准不读盘；51 次完整双盘清单共 510 读，另一窗口尝试 52 次时第 513 读未发生，窗口失败且已清空。
- 544 例覆盖 34 个文件、清单及目录块，在稳定介质对照或第二遍确认时改变一字节；另测有效但权限不符、底层 `/home` 非空、队列/介质变化、驻留记录不符及读错误。固定正文之外的块尾、超级块前保留区在首次捕获时稳定可通过，续用发生变化则失效。比较范围是实际捕获页，非整卷或独立 HOME 所有内容。
- `clang --target=x86_64-pc-win32-coff -O2 -ffreestanding` 和 `lld-link /nodefaultlib /noentry /dll /opt:ref /export:check_preflight_v1` 试链覆盖打开、复核、取回及销毁。保留 13 个硬件、时钟、日志、分页、调度和早期镜像依赖及 4 个测试用外部所有者接口；没有 `memcmp`、宿主 panic、写事务、发布或登录依赖。未加载试链文件。
- 两目标元数据复核原默认、单盘、双盘、观察、日志和回调等档。新档关闭时，对比主测基线，C 读者与 Virtio 在默认、Live、单盘部署、Watch、原双盘预检、无 ext4 六档汇编逐字节一致；36 项不兼容配置按预期拒编。

## 失败与修正

- 初稿编译报 `Route` 缺少 `Clone/Copy`，不能复用之前目录路径。把同一派生条件准确扩展到独立复核档，未修改路径检查。
- 初次 COFF 试链可达宿主 `memcmp`。去掉该测试导入后，虽已逐字节比较记录，`Mount` 与 `Drive` 派生比较仍报 `undefined symbol: memcmp`。改成穷尽字段的显式比对，保留全部匹配条件，未引入空实现。最终试链通过。
- 不累加早期尝试、单独冒烟和重复运行。以下为各轮完整日志的 SHA-256 及结论，相同内容合列。

```text
ccb9f5772a40dcb053486ab19dcee2cece5c14191cbbf58391455a35b30d0557 build01.log 初稿失败，修正
99ef4f28b9d90759c5a7318e4e43b067a9592c294fee8cd9eb4001d0a671b550 build02.log 通过
feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f build03.log build04.log 通过
2bfb55382544a20420211dd14afa4964921b2149bdfe1fd0477b4303c96839e0 check01.log 通过
6a65542a3fd5c5258bbf88dee2a72333681aea6f1fb7cfef8adc266ebb7e5891 compat01.log 通过
d6f48f42c2cdf6b1bd6b937a4e204080d9ab9ec91985798fa17cb3b0bfa7c547 cross01.log 试链发现宿主依赖，未通过
3902db013680bbb8704a69abef02e502203d1f1de185e3aefb7a6f05bc9cd76b cross02.log 试链失败，修正
8347e6814ce4d5f9afc18b10abdeb5ee6007dae8e2216548bdf6b8204148c357 cross03.log 通过
4f88503641b15656f0a5f617081778b3f038fb3724cc485ff314de54787ba400 extra01.log 通过
e1e6a847e17dbd62c957c158ee467b5974691a1dfddd7d6db55aada6fd5f9c17 fixtures01.log 通过
4219f0c0801032ec4b380e54a7d4c381b901c037fbce0ffe9c6fdff03b499792 host01.log 通过
b3191c851549dee8e0c05de9a25f6c88e8dc12dc7ee0d3e9872c8db669ca98ea io01.log 通过
efa57967c2220cb640cefc5e43295311a9bc3d43b5871b0ab8d76ae3611ffe7e matrix01.log 通过
d6786d7ae147d540e10383c08b4877559cbc5543010ce9cec1927674ac566734 parity01.log 通过
d57482edb4dd0cd3b72e417c400c2523bc4c38badd00e0f29ae96a151f9bb3f9 replay01.log 通过
```
