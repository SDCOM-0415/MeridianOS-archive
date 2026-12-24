# 3A-3 · DATA 的 ls 读取既有 FAT 短名大小写位（独立宿主对照）

结论：宿主样本通过，但 Live 余量过小，仅保留实验，不并入评审分支。下列源码 SHA 为本地试验提交，不代表已发布版本。

2026-12-24 UTC，Linux x86-64 云容器；隔离源码副本、一次性普通文件，无真实磁盘或挂载。与可选 Live 长名查询分开。此处没有启动 QEMU、没有截屏，不能拿长名查询的四次冷启动替代本变更的启动验证。

- 对照源码：1a29a0d903aca5dc4604abe851acc11aa2a70a76（树 856547897f873e710e561e5383fdc50f440676fd）。
- 候选：345b8c7cbf27cee3b2c54de4c2cbd70ff7b27baa（树 34a356d21c58e7a7720cf7b68749b91c27cc10b0）。宿主和链接时为上述对照加相同四文件补丁，git diff SHA-256 c9aa300e6301bdf747738ca362cab8678ee1630fa9df0c95dc6d8f488d746838。仅产品 src/kernel/fat32.rs 及三份配套文档，不改 fat32_lfn.rs、Live 诊断或公有 ABI。
- 既有有效 8.3 项的字节 12：0x08 使主名小写，0x10 使扩展名小写；仅在列目录与列明确文件的输出副本分段转 ASCII，短别名、匹配、VFS 目录快照和补全源仍走原样。不能据此声称支持长名写入、通用 FAT 挂载或保留写回时的大小写。原有 Entry::encode 从零重建短项，NTRes 不会因这项展示而获得写回保护。

## 普通样本与实际宿主入口

手工可复核：在空临时目录用 mkfs.fat --invariant -F 32 -S 512 -s 1 -i AABBCC55 格式化 126976 × 512 字节空白镜像文件；mcopy -m -i native.fat empty ::/NAME 依次复制四个空文件，再 mmd -i native.fat ::/folder。mdir -i native.fat ::/ 和 fsck.fat -n native.fat 通过，5 个条目、2/124990 簇。只向测试中已设好的内存读回调提供该镜像根目录首扇区，写和 flush 回调只记录且拒绝。没有用该文件调用挂载接口，未测试卷识别。根目录普通项原始大小写位顺序为 00/08/10/18/08（目录）。宿主注入测试不是完整装机验证。

将外部同一 Rust 测试后接两版原始 fat32.rs，保留实际模块依赖。分别 rustc --edition=2021 --test -D warnings --cfg stock 或 --cfg candidate -C opt-level=1 -C overflow-checks=yes -C debug-assertions=yes；verify --nocapture --test-threads=1。各 1/1 通过。按真实 os_fat32_command_v1 调用 ls、ls /、pwd 和显式文件参数；通过 os_fat32_snapshot_v1、os_fat32_read_dir_v1、os_fat32_dir_snapshot_v1 核对旧语义。

```text
原版 ls 与两版规范别名：FIRST.TXT  SECOND.TXT  THIRD.TXT  FOURTH.TXT  FOLDER/
候选 ls：              FIRST.TXT  second.TXT  THIRD.txt  fourth.txt  folder/
2 TTY, 4 NTRes cases, 24 explicit operands, 24 zero-length reads, canonical VFS and completion, writes/flush=0
PASS 8+3 fixed field, ASCII digits, '-' and '_' retained, no hidden metadata write
```

每版 24 次显式传参与 24 次零长快照 = 2 个 TTY × 4 文件 × 3 种拼写选择（全大写、全小写、实际展示，部分相同）。另测满 8+3 的 F1-E_678.T2_，4 组标志各验证目录与明确参数两条路径。这里的补全指其既有目录回调数据，不是键盘操作。早先另一个同时改变诊断展示的原型（对照上的 git diff 摘要 742bcc1fc083ed8026c0984adf19c3581f4f001e02d528cbb2b9243e8f5e2788）完成 2/2 外部小测试，但没有纳入本补丁，不作为本候选通过依据。

## 容量抽检

沿用同一对照的已构建目录和完整固定工具缓存，nice -n19、make -j1 tools 后仅一次 make -j1 -W src/kernel/fat32.rs VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 FAT32_DIR_DIAG=1 build/live/BOOTX64.EFI。提前 make -n 检查计划；源码副本时间戳使其他依赖亦重编。该增量抽检不是 clean all/check/iso 或默认配置验收。链接成功，安装 PE 从 476,672 增至 477,696 B（+1,024），Live 从 1,029,120 增至 1,030,656 B（+1,536），距 1,031,680 B 上限仅余 1,024 B。size -A 累加 fat32.rs.obj 的 .text 段为 33,880 → 34,635 B；不将段增量等同于整个 PE 的增量。未验证和其他候选的组合容量，未改变任何默认选项或容量上限。

## 摘要（SHA-256，完整原始日志不入仓）

```text
e092ccff9142a3e055920d54e72e4bf85169f70f7cecda7f1076e28fb77cd4fd  native-root.bin
69f8a98872946c30f8c57c39bfb0b5c9a6a169adc6b38c479e32978ee6a1ae23  short-fixture.log
0d71eed22f1c56df3eb476d1490cc4a7bb3caccf4982bacd2b3b8aee610caa45  nt-native-1.log
59bf47a7238f9ed6c784eb2cb7818ebca35849b483a0b0de368b9e268c208324  nttest-1.log (earlier prototype)
55b9a474745d02c01aa5ddb012e945b8ead6ef7c4fd040749eae69a73fb4a276  nt-data-plan.log
12634f846f3f403bcaa3dfa361560713f4b8fb0dbe518c0b4ea29e4f3183757d  nt-data-link.log
de3d594da8284fe830272b32445c231adda0e1dcbcc4d6809961a79f0d251a43  nt-data-size.log
68b9652e56cc805c46cfd6b0e5ebb81cac0e959be2010ca878fba80de10dd0cf  short-fixture.py
3e41e8f84253e21e1c92ce5c32c5a0932bef0a97912b4b48ac3bce00369c33c6  nt-native.rs
0cb9dd374c54e1cac8204c5abf6642f00f09b4c9e5e7e66d9a08f6cfc0e44940  nt-native.sh
20d4dd04c500bd4a0f3b07609569d2670e09da02f703c3831ed7ce9bfdad92e0  nt-data-size.sh
56d9cc9ea03699ff982ea5d8dbb60a4ad44584be03d38a8b693f605d21ea9d23  stock/installed PE
432a530f27f5ffddc0957634d9a538e1613ae6420a00b5ac4abe939d03214afb  stock/Live PE
722e83bbcce01c32046c2161fa2e03220c5f488d1bb91087c9e722c15d328096  candidate/installed PE
802a1eccac5bfc49d1d4f5905949640321eb704aab3682650246468a5935e264  candidate/Live PE
```

无打包文件、原始帧或构建产物。仍缺默认/整合配置干净复核和双固件运行；S3-VFS 的完整长名读写条目继续未勾选。
