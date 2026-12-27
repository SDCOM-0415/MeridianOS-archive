# 安装预览：挂载 / 设备服务排队期的控制台工作划分

2026-12-27，Linux x86-64 隔离容器，Rust 1.85.1、Clang/LLVM 19.1.7，未用虚拟化。对应正式基线 ea20b2188cb8bc793cb8447d9075864759831905；**以下仅为独立预览**，不是该提交已具有的能力。未执行 QEMU，无来宾日志、截图、介质、账户或登录测试。仅定位诊断，不是调度或启动修复，不勾路线图。

## 树、约束和读法

- 私有预览 547f641408ecae16279c897c83054b87df07edac → 914454b038a4bbaafd34af980b614276ca32387f；独立补丁 SHA256 d4f588802c088d356fd18ba551cde24c567d9e8c66b1520559b474088dc3ed1f，git apply --cached --check、git diff --cached --check、git write-tree 通过。仅动 docs/installed-init.md、src/kernel/installed_child_io.rs、installed_children.rs 和 installed_io_trace.rs。
- 沿用 INSTALLED_READY_TRACE=1 INSTALLED_IO_TRACE=1 和既有失败排空报告，挂载 / 设备每角色首次异常且取得完整首检记录时最多追加一行。没有记录不代表通过。无运行期进度输出、原始时点、标识、内容、地址或新增用户入口。
- 从交换入口至首次 pending 截止检查，READY SEND 则至第一次 first_deadline 检查。SEND 先前的 queue 桶还包括前一次取时到实际交换入口的发送方准备，此处不含。各列为同一窗口内的 PIT 样本数差分：loan 为控制台借用固定服务映像，read 为其他 BIND/READ，send 为服务 READY SEND，initrecv 为 init 收存储服务就绪，control 为其他轮询 / 空闲刷新，rest 为其余控制台工作（含自身首次检查前的准备），nonconsole 为工作线程和空闲任务。轮询类只计存储适配器调用，含 VFS 引用取得与归还，不能直接据此认定读盘。桶 1..7 为 0、1–9、10–24、25–49、50–74、75–99、至少 100 拍。不要直接加桶值；角色等待可重叠，不能跨角色累加。
- 复用现有 os_scheduler_load_v1 的 BSP 已确认采样，不新增时钟读取、IRQ 回调、调度点、授权路径、重试或限制放宽。该快照短暂屏蔽中断并扫描最多 126 个任务位，有观测开销。在 BUSY/VFS 独占期间让出不能令下一笔票据获得同一消费端，不在此处或 DMA/账本借用时插入让出。

## 宿主验证

以合成服务构建标识执行 rustc --edition=2021 --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks，入口 src/kernel/process.rs。目标对象另加 --cfg os_installed_authority --cfg os_native_handles --cfg os_native_streams --cfg os_native_sessions --cfg os_installed_login_files --cfg os_installed_login --crate-type=lib --emit=obj -D warnings -C panic=abort -C opt-level=s -C no-vectorize-loops -C no-vectorize-slp --target x86_64-unknown-uefi -C no-redzone=yes。单独对照诊断全关、只加 --cfg os_installed_ready_trace、再加 --cfg os_installed_io_trace。没有链接整机 PE。

- 非 IO_TRACE 两档各自 cmp 逐字节一致。IO_TRACE 开启时 llvm-size 进程 text 78100→79581 B、data 20827→21018 B，BSS 34 B 不变；llvm-nm --undefined-only --demangle 仅增加已有 os_scheduler_load_v1；llvm-objdump -r 中 os_ticks 均为 9 个引用，没有新增 panic 或越界依赖。初次对照目录漏 SDK，编译失败；补入同树 SDK 后上述三档重跑。
- 宿主仅隔离副本插入测试入口，使用上述基础参数和双诊断，--test -D warnings -C codegen-units=1 -C opt-level=2 -C overflow-checks=yes -C strip=symbols，链接 clang -I include -std=c17 -O2 -Wall -Wextra -Werror 的宿主夹具。逐例以独立进程 TRACE_MODE=N 运行 --test-threads=1 --nocapture。调用实际账本 dispatch、parent_io、exchange、park 回调中的 poll、pending、finish、spawn 和现有调度器 os_scheduler_load_v1 函数正文；停泊、映射、IPC 授权、借用、存储、低层 IRQ 和采样计数为合成输入。原分段夹具另链接实际驱动计数函数，未执行驱动事务。最初截取计数函数时少取末三行，cmp 拒绝，修正到 256–285 行并核对逐字节一致才运行。
- 两树各 15/15 调度交叉（0..14）、54/54 分段（0..17、100..117、200..217）、28/28 FIFO（0..27）。对照状态、借用与轮询顺序、原报告和分段夹具原时钟调用数均一致。模拟先入队的 READ、BIND、READY SEND、父收就绪、停止、设备控制；模拟较早设备控制与借用连续出现；首检到期（52）与二次检查到期（62）都只计首检前。饱和、倒退、快照调用失败或分账超出窗口均不出额外行。旧首错锁定、超时、取消、撤销、VFS 释放失败、同一 FIFO 顺序不变。

合成关键输出（不是来宾）：

    case=0 order=241 state=52 bins=[4, 1, 1, 1, 5, 3, 3]
    case=1 order=21  state=52 bins=[1, 5, 1, 1, 1, 3, 3]
    case=3 order=21  state=52 bins=[1, 1, 5, 1, 1, 3, 3]
    case=4 order=21  state=52 bins=[1, 1, 1, 5, 1, 3, 3]
    case=7 order=21  state=62 bins=[1, 1, 1, 1, 5, 3, 3]
    case=8..14 state=52 bins=[]

order 中 2 表示较早请求、4 表示借用、1 表示待观察的挂载请求。case=0 设定设备控制占 55 拍、借用占 26 拍，其余控制台 12 拍、非控制台 16 拍；合成调度器计数与原模拟时钟独立，不能据独立输入加总推断真实时长。

完整日志 SHA256（原树 / 新树）：

    0b8a962c7ba5f54d8da71aa7d37ee024fe13f32dc1cebb08ba7cd89cd9a87074  owner-base.log
    60403b919896c63ae77293149ab8ee7dcd88a1e18703327c015f436bae076975  owner-work.log
    dd7f6eda01c4745c5a21b8e37c314b934b3a5090e3684ad6d01d71343e146148  span-base.log
    92c52a63eea6e616ce4337527eea4973845de70cea471ade2987ca2d5240c3f3  span-work.log
    3f4bb7e6f7d7b683d105c42715f746f43ca30972324c90e2ce42fafe87bfd384  fifo-base.log
    e1c4611835613a57477d29030063bb81939c5bc6d71099d197e25fa21e87431d  fifo-work.log
    a85d142c6baa4b3f47dc29832936733c6c18ed84a9fb6ef2200839a904ab4663  compile-missing-sdk.log
    9d948c6b0c32196aa048a1077986b6d55a3c2c325728e372dafa2bf06c841dbd  compile.log
