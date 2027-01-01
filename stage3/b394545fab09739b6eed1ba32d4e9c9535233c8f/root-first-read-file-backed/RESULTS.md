# 挂载服务首次 READ：只读文件、原传输代码与截止边界（仅宿主）

2027-01-01 11:58–12:02（UTC+8）。主仓 `b394545fab09739b6eed1ba32d4e9c9535233c8f`，树 `a025ad6c2f1bfa74ee04b15ea6beaabfc64fc7c6`，未改主仓。Linux x86-64 云容器，Rust 1.85.1、Clang/LLD 19.1.7、GCC 14.2、GNU Make 4.4.1、Python 3.12.16、e2fsprogs 1.47.2。无 QEMU、KVM、物理设备或登录资料；无来宾截图。

**结论：** 每种宿主构建 A 24 项、B 25 项，共 49/49；两份日志逐字节一致。下表是本次普通文件夹具上**数到的 Virtio 队列通知**，不是根据 GPT 代码估算，也不是来宾耗时。BIND 和首次 READ 分开，READY 进入 FIFO 不等于监督方收件。

| 布局 | 160 B BIND | 184 B 首 READ | 首 READY SEND | 监督方 READY RECV | 共用首读期限的 READ + SEND |
|---|---:|---:|---:|---:|---:|
| A：根内 HOME | 95 | 95 | 95 | 95 | 190 |
| B：同盘独立 HOME | 170 | 170 | 170 | 170 | 340 |

每段独立断言：A 为 55 笔 GPT、40 笔 ROOT（共 1,513 扇区，8 笔 64 扇区连续读），B 为 100 笔 GPT、43 笔 ROOT、27 笔 HOME（共 2,532 扇区，11 笔 64 扇区连续读）。按物理 LBA 分类，含对端探测。卷内块数、布局变更会影响计数。未发现本夹具在固定时钟、介质正确且宿主模拟申请有效时必然读失败；**没有确定历史超时根因，也未证明修复**。

## 实际运行与模拟边界

- 原代码路径：对只读文件执行 GPT 主备表与 ext4、系统清单、根视图发布、五程序检查（checked/elf/paired 均为 61）、初始程序与挂载角色借出，原 `mrd_storage_entry_v1` C 对象经宿主 D-028 回调调用 `os_boot_storage_step_v1`，再到 `Registry::step`、`Mounted::sample`、原 C 存储模块、未改的 `virtio_blk.c` 请求与完成、Rust IPC FIFO。用当前源码重新生成的五个 ELF 作为**数据**，不加载执行。原 C 的只读限制在创建 DMA 映射前拒绝写与 flush。
- 模拟部分：未引导的 Linux 测试进程，固定时钟或显式逻辑推进，单盘 PCI/PIO、已协商只读队列、DMA 映射与完成由宿主适配；每次 NOTIFY 检查三描述符链、类型、长度和槽位，使用 `pread` 读取 0400 普通文件。任务、抢占保护、资格、进程账本、初始发布与监督方均为测试回调。未执行真实调度器、进程 Exchange 的两轮 pending、真实注册、init、登录或用户会话。模拟监督方实际通过原 IPC 读取了 `ready-v1`，并非真实 init 已收到。
- 仅宿主数据：64 MiB 无引导代码的保护 MBR/GPT，分区各 8 MiB，ROOT 从 LBA 2048 开始，B 的 HOME 从 20480 开始。账号、密码、受保护记录均不存在。测试记录的 kernel 与 early 分别为 `NOT-A-PE-TEST-ONLY`、`NOT-EARLY-TEST-ONLY` 的长度与摘要，资源为惰性文本。它们不是部署核准、真实 PE 或正式介质。宿主用与测试记录配对的静态结构和从构建输出取得的政策摘要，不从受测盘回推权限。没有调用正式制盘工具或改动验收限制。

## 临界与失败对照

