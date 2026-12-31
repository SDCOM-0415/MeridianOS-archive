# 部署核验线程：宿主边界与未封存链接

- 日期：2026-12-31。主仓：`c8d0a00f4c99f14217c02601b1771e7de2758143`。基线：683c99c28e9e6954e9beca81d935dd9049b8a77a。实测候选 Git tree：65a066786de01acb1af56f9cf42613f2ffe4a790。
- 本地 Linux x86-64 容器，Debian 13；Rust 1.85.1，GCC 14.2.0、Clang/LLD/llvm-objcopy 19.1.7，NASM 2.16.03。宿主脚本 Python 3.13.5；可执行文件比较也使用 Python 3.12.16。未启动虚拟机，不涉及硬件加速。
- **仅覆盖专用线程与控制台交接，不能据此勾选路线图。** 未使用生产凭据、独立核准介质或真实设备。未走真实用户态进程、实际服务组启动/收件、部署登记、熵源、磁盘、硬件中断抢占、登录提示、会话兑换、固件启动或重启读回；没有来宾画面，不附替代截图。未生成 ISO。

## 命令

在对应主仓根目录，先准备 x86_64-unknown-uefi 和 x86_64-unknown-none 的 Rust 1.85.1 目标库（实测使用同版独立裸机 sysroot 和按目标选择的 rustc 包装器）。S 指本记录脚本目录。BASE 是另一个干净的基线检出绝对路径，ONMAP 是临时文件路径。先在基线执行 worker_build 0，再在候选同目录执行下述 ON→OFF。

```sh
worker_build() {
    make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
      PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 NATIVE_SESSIONS=1 \
      NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 PROTECTED_CONSOLE=1 INSTALLED_AUTHORITY=1 \
      INSTALLED_LOGIN_FILES=1 INSTALLED_MOUNT_TRACE=1 INSTALLED_TRUST_RDSEED="${2:-1}" \
      INSTALLED_LOGIN_WORKER="$1" RUSTC="${RUSTC:-rustc}" installed-login-owner installed-root-base
}
(cd "$BASE" && worker_build 0)
worker_build 1
cp build/installed-root/kernel.map "$ONMAP"
worker_build 0
python3 "$S/compare.py" "$BASE/build/installed-root" build/installed-root "$ONMAP"
python3 "$S/off.py" "$BASE/build/installed-root" build/installed-root
! worker_build 1 0
! worker_build yes 0
! worker_build 2 0
CC=gcc OPT=2 bash "$S/host.sh"
CC=clang OPT=1 bash "$S/host.sh"
CC=gcc OPT=2 PROBE=1 bash "$S/host.sh"
CC=clang OPT=1 PROBE=1 bash "$S/host.sh"
```

## 边界与结果

- 主测直接编译源码，不修改产品。两档 C 均 -O2，Rust 分别 opt-level=2、1，均 -Dwarnings。真实 scheduler.c 及 Rust 调度策略、注册检查、受保护控制台/TTY、凭据保管、任务调度/唤醒/回收、读适配器与原核验库。宿主替代底层汇编切栈（ucontext）、中断/时钟与页分配（两侧不可访问页）；模拟 init 与 logind 的任务身份，直接绑定真实回调，不走实际服务组创建，登录存活检查用模拟 READY 与真实 os_console_current_v1。预检及受控读取走真实组资格函数，模拟组仍在 ABSENT，另验专用在途任务资格。模拟 VFS 同样在内层读取前再查一次资格。随机模块用单次消费检查和测试填充，不是实际熵。随机合成账户只走匿名管道，禁用 core dump，不输出凭据。
- 每档 A/B 各 110 个独立进程。覆盖不同长度正确输入、错误口令与传输失败分离，空轮询释放后同序号新任务，原期限与回退时钟、错组/错租约/错修订、重复提交/结果、防通用 join、同名任务拒绝、失去页表/栈/优先级/中断/保护/锁校验、配额及分配失败、停止、取消、派生后撤销。每次成功核验要求三次在途读（另有一次启动前预检）、一次取样和一次真实派生；仅回收后可见一次结果，不能用它领取会话。
- 24 号用例在获取模块后、第二次资格检查前推进到原截止，断言只发生预检，未再读取。100–147 号在三个记录交接及一次取样过程中分别注入截止、撤销、丢失就绪、窗口消失、授权失效时主动让出处理器、绑定或卷变化、解绑、终端断开等；取消时在途槽不参与下一次请求。
- 独立 PROBE 档只改临时副本。4 次交接 × 3 种复制后失效（恰到截止、全局撤销、撤回窗口）× A/B，每档 24 个额外进程。检查接收端 400 B 记录或 16 B 随机量在同一保护内已清零，先于保护释放；不证明寄存器、编译器临时区或被中断的派生即时清零。

