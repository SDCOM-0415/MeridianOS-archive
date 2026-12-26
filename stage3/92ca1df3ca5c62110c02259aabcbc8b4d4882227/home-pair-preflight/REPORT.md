# 3A-3：双盘 B 启动前只读候选交接

- 主仓：`92ca1df3ca5c62110c02259aabcbc8b4d4882227`。首轮基线 `7e8894ed15321a70bc671a80c23e465160291598`；最终独立复基 `022139671e85c6507f9ddfd0aa221d17b143b178`（tree `45d5a1e182d4ebef3697819f087935b753c9ac43`）。实测候选 tree `c07d5d92cef828c3ee79a4c73af7cf4b20afb4a3`。
- 2026-12-26 18:08–18:28 UTC；云端 x86-64 Linux 容器，rustc 1.85.1、GCC 14.2.0、Clang/LLVM 19.1.7、e2fsprogs 1.47.2。宿主内存夹具及 COFF 编译/试链，无 QEMU、无硬件加速、无图形截图。不接触真实磁盘或凭据。
- **范围**：GCC + UBSan 和 Clang 各 1,600 例通过。只证明隔离的 `Candidates::select/current` 可以从独立固定的 Site 和驻留记录，复核受控双盘上的两卷身份及受限元数据；不等于真机、来宾、根挂载、账户或写入验收。没有修改路线图。

## 入口与方法

正式单盘 `discover` 可分别定位分区，但 `check_system` 要求两卷均只读，`installed_view` 还要求唯一一盘且同盘。此次另编只读前置档，不修改这些条件。共享布局与拓扑检查，候选不需要写事务库，不签发许可或增加租约上界。

在源码与同级临时夹具目录运行如下命令；测试脚本、原始日志、对象和镜像均不进主仓：

```sh
bash ../qa/fixtures
bash ../qa/build
bash ../qa/cross
bash ../qa/host
bash ../qa/matrix
bash ../qa/alt
bash ../qa/extra/host
bash ../qa/extra/matrix
bash ../qa/compat
bash ../qa/parity
bash ../qa/check
git diff --cached --check 45d5a1e182d4ebef3697819f087935b753c9ac43
```

- 按 `docs/home-pair.md` 的独立编译条件，宿主与 `--target=x86_64-unknown-uefi` 用 `rustc --edition=2021 --crate-type=rlib -Dwarnings -Cpanic=abort -Copt-level=2 -Cno-redzone=yes -Cno-vectorize-loops -Cno-vectorize-slp -Ccodegen-units=1`。记录库启用 `mrd_system_manifest_v1`，单独的 `meridian_pair_reader` 仅启用 `os_home_pair_entry`；分区库仅启用 `os_home_pair os_home_pair_watch os_home_pair_entry` 并显式依赖前两个库。部署解码器不启用 Rust 单盘选择。
- C17 用 `-Wall -Wextra -Werror -DOS_EXT4_PROBE=1 -DOS_INSTALLED_SELECTION=1 -DOS_INSTALLED_PAIR_WATCH=1 -DOS_INSTALLED_PAIR_ENTRY=1`。GCC 加 `-O2 -fsanitize=undefined -fno-sanitize-recover=all`，Clang 加 `-Oz`。运行主仓 Virtio 初始化、队列请求、GPT、C 启动读者、BearSSL、Rust 解码与 ext4 读者。PCI、PIO、DMA、时钟、受保护分页、调度与早期镜像借用边界由宿主模拟。预先固定 Site 及测试控制器的两条易失身份，不从卷反推。另行构造内存 PE 页、独立 MRDROOT 槽和 64 字节摘要输入；不是实际固件或可执行早期程序。
- 两盘各报告 131072 个扇区，数据分区均为第 5 槽、LBA 2048。交换系统与 HOME 盘序、有无 ESP、介质计数 0 或 3，共八组。用 `mke2fs -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum,has_journal,ext_attr -J size=4` 在匿名内存文件生成 6144 块的两卷及若干对照；用 `e2fsck -fn` 核对后只提供合成元数据。用 `e2label` 在独立内存副本上取得同 UUID、同大小但超级块校验值不同的有效对照。文件系统准备与受测驱动请求分开计数。

## 结果与边界

```text
GCC + UBSan / Clang -Oz（每档分别得到相同结果）
主矩阵  cases=1472  valid=32  refused=848  retired=592  reads=78848
交叉矩阵 cases=128   valid=16  refused=48   retired=64   reads=15872
合计    cases=1600  valid=48  refused=896  retired=656  reads=94720  writes=0  flushes=0
PASS independent index replay
PASS documentation links 25
```