1. 每个模式独立进程。100 Hz，沿用原始 `< deadline` 比较。READ 前已到 100 拍，未发本次读通知；READ 采样中推进 100 拍，完成全部读后被拒；只推进 99 拍且 SEND 不耗时则通过。READ 成功后、用户态再次读钟前推进 100 拍，挂载程序退出 6、不发 READY。
2. READ 推进 99 拍、SEND 再推进 1 拍，或 SEND 单独推进 100 拍：READ 成功、SEND 返回 TIMEOUT，程序退出 11、未入队。只在模拟监督方 RECV 时推进 100 拍，仍能消费该条消息：此处未复用首读期限，不代表真实 init 没有自己的期限。
3. 只向 READ、SEND 每笔通知收取固定的**模拟**成本，保留累计不足一拍的余数，其他环节为零成本。A 按 5,263 / 5,264 微秒等值：先通过、后 SEND 超时；10,526 / 10,527：先 SEND 超时、后 READ 超时。B 分别为 2,941 / 2,942 和 5,882 / 5,883。该模型只验证边界，不能当作设备延迟阈值、性能实测或 PIT 读数。
4. 首笔、首个 64 扇区批读或最后一次 GPT 备表的完成长度少一字节，GPT 备表、ROOT 或 B 的 HOME 受封存块返回内容变化，均拒绝并撤销视图。SEND 期间变更也阻止入队。RECV 期间变更则 SEND 已成功、RECV 返回 IO，未收到消息；此后测试回调明确取消服务，并未伪造 STOP。
5. 首读中改变活动任务的地址空间号，broker 返回 DENIED。首读中撤回原请求或更改请求句柄，broker 不再调用该请求的 finish，宿主随后模拟取消。无 issuer 对照在初始程序借出前拒绝，不是一次首读超时。
6. 初次 native 构建未指定已有的裸机 Rust sysroot，出现 `E0463: can't find crate for core`，补回对应工具链后重编通过。试跑 A 1 项、再跑 A 16/B 17 项通过；最终矩阵另开启登录文件相关编译条件（不读取登录记录），纳入以上额外模式。未读取真实块设备、未放宽时限、未修改路线图。

关键摘录（`99` 作为未调用的状态占位；故障注入报错是预期拒绝）：

```text
RESULT A mode=0 cost=0 code=0 bind/read/send/recv=95/95/95/95 read_status=0 send_status=0 recv_status=0 good=2/2 ready=1 received=1 stop=1 ticks=0 GPT=55 ROOT=40 HOME=0 sectors=1513 runs64=8
RESULT B mode=4 cost=0 code=11 bind/read/send/recv=170/170/170/0 read_status=0 send_status=11 recv_status=99 good=2/2 ready=0 received=0 stop=0 ticks=100 GPT=100 ROOT=43 HOME=27 sectors=2532 runs64=11
RESULT B mode=11 cost=0 code=10 bind/read/send/recv=170/170/170/85 read_status=0 send_status=0 recv_status=14 good=2/2 ready=1 received=0 stop=0 ticks=0 GPT=100 ROOT=43 HOME=27 sectors=2532 runs64=11
VIRTIO-BLK: FAIL invalid completion or I/O error
broker_finish=0 host_cancel=1
PASS total=49 writes=0 flushes=0
```

## 执行记录与复核方法

`Q` 为主仓外的独立临时夹具目录，`BARE` 是含 Rust 1.85.1 的 x86_64-unknown-none 目标库的 sysroot，命令从主仓干净检出执行。不是主仓 Makefile 自带的测试。使用 Debian trixie 官方签名索引核对三个 1.47.2-3+b12 的 amd64 包，再以 `dpkg-deb -x` 解至 `$Q/tools/local`，仅用于生成测试数据，不安装或代替受信制盘环境。

```sh
make VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 -j2 \
    RUSTC="rustc --sysroot $BARE" build/generated/os_build_version.h \
    native-storage-services native-init native-mrdsh native-logind
python3 "$Q/qa/fixture.py" data
python3 "$Q/qa/fixture.py" data2
for l in A B; do cmp "$Q/data/$l/disk.img" "$Q/data2/$l/disk.img"; done
for cc in clang gcc; do
    CC="$cc" bash "$Q/qa/build.sh"
    bash "$Q/qa/check.sh" "$cc" > "$Q/logs/$cc.log" 2>&1
done
cmp "$Q/logs/clang.log" "$Q/logs/gcc.log"
```