```text
Host rustc 1.85.1 (4eb161250 2025-03-15) gcc (Debian 14.2.0-19) 14.2.0 opt=2
layout=1 worker 110 independent process scenarios passed
layout=2 worker 110 independent process scenarios passed
Host rustc 1.85.1 (4eb161250 2025-03-15) Debian clang version 19.1.7 (3+b1) opt=1
layout=1 worker 110 independent process scenarios passed
layout=2 worker 110 independent process scenarios passed
Host rustc 1.85.1 (4eb161250 2025-03-15) Debian clang version 19.1.7 (3+b1) opt=1
Probe only: post-copy expiry/revocation and destination erasure before guard release
layout=1 worker 12 independent process scenarios passed
layout=2 worker 12 independent process scenarios passed
Host rustc 1.85.1 (4eb161250 2025-03-15) gcc (Debian 14.2.0-19) 14.2.0 opt=2
Probe only: post-copy expiry/revocation and destination erasure before guard release
layout=1 worker 12 independent process scenarios passed
layout=2 worker 12 independent process scenarios passed
```

## 构建与回切

- ON 构建仅未封存模板，kernel.base SHA-256：09e7e8943a4e825bc347a17b4f7c4f4647804bc9ef44b718df181203a4aa83ef。OFF 与基线相差 8 B，只在 .rdata 的 RSDS CodeView GUID 内，不是完整二进制相同。核对所有其他字节、非调试 COFF 节内容与重定位。五个原生 ELF 的三个构建摘要均相同。三个 Markdown 改动的本地链接文件和新增主题锚点可解析，git diff --cached --check 通过。
- 按预期拒绝：未选 INSTALLED_TRUST_RDSEED=1 不能启用，yes 与 2 不是合法开关。

```text
PE baseline=fe84285bc235d86b10195767d1b34c16b815693e1b271789ac9d7944fc0bd972 OFF=ad4270da1a69ce8a849436f7db3381df758270956144c30c550133a560f76c84 raw_delta=8 outside_codeview_guid=0
.text raw_bytes=517120 changed=0 sha256=fb128aa839312d5e64c2ae38c9da0c003c76c3b0b29b4fc4f6704449bf55c2cf
.rdata raw_bytes=99840 changed=8 sha256=67fea12663b0d0582880c1fdb4f43e5918582e779ed59d2131439dd9fee0230e
.data raw_bytes=80896 changed=0 sha256=80451f2ccfddfa6dccf57787b0656cfd44f5b18f9b29989659c57337e38719ec
.early raw_bytes=4608 changed=0 sha256=c753259180f6caa4c40eac2fedfce1f9a52f29fa546c01758f4443212614986c
.mrdroot raw_bytes=512 changed=0 sha256=076a27c79e5ace2a3d47f9dd2e83e4ff6ea8872b3c2218f66c92b89b55f36560
.reloc raw_bytes=3072 changed=0 sha256=93851995ea19f8eb473d8ecfe6a252a6126a9c3bcf6ab33d87f0294618801a21
scheduler.obj full_equal=0 non_debug_sections=47 contents_relocations_equal=1
main.obj full_equal=0 non_debug_sections=59 contents_relocations_equal=1
process.obj full_equal=1 non_debug_sections=315 contents_relocations_equal=1
map symbols checked=9 baseline=absent OFF=absent ON=present
PE delta range 0x96d90 0x96d97 8
scheduler.obj stripped size 28800 28800 changed_offsets [4] count 1
main.obj stripped size 17401 17401 changed_offsets [4] count 1
process.obj stripped size 177924 177924 changed_offsets [] count 0
c59d7578fdf6024cf86fc0d0ce33cd4ab22508be9ed6eb76d9ea8415b9de67f3  build/native-init/init
c9f30d1ef19f79209bde4645f41a47d1bfe76755b058b62fc23f23efaae8eaa9  build/native-mountd/mountd
8cb88de7388e9e346b20c4f08acc20858dda41a88130c05321aa27de9e609162  build/native-deviced/deviced
b66ed5589733e04578595a09ad704182778e13f1dc94db3b5a7b19645d1f2c56  build/native-logind/logind
504ed33f21ab3c117c4effc60fbe6a634fcafee0ffc5b60369cab78756162a26  build/native-mrdsh/mrdsh
src/resources/resources.mk:163: *** INSTALLED_LOGIN_WORKER=1 requires INSTALLED_TRUST_RDSEED=1.  Stop.
src/resources/resources.mk:166: *** INSTALLED_LOGIN_WORKER must be 0 or 1.  Stop.
```

