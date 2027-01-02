# 根卷首读：只读文件盘的普通设备出错与等待超时

2027-01-02（UTC+8）。主仓 `e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de`，Linux x86-64 宿主，Clang/GCC（GCC C 侧 UBSan）。只使用 0400 的普通合成 GPT/ext4 文件。实际运行生产 Virtio 请求处理、ROOT/HOME 采样、存储代理与 mountd C 入口；设备、时间与 pending/finish 适配为宿主夹具，未执行真实 Exchange、调度、QEMU 或登录。没有主仓改动。

以同一[只读文件盘宿主夹具](https://github.com/SDCOM-0415/MeridianOS-archive/blob/1c48d24ce288a30e2ad3ec561826e296c8a685d2/stage3/b394545fab09739b6eed1ba32d4e9c9535233c8f/root-first-read-file-backed/RESULTS.md)为底，对 A 的 95 笔、B 的 170 笔首读通知逐笔分别设 99 拍普通设备错误、100 拍普通设备错误、始终不完成直至原 200 拍看门狗。对照 49/49，两档新增各 795/795，日志相同。检查故障后无第二次通知，无 READY；无写、刷盘，盘 SHA-256 读前读后一致。宿主回调都收到 IO 14；不要据此推断真实 Exchange 的最终错误码，上一轮双栈测试覆盖了那层。此处也不是设备或来宾耗时实测。

关键结果及完整日志摘要：
```text
e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de
RESULT A mode=22 cost=1 code=7 bind/read/send/recv=95/1/0/0 read_status=14 send_status=99 recv_status=99 good=1/2 ready=0 received=0 stop=0 ticks=99 GPT=1 ROOT=0 HOME=0 sectors=1 runs64=0
RESULT A mode=23 cost=1 code=7 bind/read/send/recv=95/1/0/0 read_status=14 send_status=99 recv_status=99 good=1/2 ready=0 received=0 stop=0 ticks=100 GPT=1 ROOT=0 HOME=0 sectors=1 runs64=0
RESULT A mode=24 cost=1 code=7 bind/read/send/recv=95/1/0/0 read_status=14 send_status=99 recv_status=99 good=1/2 ready=0 received=0 stop=0 ticks=200 GPT=1 ROOT=0 HOME=0 sectors=1 runs64=0
RESULT B mode=22 cost=1 code=7 bind/read/send/recv=170/1/0/0 read_status=14 send_status=99 recv_status=99 good=1/2 ready=0 received=0 stop=0 ticks=99 GPT=1 ROOT=0 HOME=0 sectors=1 runs64=0
RESULT B mode=23 cost=1 code=7 bind/read/send/recv=170/1/0/0 read_status=14 send_status=99 recv_status=99 good=1/2 ready=0 received=0 stop=0 ticks=100 GPT=1 ROOT=0 HOME=0 sectors=1 runs64=0
RESULT B mode=24 cost=1 code=7 bind/read/send/recv=170/1/0/0 read_status=14 send_status=99 recv_status=99 good=1/2 ready=0 received=0 stop=0 ticks=200 GPT=1 ROOT=0 HOME=0 sectors=1 runs64=0
a8dd9a3fbed21ec8efd55e343bb7988c258aca1408ec64c066bdf492015b4bcd  logs/native.log
7a3412dfa8eede608dc5c3e4053ec037659602ad67e312aa10a5aeca076dd513  logs/fixture.log
6bfd1edf7d2da7611532edf0d4d0627940779788682ec12ff47da6f1f8f4fb54  logs/clang-control.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  logs/clang-build.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  logs/clang-build2.log
9791bc595ea1c40611d5fbcbece5c56359623325fb8f845d56f06076a85b7eee  logs/clang-smoke.log
af6890284162288afde22156e80593b070c148b82aa0c987d506041d7ca8116b  logs/clang-matrix.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  logs/gcc-build2.log
af6890284162288afde22156e80593b070c148b82aa0c987d506041d7ca8116b  logs/gcc-matrix.log
```

运行记录：同版重建五个 native ELF 后按原报告准备 A/B 普通文件输入；分别以 Clang 和 GCC 构建宿主检查程序。每布局模式 22/23/24，依次把注入位置作为最后参数传给检查程序：`./clang-A data/A/disk.img 22 1`，直到该布局正常首读的最后一笔；GCC 和 B 同样。设备模型仅返回标准失败状态或停止完成，时钟使用夹具计数。后续更广的联合夹具未形成可验收结果，不纳入上面的通过数。历史超时仍须实际来宾定位。
