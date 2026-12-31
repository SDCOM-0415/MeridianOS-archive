# 已安装系统：受保护会话的正式 Shell 发布回执（仅宿主）

2026-12-31。主仓 `22504834b79a1edd26bb6618adb4df6dc7025528`，测试树 `039733d6502e7fc77601b129886669b0e402e94a`，基线 `5de765bd5c2736d75bcb3faf3c6a903a58debf91`。独立 Linux x86-64 容器，rustc 1.85.1、Clang/LLD 19.1.7、GCC 14.2.0，未使用虚拟化加速。

## 验证边界

- 原受信申请沿用真实凭据登记、终端保管、专用核验线程、60 万轮 PBKDF2、`redeem`、`publish`、进程账本 `installed_session::open`、只读借用入口和同版 `/bin/mrdsh` ELF。经过原角色 1 校验、页表构造、密封和读回、IPC 主体、调度器发布和真实 PTY 方向。验证了控制台取得一次实际发布回执，**不代表首条用户指令已执行**。
- 上游服务组与监督收件、设备、存储挂载与 VFS 供数、独立授权、随机源均为宿主合成。设备及口令输入仅为测试，账户记录和秘密只通过管道及内存传递。调度器用 ucontext 替代架构切换；页框、内核根表、时钟、中断和退出事件由测试边界提供。没有把 Ready 入队当实际来宾收件。
- `service.py` 只在临时副本内为 `ready_login` 供给合成上游、占用前四个服务 PID、导出既有轮询；未替换 `installed_session` 和会话签发判定。链接器包裹实际提交、密封、调度点以注入故障；不据此声明真实来宾发生同样故障。接收到回执不保证下游交付；丢下游答复由原调度方主动取消。负例检查后续 PTY 刷新拒绝交付、终端隔离、仅一次撤回及脱栈回收，该套件单独不能证明所有资源均在首次刷新前已释放。
- **未验收**：部署审批及保管方、固定 logind 和受限请求通路、真实磁盘 ROOT/HOME、双固件首次 READ、服务组启动、登录提示、用户回合或持久化。未运行 QEMU、未制作启动镜像，无来宾截图。宿主结果不改变路线图状态。

## 复跑

从主仓根目录执行，`T` 为本目录绝对路径。按仓库说明准备部署工具链；以下两种 W 使用独立干净构建目录，宿主用例从 W=1 构建树执行。比对工具的两个参数均为含 build 的仓库目录。末尾可追加数字选择单例，例如 `bash "$T/host.sh" 300 319 325 337 340 345`。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
  INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED=1 \
  INSTALLED_LOGIN_WORKER="$W" installed-login-owner installed-root-base
