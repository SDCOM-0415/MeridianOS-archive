# ROOT 首读窗口：卷采样路径计数

2026-12-31 CST 开始，主仓 74af5553448d3724802ea65531582ffc3ecd1d68，树 4f6e0a4391c0c6b2469dfa97ffa73f37703c853f。Linux x86-64 云宿主，无 QEMU、KVM 或真实磁盘。Rust 1.85.1；临时夹具执行 `rustc --edition=2021 -O sample.rs -o sample && ./sample`。编译成功，夹具有一条 unused import 警告。

使用该提交 Mounted::sample、recheck、check_both、matches_selection/locate、route 的源码逻辑；配套类型和卷／设备回调为宿主夹具。A/B 各执行 4 次独立采样，8/8 产生 184 B 观察。未运行真实服务调度。

- A（根内 HOME）：每次 inventory=2、root=2、home=0、ro=2、recheck=1、geometry=1。
- B（同盘独立 HOME）：每次 inventory=2、root=2、home=2、ro=4、recheck=2、geometry=1。

生产代码静态推导：单盘正常 GPT 路径，同一次采样有两轮清单/分区复核，中间加逐卷 RECHECK。按 `installed_view.rs`、`selection.rs`、`module_services.c`、`virtio_blk.c` 和 `partuuid.rs` 的正常路径，一次采样是 A/B 11/20 次 GPT 扫描，每次扫描 5 个读回调，合计 55/100 个，未包含 ext4 数据。BIND、首 READ 和 READY 发送分别取新样本；其中首 READ 和第一次 READY 发送共用原期限，静态推导两次合计 110/200 个 GPT 回调。这些不是块设备实测次数或耗时，不能确认根因。未改主仓、时限、授权和路线图。未运行真来宾，无截图。

- 样本输出 SHA-256: f8e27a7dd1eeb4ef58f98df43c976bb8c7cfc1feb73ebd3d31c50f883549f27f
- 编译输出 SHA-256: 47e96a1f1a6d3b33a1888c4a23b6ecee2436316f829a017d4d4234bff9ae26b2
- 临时夹具 SHA-256: 220537b4ca1a1196ff77a55e761ba1b79fef0b6c2574bdcd43eec931866c4c25