- 生成两份相同测试树，系统文件按 MRDSYS 固定顺序/权限，根目录和 home 为 0755，root 为 0700，均 0:0。用内存中的文件流喂给 `mke2fs -q -t ext4 -b 4096 -I 256 -N 256 -O none,filetype,extent,64bit,extra_isize,metadata_csum -E lazy_itable_init=0,root_owner=0:0,hash_seed=… -U … -d -`，固定时间 1798050328、固定测试 UUID。每次 `e2fsck -fn` 成功，ROOT 已用 66 块、独立 HOME 26 块。重复生成两盘逐字节一致；每轮测试前后摘要不变。
- Rust 宿主对象 `-C opt-level=2 -C panic=abort -D warnings`，配置 selection、system、broker、authority、mount_trace 与 login_files；内核 C、宿主回调为 C17 -O2，两轮分别用 Clang 与 GCC，GCC C 侧打开 UBSan，挂载程序 C 对象两次均为本次原生目标构建的 Clang -Oz 产物。对应代码：[服务](https://github.com/KSL-SERVER/MeridianOS/blob/b394545fab09739b6eed1ba32d4e9c9535233c8f/src/user/storage_services/service.c)、[代理](https://github.com/KSL-SERVER/MeridianOS/blob/b394545fab09739b6eed1ba32d4e9c9535233c8f/src/kernel/installed_storage_broker.rs)、[卷复核](https://github.com/KSL-SERVER/MeridianOS/blob/b394545fab09739b6eed1ba32d4e9c9535233c8f/src/kernel/installed_storage.rs)、[传输](https://github.com/KSL-SERVER/MeridianOS/blob/b394545fab09739b6eed1ba32d4e9c9535233c8f/src/arch/x86_64/virtio_blk.c)。
- 尚缺：同版真实已装部署下，真实原期限、两轮 pending、进程切换和实际通知/完成的对应关系；SeaBIOS 和 OVMF 各自的真实发布、服务收件和登录提示。不能用本报告判定旧来宾究竟在哪一段耗时。

## SHA-256

两次最终全量运行日志相同，构建无输出时为空文件摘要。仅列摘要，不保存原始全量日志和二进制。

```text
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  logs/build1.log
29b33bc0638b3680fd6102eb3b4053833e7cd8253dfb3abf10c0b9af7a05b8d6  logs/check1-A.log
b7a4e2be87968ad1c7e30d87a75beef6e3eabe26ca05371c988d3ce3b6b75848  logs/check1-B.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  logs/clang-build.log
6bfd1edf7d2da7611532edf0d4d0627940779788682ec12ff47da6f1f8f4fb54  logs/clang.log
ebc8e72fe6686509b5a480e89278a89fc248ccfe1736ebfbc6db5ad6914a9215  logs/fixture.log
ad206a440c8c36a46997f4c941ab682c0cca01b7c61f034b0d52012ffcef32e5  logs/fixture2.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  logs/gcc-build.log
6bfd1edf7d2da7611532edf0d4d0627940779788682ec12ff47da6f1f8f4fb54  logs/gcc.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  logs/hostpre.log
c698d5e4c85a7419bd5d5b0d94966ff85f07e14a448a1018aa3d58fee2dc9829  logs/native.log
4929ea1dee7739319a8e37343c2ff6e36c29ef83feb202f1269d943d15539b76  logs/native2.log
e297b01425dbda1108b92ae6ba2283b9fd10a2bfee8a42a8b9e8a01dc34d7dd0  logs/smoke1.log
baafd14ace9da4ca8e1390ae54d98f41e2a412afab9e231309c6144ee872064e  qa/build.sh
55abb5e375b37cffb28a48eaf0f6ffb0918d14d60a44c6b3914bac5b60863128  qa/check.sh
473ad9cd1191d71f8ba87ee6aadabd1b68f36f6328f61f80bd7f885abcddb730  qa/drive.c
e6e9176d3c445500229bb39b87764d3a3d9450f2976cfd447427ea8381928930  qa/fixture.py
89231c4b43f43bb0600aafd657d4d52df001370b15cd9d87a9db553ab9a032c2  qa/probe.c
7dc0dcda9b279afe3dbc175c02d73faab533a38abbc54d6f34256ad05c303a28  data/A/disk.img
637f1371b624fb9dcc9effa3de8c1afae02ab405de0ea41d70da0b4b55949d52  data/B/disk.img
504ed33f21ab3c117c4effc60fbe6a634fcafee0ffc5b60369cab78756162a26  repo/build/native-mrdsh/mrdsh
8cb88de7388e9e346b20c4f08acc20858dda41a88130c05321aa27de9e609162  repo/build/native-deviced/deviced
c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3  repo/build/native-init/init
d6d08e96b62d2aaa1b8edcca7af033a6e5a51ba43b9469bdb05eeed09d5b5d39  repo/build/native-logind/logind
c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9  repo/build/native-mountd/mountd
335345fc781b24d2e85e517ecab9899b2dd962c2c5e080dfc1dfbf51fd8a1585  repo/build/native-storage-services/mountd.o
c84619bd82dda262af54e076f06d07a1938f0344eeb511ad622e9033928052b8  repo/build/native-storage-services/service.o
e9e638eb3e22b5f14d01ce0b28aa512a5a22fcc0e70d1c733444579b67ea236b  tools/e2fsprogs.deb
9f5783fa48239e42260d41846fbc6c8b19c233251063524456096195660eaa09  tools/libext2fs2t64.deb
c5d38d71984c1bf774c1254238636e605fc4e0dc24d853f709921eb740327f4a  tools/libss2.deb
```
