# 根卷首读：进程交换、FIFO、绝对期限与 READY 收件（仅宿主）

- 2027-01-01；主仓 `30d908dfe861e9999e654a1b3ff94a48701cc1ab`，tree `7eab35341f1529684fc047bb41d415b9185cfaf0`。不是后续观测提交的复验。
- Debian 13 x86-64 隔离容器；Rust 1.85.1、GCC 14.2.0、Clang 19.1.7、NASM 2.16.03。每例独立宿主进程，无虚拟机、硬件加速、固件或磁盘。无图形输出，不造截图。
- **四档各 58/58，共 232/232 次断言通过。** 同一 29 个场景各跑 A（ROOT 内 HOME）、B（独立 HOME）两套合成视图，不是 232 个不同场景。
- 只证明原路径如何判定请求、超时、撤权和收件。未测真实时延，未复现或归因旧来宾超时，未验证真实部署、服务组启动、登录或阶段 3A 验收。

## 实际执行与模拟边界

1. 24 个场景运行原 C `mrd_storage_entry_v1`、`service.c`、`mountd.c`、SDK bytes/start_data。其余 20–24 号直接从进程分派门注入相互交错的合法调用，不运行 C 入口。init 始终由宿主模拟调用者，经原 init 进程分派，未运行 init 程序。
2. 原 D-028 解码、`process_native::dispatch(call,true)`、`live`、`Source::inspect`、常驻授权者、`Exchange` 分配/停泊/取回、`io::poll` 最早序号选择、`pending`、`finish`、`complete_poll`、`revisit`、C `os_boot_storage_step_v1` 借还适配、`Registry::step`、`Mounted::sample`、IPC v1 有向队列与 init 收件位均为生产代码。未替换上述函数体，未改变期限，未开计时观测档。
3. 仅在从干净索引复制的临时树追加测试代码：`process_native.rs` 暴露调用上述分派的测试包装；`installed_child_io.rs` 追加 `qa/exchange.rs`，模拟已存在的两条任务记录、寄存器/传输、单线程调度、映射、抢占深度及时间；`installed_providers.rs` 追加 `qa/providers.rs`，使用可撤销的内存条件、始终拒绝登录绑定；`installed_storage_broker.rs` 追加 `qa/reader.rs`，只预置未部署的内存账本、两个合成布局与编译用摘要，卷记录不可编码。测试仅在 Linux x86-64 专用配置运行，不生成内核、安装包或可引导产物。
4. 已就绪的上游是夹具前提，不是验收结果。没有读取、核准或发布实际 PE、镜像或身份，没有启动真实服务任务。物理介质、块校验、盘点、访问器、几何与模块引用用受控回调；`qa/module.c` 只提供验证 VFS 借还参数的宿主替身。无实际账户、凭据、硬件系统调用、上下文切换、并发竞态或磁盘 I/O。测试时钟只按故障点跳变，不能据此推算任何一段的真实耗时。
5. 初始观察名义频率 100 Hz，首读起点 100，绝对终点 200。一个成功首读的六次读钟依次为入队前、首轮 pending、首次代理检查、采样末、次轮 pending、再次代理检查，`clocks` 是读钟次数，不是 tick 时长。BIND 是独立一次请求。READY SEND 的 ABI 期限为 0，但代理两次核对首读保存的 `first_deadline`；init 收件使用自身期限。成功用例先收件，再通过原进程分派发送 STOP，使 C 入口正常返回。

## 区分结果

| 用例 | 实测断言 |
|---|---|
| 0、19 | 正常或首读采样末到 199；首读仅一次停泊、一次选票、一次采样、三次映射预检、一次 184 B 输出。SEND 和 init 收件各另采样一次；仅在收到 8 B 后设置对应 ready 位。 |
| 1、2、3、4 | 分别在停泊后选票前取消、入队前到期、第一次 pending 到期、首次代理检查到期。均无首读采样和交付；取消返回 12，三类到期返回 11。 |
| 5、6 | 第二次 pending 或再次代理检查到期；均已采样，但首读未交付、序列未前进。5 号把首轮 pending、采样末、次轮 pending 的时钟分别设为 111、195、200。 |
| 7、26 | 在首读完成后的模块归还或唤醒处到达 200。首读已返回 184 B，随后控制检查后的 TICKS 仍会令 C 入口返回 6，不发 READY。不能仅凭退出 6 判断是否开始过采样。 |
| 8、9、10 | READY 的首次、再次代理检查分别到期，前者无 SEND 采样，后者有；两者均未入队，C 返回 11。若最终检查为 199、已提交后才到 200，则 SEND 不回滚，init 能以独立期限收件。 |
| 11、18 | 首读或 READY 采样期间使合成授权来源失效。拒绝并撤下挂载服务的绑定，无有效收件。 |
| 12、13、14、28 | 首读 VFS 借用失败未采样；首读归还失败时输出回调已复制一次，但实际回复为 DENIED、视图撤销，不能称成功交付，也不能称内存未写。采样失败以及 SEND 后归还失败同样撤销并重置 VFS；无 ready 位。 |
| 15、16 | 首轮或次轮拒绝输出范围预检，均返回 RANGE；分别零次和一次采样，均未复制。 |
| 17、27 | SEND 入队后，init 在第二次 pending 到期或收件停泊后选票前取消，消息仍在队且进程 ready 位为零。随后为结束测试另行取消工作者 STOP 等待，故其出口 10 不是原丢失收件的错误码。 |
| 20、21、22 | init 在 BIND 前发起有界收件。正常由 SEND 提醒后换新序号、沿用原期限重试；init 先到期则无收件。SEND 被期限拒绝也能促使等待者重查，但不会代为入队或设置 ready 位。 |
| 23、24 | 两个实际分派调用由生产 `exchange()` 生成不同票，无手填选中槽。23 号先 BIND，较早的 init RECV（终点 500）与挂载首读同时待办，首轮生产 FIFO 选择已授权的 init 票，走已绑定代理的空收并保留停泊。**夹具此时将时钟从 100 推到 200**，下一轮选首读，第一次 pending 即到期，采样为零。随后空闲刷新至 500 唤醒 init。24 号反转先后，先选首读并成功复制，后选 init 的非阻塞空收；READY 入队后新收件成功。不能把注入的 100 拍说成前票实耗。 |
| 25 | BIND 次轮 pending 到期，不建立绑定，也没有随后的首读。 |

