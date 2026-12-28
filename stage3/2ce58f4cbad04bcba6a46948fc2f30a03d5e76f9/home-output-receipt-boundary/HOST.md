# 3A-4：MHO1 暂存回执重号后的终止行为

- 日期：2026-12-28。基线主仓 `6a17bb67914f6e2c55e27e25682e11e7c5308218`，基线树 `4b6b2ed7475b8dde4ff76a708145b556bc5ffc62`，受测候选树 `74d490253cfc149b60586298bdeefc70d3c0b2cd`。
- 环境：隔离 Linux x86-64 本地容器，GCC 14.2.0（-O2、UBSan、不可恢复）、Clang 19.1.7（-Oz）、Rust 1.85.1、LLD 19.1.7。宿主测试和独立目标交叉链接，无虚拟化、无截图。
- 仅测试 Shell 私有循环、MHO1 编解码及 SDK 字节处理。用独立整型槽号和内存字节回调构建单元状态；没有部署程序入口、系统调用、进程派生、服务、账户、凭据、批准、文件或设备。未执行目标 ELF，不涉及来宾、登录、磁盘原文件保留、真实提交或跨重启验收。

## 复现

在主仓根目录对基线和候选分别执行；`check.sh` 与 `mho1-stage.c` 同目录，`RUSTC` 为能为 x86_64-unknown-none 生成对象的本地 rustc（本次使用已有目标 sysroot）。候选交叉链接加 `-B` 强制重建。

```sh
bash "$TEST_DIR/check.sh"
make -j2 RUSTC="$RUSTC" native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc
sha256sum build/native-mrdsh*/mrdsh
```

每条输入以 `echo` 输出 519 字节可区分的字母序列和一个 LF，使用 `>` 或 `>>`；下一行 `exit 7` 是探针。检查每个请求的长度、期限、请求号、填充和数据，单次 WRITE 上限 256；明确失败只记录错误，传输不明必须停止且不重放。使用空闲独立检出重放补丁，`git diff --cached --check`、树号与宿主结果复核通过；主题文档标题、链接及围栏未变。

## 结果

初版测试桩漏记正常退出要关闭的固定槽号，四组均在未处理调用断言处终止，不计为系统测试结果。补全退出 CLOSE 顺序和次数断言后，用同一测试重新验证：

- **旧版**：两个编译器的非 IPC 档各 680/680；IPC 档各 680/684。四例为两种模式各覆盖委派号与收件号。第一条已经拒绝且无写入、无收尾，但又读取探针 7 字节，最终状态改成 7，并非错误地提交文件。
- **候选**：GCC、Clang 各 680/680（无收件箱字段）及 684/684（有字段），合计 2,728/2,728，重放不重复计数。重号均停止，返回 BAD_SESSION、125、IO，仅一次报告，未调用 WRITE、COMMIT、ABANDON，不读取探针；再调用循环仍不能继续。
- 每档还覆盖 54 例传输或回执不明、96 例定义内的明确错误状态、512 例正进度写入（每种模式分别限制每次接收 1 至 256 字节）、6 例首段后零进度、超额返回或 I/O 失败。正进度续写只传剩余字节。写入失败仅请求一次 ABANDON。显式提交或放弃失败单独保留 finish_error，不覆盖先前的写入问题，不当作成功，不推断存储状态。

关键输出：

```text
old: FAIL mode=1 alias=17 fault=0 phase=0 first_status=125 stop=2 code=7 extra_reads=7 reports=2 writes=0 final_op=0
old ipc_fields=1: cases=684 slots=16 ambiguous=54 explicit_errors=96 full_data=512 write_aborts=6 failures=4
new ipc_fields=0: cases=680 slots=12 ambiguous=54 explicit_errors=96 full_data=512 write_aborts=6 failures=0
new ipc_fields=1: cases=684 slots=16 ambiguous=54 explicit_errors=96 full_data=512 write_aborts=6 failures=0
```

四个只读目标 ELF 均交叉链接通过。默认、command、output 三档 SHA-256 分别不变；仅 ipc 档改变：

```text
default    51eed3b7e62edb02998bae493d5442d4dfd9aff20073b22d925f262232920cb2
command    3522e1fc4e32b8074d69137d93c7512e8d6edcfe2a97e95bce965f7bdf354d8f
output     bf45d7a988e59bd3eea5a1e18f206cd5f235309ea502511b09ba1536d6f4edf5
ipc before be735f3fc54bd57d700fc3c762784fa8d82e54c73da9dff80d513cc6bbe1a55d
ipc after  0827eac1b2f7d15d9ee6ff65ffa305262a47539988faed4c43e94a0882bada41
```

全量日志仅留 SHA-256 与上述结论：

```text
2a29f9deec08d6853113576e61628451049ccb0540333beafc28b218706368ae  fixture-v1.log (无效测试桩)
23626618ad8660f7220982073dda93b603b94de26f543e76d9e555d231c1c3b3  base.check.log (发现差异)
1ba156f0dd5e9da03d77cc955bc483364c80425d42e608408c66e3eca4b3116d  candidate.check.log (通过)
5a8139621cd18811ff2dbf15f74ec2d4f911613948f1117e9ffd71c5da9d65d0  base.make.log (通过)
14223593838038f925c200b2e5fc4a1cbdbe63d27047018594728f92e828bd06  candidate.make.log (通过)
515eba7366e75b582977732c9f609d7c751c74ddc677df2c1bcdb18812c6b57d  base.elf.log (对照)
6d333a71362037a3a885910d7ebd6eec9c1d11df7e452e39e94379e460f58657  candidate.elf.log (仅 IPC 改变)
b70da22242baa6934d9b61ba9fbbcaf9797b96c085cbfb176792e62885ae3010  replay.log (独立检出重放通过)
```

发布复核：主仓正式提交 `2ce58f4cbad04bcba6a46948fc2f30a03d5e76f9`。另一个干净检出独立运行基线和修订，报告摘要均与上表一致；发布前又成功静态联编 IPC、HOME 输出、只读主机名和 uptime 的组合，未封装模板 690688 B，.mrdroot 逻辑 256 B / 原始 512 B 均为零。没有启动、真实保存或跨重启验证。

```text
23626618ad8660f7220982073dda93b603b94de26f543e76d9e555d231c1c3b3  .qa/before.log
1ba156f0dd5e9da03d77cc955bc483364c80425d42e608408c66e3eca4b3116d  .qa/after.log
9451d6dfb3de073136d40aaeb08218fc66a2b267d55d6c91a6b215efbbd7438b  .qa/template.log
d7d266dd157086f98b0e23f9e46d0d3e1b8f30565430aba980f2d15eb3c8ee9f  build/native-mrdsh-ipc-hostname-uptime/mrdsh
1ddc277795b5b359a09e631f73db127ec9e5d101959f47457620f25daabdb93d  build/installed-root/kernel.base
```
