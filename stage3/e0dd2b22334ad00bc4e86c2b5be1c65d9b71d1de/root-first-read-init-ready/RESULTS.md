# 根卷首读：init 对挂载服务 READY 的用户态判定

- 2027-01-02（UTC+8）。主仓干净检出 `e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de`，树 `dcb5a32ada19ba4267ce6b1cf25034cf7bb53d4c`。Linux x86-64 云容器、Rust 1.85.1、Clang 19.1.7、GCC 14.2，宿主测试；无来宾、物理磁盘、截图、ISO 或发布动作。
- 上批的 `mount replies` 位 4 只说明内核答复已交给调用路径，不能证明 init 已核对消息或服务仍存活。此批不改主仓源码、保管方、时限或权限，也不尝试发布真实服务。
- 控制组：在当前 SHA 的干净副本复跑上一批 Exchange 夹具。Clang/GCC × O0/O2 × A/B 各档 58 条路径，合计 232/232。既有三个取证位保持预期。

## 新验证
Clang/GCC × O0/O2：每档 19 场景 × A/B，共 152/152。独立干净检出复跑 Clang O2 38/38；五次关键 JOIN 行的合并 SHA-256 一致，为 `8131856bcbdd3ca95695d7b7dee40c52842f6c752467d4eda13ab92b1cf0bcca`。

在同一宿主进程的两个协作栈调用未改动的生产 C 入口 `mrd_init_v1`（真实 354 B 启动参数）和 `mrd_storage_entry_v1`。使用真实 Rust 原生系统调用分派、Exchange、存储代理、FIFO、退出记录转交和 WAIT；由夹具提供初始进程授权、任务预留、用户地址复制与映射边界、介质回调、时间与协作调度，不执行真正的 SPAWN、Ring 3 或硬件切换。首项 SPAWN 返回夹具预留的 mountd PID；下一项 deviced 入口只计数并故意拒绝，绝不启动。如通过，init 因这个预设的测试终点退出 8，**不是**成功启动了 deviced。

- 正常首读，在 READY 前后顺序和两种布局下，init 验过消息并通过 WAIT 存活检查才尝试下一 SPAWN。保留首读 200 拍和 init 接收 510 拍的夹具绝对时限。
- 同样的内核三位齐全（7），若夹具在答复后破坏 READY 字节，init 拒绝（9）；若 mountd 此时先退出，init 从生产 WAIT 获得退出结果（10）。两项均零后续 SPAWN。若先完成收件、后丢发送调用的最终答复，可看到位 5，此次仍因 mountd 退出而拒绝。
- 第二次 pending 首读到期返回 TIMEOUT（11），不发 READY、不启动下一项。分别覆盖复制后 VFS 归还失败、已复制但接收返回取消、READY 前后超时和跨截止线。仅夹具时钟，不是历史故障耗时。
- 不能把任意诊断位当成真实启动。当前部署入口未接入受信认证后端；受保护根卷首读历史超时的根因仍未确认，SeaBIOS/OVMF 的同版真实首读、服务启动和登录提示仍未验。没有路线图勾选。

## 复现

将本目录的 `qa/` 与下列三份已固定文件放在同一目录。主仓 `repo` 须干净检出为页首 SHA。脚本只修改临时源码副本，Git 工作树不改变。三份依赖取自存档 SHA `f75ade703340e8e057ffe7377e8f24363e9c679a` 下的 `stage3/30d908dfe861e9999e654a1b3ff94a48701cc1ab/root-first-read-exchange-host/qa/`，下载后在运行前核对 SHA-256：

```text
5a38b934ee17c2ccdb42091fe621b96b826eb1df3b3a8ccef6cd90e58440a21e  module.c
f22ba30311391d8f074aa0b98e37c7b5fd8a60aaee515c4c9412d64b2bf14799  providers.rs
fe03571a51b2d16249d5f44b0a0e3fb82566a5164632696138fc5f7e002f1608  reader.rs
```

```sh
for cc in clang gcc; do
  for opt in 0 2; do
    out="check-$cc-$opt"
    bash qa/build.sh repo "$out" "$cc" "$opt" > "$out-build.log" 2>&1
    bash qa/run.sh "$out" > "$out.log" 2>&1 || exit
  done
done
```

最初夹具的 34 个用例有 8 条断言误报：SEND 失败后子项已退出，收件复核可能只停泊一次；另一次 VFS 撤权使清退 WAIT 的截止为 0，不能把它归作存活轮询。调整的是调度夹具的断言和清退驱动，未改被测入口。预试失败日志的完整摘要见下文。

## 关键日志（Clang O2，布局 A）

```text
JOIN v=1 case=0 init=8 child=Some(0) next=1 polls=2 waits=1 drain=Some(0) stops=1 ready=1 status=0/0/0 replies=7
JOIN v=1 case=5 init=9 child=Some(6) next=0 polls=0 waits=1 drain=Some(0) stops=1 ready=0 status=11/999/6 replies=0
JOIN v=1 case=37 init=9 child=Some(0) next=0 polls=0 waits=1 drain=Some(0) stops=1 ready=0 status=0/0/11 replies=3
JOIN v=1 case=41 init=10 child=Some(11) next=0 polls=1 waits=0 drain=None stops=0 ready=1 status=0/12/0 replies=5
JOIN v=1 case=43 init=9 child=Some(0) next=0 polls=0 waits=1 drain=Some(0) stops=1 ready=1 status=0/0/0 replies=7
JOIN v=1 case=44 init=10 child=Some(10) next=0 polls=1 waits=0 drain=None stops=0 ready=1 status=0/0/0 replies=7
JOIN v=1 case=46 init=8 child=Some(0) next=1 polls=2 waits=1 drain=Some(0) stops=1 ready=1 status=0/0/0 replies=7
```

## 完整日志 SHA-256

```text
2951f73f9a847bd74076edb85bd04e2cb0186901d9dcbda953a5703da5bb7f76  proof-clang-0.log
54cbd305535fdf934f9b5ecec0a2b3c3ba656c77cc08fade57511693ce361b79  proof-clang-2.log
7318dc2ba339e2688551e2ec7e48014474a80dd550956367c2fb4d803de76b9e  proof-gcc-0.log
54cbd305535fdf934f9b5ecec0a2b3c3ba656c77cc08fade57511693ce361b79  proof-gcc-2.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  proof-clang-0-build.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  proof-clang-2-build.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  proof-gcc-0-build.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  proof-gcc-2-build.log
eed8d1953749fff570d8c1bbe1565e107351f015b49896a54df83b47bbde8840  rootcheck.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  rootcheck-build.log
1057dc943fe97388cd0f36816d101e0b05f95c508efa9cd79ee8d898265844b7  try0.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  try0-build.log
54cbd305535fdf934f9b5ecec0a2b3c3ba656c77cc08fade57511693ce361b79  try1.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  try1-build.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  control-clang-0-build.log
d9993e9547974cf106e9d506e00a87e1dd4ff90cd1fd3ff1fb2f48a0bc669eff  control-clang-0.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  control-clang-2-build.log
25c6a441194e85e777667e0a894e5bf81791515ed5d6899a18f291bd64231643  control-clang-2.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  control-gcc-0-build.log
b06a4b120293b217bf8e2da6928ecb89a85d4313679c7920bbe03cd6edd75ee5  control-gcc-0.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  control-gcc-2-build.log
77c439cd55fcfaaf30a769d842b18ef7fac151e075f28758b13886e7f864b709  control-gcc-2.log
```