## 重跑与关键日志

从本目录执行，`SRC` 指向上述主仓的干净检出，`Q` 为新建的空白输出目录。各个子目录由构建脚本新建；不在主仓运行写操作。构建脚本在临时副本追加的唯一测试模块和编译参数均随附。

```sh
for cc in clang gcc; do
    for o in 0 2; do
        b="$Q/$cc-$o"
        bash qa/build.sh "$SRC" "$b" "$cc" "$o" > "$b.build.log" 2>&1 || exit 1
        bash qa/run.sh "$b" > "$b.log" 2>&1 || exit 1
        grep '^EXCHANGE ' "$b.log" | sha256sum
    done
done
```

`status` 是首读、READY SEND、init 收件三项的原生状态，999 表示未调用。直接分派例的 `exit=999` 表示未执行 C 入口。`reg` 依次为 0 视图无效、1 无挂载绑定、2 已绑定未完成首读、3 已记录首读、4 READY 已入队、5 已收件。

```text
EXCHANGE v=2 case=0 exit=0 reg=5 ready=1 status=0/0/0 read=park:1 pass:1 clocks:6 sample:1 dest:3 copy:1 ready_sample:1 init_park:1 init_sample:1 reset:0
EXCHANGE v=2 case=5 exit=6 reg=2 ready=0 status=11/999/999 read=park:1 pass:1 clocks:5 sample:1 dest:1 copy:0 ready_sample:0 init_park:0 init_sample:0 reset:0
EXCHANGE v=2 case=7 exit=6 reg=3 ready=0 status=0/999/999 read=park:1 pass:1 clocks:6 sample:1 dest:3 copy:1 ready_sample:0 init_park:0 init_sample:0 reset:0
EXCHANGE v=2 case=9 exit=11 reg=3 ready=0 status=0/11/999 read=park:1 pass:1 clocks:6 sample:1 dest:3 copy:1 ready_sample:1 init_park:0 init_sample:0 reset:0
EXCHANGE v=2 case=17 exit=10 reg=4 ready=0 status=0/0/11 read=park:1 pass:1 clocks:6 sample:1 dest:3 copy:1 ready_sample:1 init_park:1 init_sample:1 reset:0
EXCHANGE v=2 case=23 exit=999 reg=2 ready=0 status=11/999/11 read=park:1 pass:1 clocks:2 sample:0 dest:0 copy:0 ready_sample:0 init_park:1 init_sample:0 reset:0
TOTAL=58 FAILED=0
```

四档 `EXCHANGE` 行 SHA-256 相同：`df95256b9802238eb7316c561ecbe247dad2e9e019b4c69518324773589c0ca4`。原始测试日志另含运行时长，摘要可因时长改变。构建通过均无输出（空日志 SHA-256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`）。

| 最终档 | 结果 | 测试全日志 SHA-256 |
|---|---|---|
| Clang O2 | 58/58 | `365951baa0ce4de5bf20df910d4cfc6a9719b715f7b12a044c65d1fd0013d68e` |
| GCC O2 | 58/58 | `365951baa0ce4de5bf20df910d4cfc6a9719b715f7b12a044c65d1fd0013d68e` |
| GCC O0 | 58/58 | `10d8aef1527a95de0c554a95a4213463cdc4eb009100c138073458bc23c40ff2` |
| Clang O0 | 58/58 | `ffe4f061e2c6c0ee823cf50c67d337addea36af64a3a4b565afb58c2c06b4797` |

### 夹具开发期记录（不计入最终次数）

- 首次仅试编译、还没有调用者：`qa_dispatch is never used`，`-D warnings` 如期阻断。完整日志 SHA-256 `eeb0513c22bc843a4278b042dc518086ca0bb42a71b439b7d62ab167351ad99d`。接入调用后两套 `CASE=0 VOLS=1/2 test --nocapture` 探针均通过，日志分别为 `84b5332a5ea721fb54515f73cf6b5d2796c21ca9562cab1fee771be7ea6ee788`、`14e75613868f544d99488da7edb6c156d4196fcdc7231fc556236bccf1d1f980`。
- 首次探索运行（Clang O2，同一循环，未加最终汇总断言）：56 次返回、2 次失败，均为 23 号。夹具把空闲刷新误当成必有选票，报 `selected ticket`，全日志 SHA-256 `41d209a0b33d367dc07e2339b1f89d4e92934f072e714a32a630081777089a90`。只修正夹具：允许此例一次无选票的空闲轮，核对 init 仍停泊和原截止已到；未改生产选择逻辑。
- 加入各例断言后的中间版，Clang O2、GCC O2、GCC O0 各 58/58；前两档日志均为 `365951baa0ce4de5bf20df910d4cfc6a9719b715f7b12a044c65d1fd0013d68e`，GCC O0 为 `11e1880a22dbb6226607c5e717f760f570505bbca796ef6aad7ee7c6ee9459b8`。最后收紧测试配置、启动帧传址、两票顺序及原期限断言，使用干净索引复制，细分 5 号时钟，按上表重跑四档。