CC=gcc OPT=2 bash "$T/host.sh"
CC=clang OPT=1 bash "$T/host.sh"
python3 "$T/compare.py" "$BASE_OFF" "$CANDIDATE_OFF"
python3 "$T/compare.py" "$INDEPENDENT_ON" "$CANDIDATE_ON"
```

## 宿主矩阵

独立 GCC 与 Clang 两档（C 均为 -O2，Rust OPT 分别为 2 与 1） 各通过 46×2=92 例。 300–345 每例独立进程，布局 1 为 ROOT 内 HOME，布局 2 为独立 HOME。

- 300、319 在原期限内取得唯一回执，核对请求、会话、视图和完整身份；实测 PTY 输入及回显，错任务取消/领取不影响原会话。319 为截止前一拍；确认后跨越旧口令期限仍可使用，原申请取消两次仅撤回一次。
- 301–317 覆盖篡改原申请、借用失败/重复、错 ELF/角色/视图、分配或 PTY 失败、过期、失联、封存流为零或错任务、服务身份或输入方向错配。
- 318、320–330 覆盖发布拍恰逢截止及回拨、已退出未回收、真实映射受损、HOME/视图/终端/READY 失效、账本返回成功后丢回执和回执前到期。331–336 覆盖组停止、独立许可撤销、发布后退出及发布前清理。337–339 在真实密封入口注入合法但错误的输出/错误方向对调、会话号、PTY 代次，已封存发布仍拒发回执。
- 340 旧来源只能由原轮询领取，不被同步入口消费。341–344 提交切换中到期、许可或申请失效、设备拒绝；345 在确认前模拟另一个任务查询绑定，不能据此获得会话。

```text
Host rustc 1.85.1 (4eb161250 2025-03-15) gcc (Debian 14.2.0-19) 14.2.0 opt=2
layout=1 publication 46 independent process scenarios passed
layout=2 publication 46 independent process scenarios passed
Host rustc 1.85.1 (4eb161250 2025-03-15) Debian clang version 19.1.7 (3+b1) opt=1
layout=1 publication 46 independent process scenarios passed
layout=2 publication 46 independent process scenarios passed
```

## 独立复核：首次 PTY 刷新前的撤回

独立复核另以 GCC 和 Rust OPT=0 重跑 318、320–330、337–339、345，A、B 各 16/16，通过，不与主矩阵相加。复跑只需复制宿主夹具，向 `host.c` 末尾追加以下检查，再在 `host.rs` 的 `let answer=session_v1::publish(id);` 后、再次尝试或调用 `healthy()` 之前调用。此时已完成一次借用、密封及调度发布；检查失败返回时已经一次撤回、隔离、释放 PTY 模块借用，不代表进程已退栈回收。

```c
void immediate_closed(void) {
    assert(!depth && !held && !pair_active && phase==OS_CONSOLE_ISOLATE);
    assert(loans==1 && sealed==1 && issued==1);
}
```

```rust
if matches!(m,318|320..=330|337..=339|345) {
    extern "C" { fn immediate_closed(); }
    assert!(answer.is_err());
    assert_eq!(withdraws(),1);
    immediate_closed();
}
```

命令（Bash，T2 为上述临时副本）：`CC=gcc OPT=0 bash "$T2/host.sh" 318 {320..330} {337..339} 345`。两布局均输出 `publication 16 independent process scenarios passed`。

## 构建与失败保留

- 最终显式核验档 PE 838656 B。独立复建与本地原始 SHA-256 分别 `a07b6d32d58409f51aba4e8a915a1a55fb16a27b4b158226061ff287632fadd7`、`4fcd860522dbc97b7ee33f666446f0618252015a20460922ecee986f5fb51c1a`，差 7 B，仅 CodeView RSDS GUID；调度对象 48/50 个非调试节相同，五个 ELF 逐字节相同。不能作为原始字节完全可复现或跨构建核准的证明。早期草案两次试链通过，PE 差 8 B 同为 GUID；随后加强 IPC 与已密封三方向读回，以最终版本为准。
- 关闭核验档与基线相比，PE 707072 B 逐字节相同，SHA-256 `af02f7a1ed0b630c4162d32f3255e4ead1aad680f3925b316a4280df320a76ae`；调度对象 47/49 个非调试节相同，五个 ELF 逐字节相同。
- 初次 GCC 用例编译因未用声明失败：`os_process_poll_v1 is never used`，移除多余声明。再试布局 1 案例 300 断言 `os_pty_init_v1(NULL,NULL,0)` 失败：测试在有保护的借用点初始化模块，改成由无保护的永久控制台预先初始化，A/B 均通过。缩减历史用例时误留 `impostor undeclared` 引用，删除失效的非本批次测试行后重编。以上均为宿主夹具问题，未为通过测试削弱产品判定。
- 首轮单例、300–339 及新增 340–345 加 300 冒烟重跑通过，不与最终全矩阵累加。仅保留原始完整日志的 SHA-256 和结论；不存映像、秘密、原始凭据记录或可再生中间物。

```text
e5bcf2da82f338295b317b82bdfdd0c522067e478be9ad8ec3eee390ef206d45  final-gcc.log
29c1ca07f967831fd99b8157b8726629bbecb2aa62e60c09ba40c63cc9288b9a  review-final-clang.log
d5f1294b8d933655495e737db9ec1e4dceaa0b161554c722d1724a18a5196887  draft1.log
43470d5e6532d4f8a53c0268c7dab4a375f51b29ca829612bfaf712340d000db  draft2.log
c567a7625c24ed189287e626ca51943e662f168c4a199646301d65630609bc7b  off.log
d90524101bbd0fcb805bec84bb7e9baa79ff3e103c48ce6962616ecacbaa71f9  off-compare.log
051dc2a714a6c37ea24e54a7267f5d50af4800d0b3e8e444192279963f51f6c5  t1.log
f0182d22d113b8cce0288b41ab873d086cdcc8e8d26ed01c038220e46549ac57  t2.log
bfe28ea4d0611336f66ad0da2ca2861ee908c971faac4b2caa4cb8b57a589379  t3.log
e421438d2d912579c2efbb998ad66129c1f42e0f24c362afee3eda6ad4549f2c  t4.log
9e5fd8dcc219d3c6d9ba4b51f1a9eb3b5aeaa2bf1508247d79ca9e8e21e903f5  t5.log
d18557e6fb7dc487b6755f4ea721b37af493e56cba1a65a5521bd76aa3fd6499  t6.log
9793d09fddd4cfac870c54ddc3c15f86629d63ec1982aabb257084a082bb8132  receipt-on.log
83ca607058de1951c8546eab4e81b345ce99c0b9c0d7070e1528a4dffdffea6b  review-compare.log
dbc170bc25cb20a6637459bee93c402a7b1f16cb5dde908eab883467ed633e5f  receipt-2.log
b5e83fea23ddc7a1c5c3c9ec5142a50a4a5500dd9f712eed3c07d450ffb1d057  review-compare2.log
d1ec4ac138c884d0589ff58a640620145b12313cc26965374dd2474a974456f2  independent-clang.log
0f0138ca83c3bdca7b46462d20dd736acc4880839f8fed5d9408c1949df7c6e0  review-immediate.log
```

### 根代理独立复跑

- 复跑候选 tree `039733d6502e7fc77601b129886669b0e402e94a`，补丁 SHA-256 `2c32571b58d61cb100c4db9f317269dd645ebfe4597413a7af79d797d0936bd5`。
- Linux x86-64 宿主：`CC=gcc OPT=2 bash host.sh 300 302 307 319 325 337 340 345`，A/B 各 8 项均通过，是重复验证、不计入总用例数。完整日志 SHA-256 `71b1fb6a5fb40ce9e57a994ab1d620c6c62abb7d3f060537990abebd21d23e20`。
- 独立干净开档、关闭档分别链接通过。开档未封存 PE 838656 B（完整构建日志 SHA-256 `eaad51a61a3d9712513adc29f59023f6910d2723e317ff17abbf9336fbe2ef3f`），不是可部署交付。关闭档 PE 707072 B 与起点完全相同，五份 ELF 全同，调度对象 47/49 个非调试节及非调试重定位/符号匹配（完整构建日志 SHA-256 `f5b9ac6d52a59f1d0030b29d3ff28b47b9d425977a5c6389e4e2a33685e082ce`；比较日志 SHA-256 `93db9b15d63392a610ba918b878e5e7dfa2f5a4f6ea8dd6e60f411a4a20f4912`）。

### 6.3 Astra Persistent 恢复后的独立终审

- 同一冻结 tree、同一补丁与七份宿主夹具均核同；干净重编后 `CC=clang OPT=1 bash host.sh` A/B 各 46/46，与先前独立复跑日志完全一致，不增加统计用例数。完整复跑日志 SHA-256 `29c1ca07f967831fd99b8157b8726629bbecb2aa62e60c09ba40c63cc9288b9a`。
- 未封存开档 PE 838656 B，SHA-256 `8dd248bac81c2ca6d5a5cb79e01dfd647eaa91917f8c0fe32e0ec80e6b046263`；与作者输出只差 8 字节 CodeView RSDS GUID，调度非调试节 48/50 及五个程序逐字节相同。完整构建日志 SHA-256 `e57817711c5462332619a0f04f22f4ad9b6ccc25763c07238fbc3a13d5373667`，完整比较日志 SHA-256 `a16dc3294c690d355a74eafedb073a22edf41f5320e5c6987018836b707a8864`。