## 失败与重测

- 初次搭建 dev-host1：找不到尚未准备的 host.rs，未进入测试；一次本地脚本生成也在查找已裁剪的旧片段时失败（ValueError: substring not found）。补齐后 dev-host2、dev-host3 仅 case 0 在 A、B 各运行一次，不计入最终矩阵。
- dev-host4：开发中改写正在执行的脚本，两个布局虽已输出通过行，shell 末尾仍报 unexpected EOF while looking for matching double quote，退出 2，整轮弃用。固定脚本后 dev-host5、clang-all 与两个独立 probe 均重新执行并退出 0。
- 首次对比两个干净基线的 SHA 清单（base / baseline2）包含未去时间戳的 scheduler.obj，cmp 在第 2 行失败；kernel.base 与五个 ELF 相同。不据此声称 COFF 整文件相同。最终另按节、重定位和去调试后的非时间戳字节核对。
- draft、draft2、draft3 为审查期间三次成功的未封存试链，未替代最终 on1 记录。审查后增加复制后同保护复核和擦除、正常拒绝与传输失败分离、组检查后原任务资格复核、首次调度过晚立即撤销、检查失败不误报已排空，再按上述矩阵验证。

## 原始日志摘要

仅列关键结果与完整日志 SHA-256，不保存全量输出、凭据、构建物或中间程序。

