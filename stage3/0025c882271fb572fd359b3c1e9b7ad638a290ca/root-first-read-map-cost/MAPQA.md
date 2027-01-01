# 首读两次 pending 之间的映射核对量级：构建和解释

2027-01-02（北京时间），主仓 `0025c882271fb572fd359b3c1e9b7ad638a290ca`。隔离云容器，x86-64，Clang / LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU Make 4.4.1、Python 3.13.5。只在独立导出目录临时替换诊断入口，不修改检出或生产代码，不构建部署档或 ISO。主仓 Makefile 验证固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。

## 复现

在已检出的主仓执行，QA 指向本目录（包含 mapqa.c 和 stage.py）：

```sh
export VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328
work=$(mktemp -d)
git archive 0025c882271fb572fd359b3c1e9b7ad638a290ca | tar x -C "$work"
cd "$work"
make -j4 native-init native-mountd
make -j4 tools
python3 "$QA/stage.py"
make -f Makefile -f mapqa.mk -j4 EARLY_ELF=1 EARLY_RUN=0 NATIVE_GATE=0 PROCESS_TASKS=0 bios uefi
objdump -dr build/obj/src/kernel/user_space.rs.obj | sed -n '/<os_user_space_query_v1>:/,/^$/p'
```

## 核对口径

- 已发布的 init 和 mountd 都存活、BIND 已成功、仅挂载服务在场、使用常驻核准方且未撤销时，按 `installed_children.rs::{parent,live,check_workers}`、`process_init.rs::Source::inspect` 和 `installed_authority.rs::{current,resident_slots,Book::job,Task::held}` 静态推导。令 I/W 表示 init/mountd 各一次完整的映射核查，L = IIIIWIW，即父核对 1I，项表前、中、后各 1I，映射 1W，任务核准 1I+1W。只适用于已发布的运行分支，预留态、其他核准方或其他工作进程不通用。
- 取 `installed_child_io.rs::Exchange::check` 中两次检查绝对截止的时钟之间。第一次检查后至 sample 前：输出预检 W、`Registry::step` 的 approve L，共 8 次（5I+3W）。sample 后至第二次检查：refresh L、pending 内 live L 和 mapped W，共 15 次（10I+5W）。合并是 WLLLW，共 23 次。不存在盘 I/O 的测试中只复现这个**映射顺序**，不执行请求流或部署核准；这是静态归因而不是挂载服务实测计数。
- 以当版本两份独立 ELF 的原始字节作只读输入，均不执行。实际调用 staging `create`、`query`、`destroy`。检查映像/栈/表页分别为 3/4/5 和 2/4/5，两个不同的根，回收 23 帧后旧句柄无效。原样使用内核页表、物理页分配、ELF 解析与 user_space 源码。user_space 使用与已安装版本相同的 `-C opt-level=s`，未启用部署功能；不是部署二进制。静态核查生产 query 路径含一个 Map::intact 调用点；每次成功查询都执行全量校验。两份完整 ELF 在诊断 PE 中各出现一次。
- 每组测量 n=8、15、23 三个**独立**窗口；r=0 每窗 1 轮，r=1..3 每窗连续 32 轮，合计 (1+3×32)×(8+15+23)=4462 次定时查询。计时内不打日志。PIT 100 Hz 的零拍不代表零开销；汇总时按 n 分别加总三组 32 轮后除以 96，不能把三个窗口相加当成一次实际请求。带 lfence 的 TSC 只作同一来宾相对对比，不换算墙钟。包含 query 的抢占保护、查找、完整扫描、返回布局、核对及循环开销。不能解释为纯 Map::intact 耗时，亦不能替代实际挂载、首读、READY 或登录，更不能直接从旧树超时数中扣减。无部署保管方、凭据、服务调度、根卷或数据盘。
- 通过要求：两种固件各自实际启动、出现 12 条计时、回收并输出 `MAPQA: PASS`；单独构建不满足此要求。固件实测及截图以本批 RESULTS 为准。

## 构建结果

构建、固定原始 ELF 校验、对象调用点与输入比对通过；主仓副本未改。原始日志和文件 SHA-256：

```
5b7018241438b37d6c79276c4f0a395fb2dabf62ceff9a7e8f4040598929a0b0  mapqa.c
ac2242bb11ce45a1abe6630a7366076c70a5dfb1bb5f835932d2db18fa6ec29d  stage.py
4666b7b91274402570a7524aa337a86911e827bbec27677e2c016a8f5238d982  elf.log
db6bb54432339d31854d66294b745b9549c2f221c721fbd8dc829a7c0282d597  tools.log
38b7bbb4788a7ef10bd90083790d30ffac622174f3002a3ecaf4a6ae808ef222  build.log
c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3  build/native-init/init
c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9  build/native-mountd/mountd
17120891f7f0e820e9aec49de3e032aa7b81132c0230e35b1e79c9237fbdc3fd  build/esp/EFI/BOOT/BOOTX64.EFI
c4c0ff4ce91e266576c9fead60ec26f628d9e7e5f504fd24134257fc8d097289  build/meridian-bios.img
882d6fcb09078307d066e27c5894c0f151ef8bcb3326a2f271f348fd8c605572  build/obj/src/kernel/user_space.rs.obj
c0a8d275a241dd57735c319707ff9a9e95558e5c075435c20adf832102743cc9  audit.log
```