- 每档读取数不含各例初始化的两次读取。适配器断言所有设备请求均为读，并检查选盘状态还原。覆盖驻留记录与早期摘要不符、非 B、绑定/队列/能力变化、布局错误、FS UUID 或大小不符、日志特性或状态不符、复核时日志序号变化、跨卷复核间超级块变化以及模拟 I/O 错误。拒绝后无候选，失效对象重复检查不重读。两个角色的稳定新卷标均可通过，单独改变卷标不会变成选盘依据。
- `clang --target=x86_64-pc-win32-coff -O2 -ffreestanding`，`lld-link /nodefaultlib /noentry /dll /opt:ref /export:check_preflight_v1` 只作试链接。链接映射包含原部署解码、只读记录比对、双盘访问器、GPT、选盘和只读 ext4；裁剪后仅 13 个外部硬件、时钟、日志、页表、早期借用及调度上下文依赖，不含离线写事务、登录、发布、回调或宿主 panic 依赖。未加载此试链产物。
- 宿主和 UEFI 目标另用 `--emit=metadata` 验证默认分区、默认/部署/日志 ext4、原单盘/双盘/Watch 及单盘/双盘回调配置。拒绝 32 个配置冲突。关闭入口后，Virtio 和 C 引导读者在默认、Live、单盘部署、原 Watch、无 ext4 五档的汇编与复基基线逐字节一致。
- 未验证真实核准来源、物理独立性、排他介质、热更换或持久性。仍需受保护的双设备所有者，及同一绑定下适配带日志卷的 MRDSYS 全树核验、可撤销的唯一根和独立 HOME 视图。双固件、服务、普通登录、实际写入与恢复均未测。未把此入口接入默认内核。

## 初次失败与修正

- 宿主第一次链接把 UBSan 库放在对象之前，出现 `undefined reference to __ubsan_handle_type_mismatch_v1_abort`；移至对象之后重链通过。扩展夹具第一次错把不同对象都命名为 `name`，报 `multiple definition of br_range_enc32be`；恢复独立文件名后通过。
- 初版把离线 HOME 库一起试链，出现 `slice_index_order_fail`、`slice_end_index_len_fail`、`len_mismatch_fail` 和 `panic_bounds_check` 未解析。改成独立的只读 ext4 库，再把共享 Site 和几何校验从事务代码中分离，预检不需编译或链接离线 HOME 事务。分离后曾因 `unused import: Side` 被 `-Dwarnings` 拒编，收窄重导出到原提供方后通过。没有靠引入空实现放行。
- 早期轮次及复跑不累加到最终例数。原始日志只列 SHA-256 与结论，相同内容合列：

```text
8be501a3bee6815d15973f1192d44baab4e5e7f674b9c65569b25c817a77191d alt01.log 通过
feb546643ca0bff0b569e23e86b4f23cd7e3f34b542764a2801d3d5ee620664f build01.log build02.log build04.log build05.log 通过
d7785c5851dfd15816b33b95ba73b56acd95415e7cb9973b43f3e9d59b85a333 build03.log 失败，已修正
b5cd9c30a9045263b8ca60be56637e3f3c2116028c762ec321924ac141c42e74 check01.log 通过
6a65542a3fd5c5258bbf88dee2a72333681aea6f1fb7cfef8adc266ebb7e5891 compat01.log compat02.log 通过
839adc8ec65e30f030b17e2039d852625f58fdd153dc47b14c2af03a6f486c81 cross01.log 失败，已修正
b966b7b8e4ac07982063814eee4cadbc50f02621ce7f5586e7dbb56bfc9787b6 cross02.log 通过
2154b40eaf6733d316302cda3962e5271def177b3b85f7025c219273404dfb69 cross04.log 通过
24aaac5948d06ecaad15db3b709877e40a591c4704b2985a872bd3b4762450c1 cross05.log 通过
fe4f2c224d1cf1638073f1c47fee58b76a482faebb62bbfdb3551b3a86ca4a7c fixtures01.log 通过
81000df4ec68bfa51a4591634ff95fb02047e8cae4183e7b96db5e1e21158fed host-extra01.log 失败，已修正
0141095a884ab492d32792f9770f9dfe7dc05fa4eb3e21578b1d5cc040651592 host-extra02.log 通过
4ab559d03e78a3c623d1a37a7cb8047a18c067fe421811bb7f7ca95ad5c26b93 host01.log 失败，已修正
97f4122bad79dc94133ef7d0b89c68f9240badc99e789b7a4d5074395ce668f0 host02.log host03.log host05.log 通过
d2254f0fbed6ae942175680b846ddd2659d76afbe2ff7d4b819b5996fd7a2df6 host06.log 通过
f426340c1efc096e5e405a06c3c223a3adddc1463e7a5b490fc5b1e5d8d089ab matrix-extra02.log 通过
e27687f9d41d3b0c05e01f4b7fcf2c0d51ed835355a5d2922dd54c56459ed2bb matrix01.log matrix03.log 通过
2a0584801e417fc4f7e0cf64cf90c14cc3d6c9be7cd8ec612f89ba49f9cd16ff matrix04.log 通过
98a3bf10fb0f58401dbbd1db0dee023657fed3ee26f168925db0288a43a73c0c parity01.log 通过
da190e4b785256c0a85bae72ac92c17236e92d0e71803fe6a444f31e69c9a96f parity02.log 通过
```