```text
b79cda89939c5352ad0a8804cb652b409cce3eed7250f7eb302f1d7b8d3aa23b  base.log
cec69e0193e4af52d8a4ac5c33d53bfcbe4cdb13007fbe8be72b774e4d8a49de  baseline2.log
2f8066a1cf18938b6af0065da504b2a53a1da4f165d736cec38f9985c776c668  clang-all.log
59c835e2b891de6d2f913a039b055a77488ffcef8373507448a3f315dbd71c87  compare.log
075d0bf6db2b1187520f160342d636ab2ac687b76ce47cf9fc82c1d02263cd07  dev-host1.log
ff5c2e1ba24e159c4edd0941d6f43a80ddd617a0855b21a4379cbea1f7dac788  dev-host2.log
ff5c2e1ba24e159c4edd0941d6f43a80ddd617a0855b21a4379cbea1f7dac788  dev-host3.log
6cc4e6a8c62cf9c1bada083ab8f1b3ab8437b75c204072ab7a227a2753eca472  dev-host4.log
1e332bdbe04e4ba1ae192ad72af0b9323576672f668f59f02a5acc6862f7fc26  dev-host5.log
92a513d7ba3e7cc07b8bb0d05c3a02f7c66396c10326bda678483da1918f767f  dev-probe1.log
3e3a02982d796cb13703d6435fda59ab73db07586cb9f5c7b5f719927c87564c  docs.log
7e9728a5d73bd9ad1ba859a72d057c56e8db1f4237a90491d9c4f76c82f3799e  draft.log
5199b176deb3524a7834a34148348f04906ee47a680ea66dac77f0a90b86bcf8  draft2.log
52932ca71bcea06dca90bb7982581ffe663056fb33edadbc8b777daebe4abecc  draft3.log
55631df5efa7f3a3ef2d503026af2fa0b0a66dac27423894519d62e01676d2ec  flag-1.log
a8946f89551144a56413ea50c0335e95f14573e55922cbdf0ff42f3dca5d60a7  flag-2.log
a8946f89551144a56413ea50c0335e95f14573e55922cbdf0ff42f3dca5d60a7  flag-yes.log
d42e9c040fddcf6b580b3cb66809018165d8aa7a351729bbacbb695a0b0583f1  gcc-probe.log
350069f43773f7b0207c47c564849525441afedaf98f6dc57c727d4bb224334b  off.log
a24b6ae4a7ef1c51902c372d36d560d511b9d37366fb479dc3988938de0467bc  on1.log
2351da3409d53c424e9441be05ba07afd745159fa80b444fd9c937fca4aa29b0  strip.log

135311d1bf05d6d75c821247b631c3d7aa3c2be1fdf325dd70cfd83db413c0b7  base.sha
afa7cd85fd7d1f45d22870026ee2b1f30209c9b26eda133817768981bb98223c  baseline2.sha
9a4e2408e2caedfef22a21f7f9b4fe331f7614e0cf990a6e50dd91e3d79e0634  draft.sha
483d36d96ca054fa6991770a4b816492b7911874673642b38b79ce5ae323c706  draft2.sha
02f3b75873dee3f0b42a52eee3cfc319aadd900ac1a02b96c85093b55350ef8c  draft3.sha
95aac42e4f169c2b85ed5fb8d72b0d0b53b83ca6805acc95edf4d28535b70654  off.sha
e9b72fd1675dd8d1c718f2ad0f65512376a2dd2c4792036e14038c62c3c1b777  on1.sha

00290851905193c1028dafaa2d8305ec290b8f5b28fa8321d4de0f8165e387d6  compare.py
d694c9f3e84ee079d539ad9bac7b96eb093fa7a71bfc0659a834ffdf275a8acc  fixture.py
29cdeea9cb1357a994659ccea5bee72676b089d1a73388384009cf2f1e201a21  host.c
8ed8bfc74959b67e70513b3097203ec6b2f19f995dae769ad56fe06b963ba74e  host.rs
a0a8bad82b7cca03265a19c8f99722396addc382aa09d31081e3d7823633c426  host.sh
395e3984b2eb3fb39166fd59a9b9fa9bdfb25845fcb66121d43e446da9e50f7c  off.py
edd7b4eadd14a76a6632014de8443346f1247b5a5bde38d18a3d10604db19d8f  probe.py
531a9f06d47ee39d2209ef118bd57f950e7369c36fec781c9c8bed5cc8c54fba  sched.c
```

## 独立复跑

在独立干净检出对同一候选 Git tree 复跑：GCC O2 A/B 各 110/110，Clang O1 临时插桩 A/B 各 12/12，未封存显式档链接通过（不同构建目录的该次 PE SHA-256 为 `94c7c39eea9adf7948e48974ae69724c64e40a9f9086464376f2d53d056b88e1`，未批准或分发）。同目录 ON→OFF 与独立基线对照只有 PE 的 8 字节 CodeView PDB GUID 不同，三份 COFF 的 47/59/315 个非调试段及重定位相同，九个专用符号仅 ON 存在。初次本地工作树索引 stat 尚未刷新，应用补丁被拒，刷新后相同补丁通过；另一次把位置参数脚本误作 `--help` 调用提前退出，未执行比对；三入参复验通过。无来宾、ISO、tag 或 Release。

| 独立复验 | 完整日志 SHA-256 | 结论 |
|---|---|---|
| ON 构建 | `bb0fe495616b2cca67d8275b1529693acacd6b9a6da2729bc803527d14d28d8c` | 通过 |
| GCC 宿主 | `1e332bdbe04e4ba1ae192ad72af0b9323576672f668f59f02a5acc6862f7fc26` | 220/220 |
| Clang 擦除探针 | `92a513d7ba3e7cc07b8bb0d05c3a02f7c66396c10326bda678483da1918f767f` | 24/24 |
| OFF 重建 | `7a605e87618ff24b0028c28effbe647bd16169af39e924f016c16e133e9e5d8e` | 通过 |
| OFF 对照 | `59c835e2b891de6d2f913a039b055a77488ffcef8373507448a3f315dbd71c87` | 通过，只有 PDB GUID 差异 |
