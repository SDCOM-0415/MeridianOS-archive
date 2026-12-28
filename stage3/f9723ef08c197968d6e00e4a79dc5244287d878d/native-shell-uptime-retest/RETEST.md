# 固定 Shell uptime：在当前标准流契约下复测

2026-12-28（UTC+8），主仓 [f9723ef08c197968d6e00e4a79dc5244287d878d](https://github.com/KSL-SERVER/MeridianOS/commit/f9723ef08c197968d6e00e4a79dc5244287d878d)，树 `02fc47ffc4eef5b42dbfe85263988af8e983a1d3`。**仅宿主回调和静态构建**，无代码提交。没有运行目标 ELF、QEMU、真机、登录、真实 PTY 或 HOME，故无来宾截图，不作端到端验收。

- 原候选与主仓 `d0d690556c31bd52f97b7192809c641fc9b364b1` 的补丁字节相同；[原始存档](https://github.com/SDCOM-0415/MeridianOS-archive/tree/ff885a1276524e7ae2401721d8ffa6489e4fa72b/stage3/d0d690556c31bd52f97b7192809c641fc9b364b1/native-shell-uptime) 9 个文件的 Git 对象和本地原件逐一相符。旧补丁在新树上正向检查不适用，未重复合入。
- **旧断言失败**：`gcc stream hostname=0 uptime=1 check 692: status=125`，诊断 `mrdsh: invalid operation result`，断言退出 134。旧用例将非空 WRITE 的零进度和超量与普通 I/O 错误一起按 1 处理；[3a87435](https://github.com/KSL-SERVER/MeridianOS/commit/3a87435564c8e99c1af4a6e1b1e8254ca357b66f) 已明确前两者为协议错误 125，普通失败仍为 1。只在新测试副本中改这两个预期，原档案不变。
- 修正两项预期后通过 32 档（两编译器 × 4 种前端 × 主机名/单调时间各开关），共 11,312 次输入流，含跨档重复。10,352 次读数请求中 240 次走真实时钟计算和受控计数器，64 次在内存回调中暂存。包括参数拒绝、关闭档、echo、历史、主机名、短写、诊断和不可用。主套件仅打印计数摘要，故其日志摘要与原档相同；断言源码不同。
- **新增用例**：GCC 和 Clang 各跑标准流、输出两档，hostname 和 uptime 同开。每档同一输入流连读五次，真实 `clock.rs` 与 `installed_monotonic.rs` 搭配受控 PIT 计数，逐字节写出 `23:59:59`、`24:00:00`；第三次读数不可用、第四次 INFO 缺位，各报一次不可用、不重复旧值；第五次恢复为 `25:02:03`。共 6 次 INFO（含入口）、4 次读数请求、27 字节输出。输出档还对 `>` 和 `>>` 各测：零进度或超量令内存暂存仅放弃一次、不发布；多余参数在取样及暂存前被拒。四档新增 16 条输入流，不把复跑的旧案例累加。
- 默认及独立目标构建正常，五个宿主 C 程序和 23 项 Python 单测通过，34 个产物按本次清单回读一致，6 组无效选项按预期拒绝。标准流、命令、输出、IPC 四种前端各按双关→主机名→双开→仅时间→双关原位切换，20 次均通过。16 种不同的 16/20 KiB Shell 匹配独立清单；每个未封装模板及配套工具都只含选定的 1/16 份摘要，模板 .mrdroot 为 256/512 B 全零。四次关回均复原本档 Shell、模板与工具的三项摘要。

## 复现

Linux x86-64 容器，GCC 14.2.0（-O2，UBSan）、Clang/LLD 19.1.7（-Oz）、Rust 1.85.1（含 none 和 UEFI 目标）、Make 4.4.1、NASM 2.16.03、Python 3.13.5。按主仓方式核验工具缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。以下均从干净的当前主仓根目录执行，`P` 为原始存档的已核验副本，`D` 为本记录目录，`O` 为独立空输出目录，均用绝对路径。只改测试副本，不改部署代码。

```sh
# 原断言复现：预期失败；不要作为新版通过标准。
(ulimit -c 0; bash "$P/host.sh")
cp -R "$P" "$O/check"
cp -R "$P" "$O/extra"
sed -i 's/false,1,mode==PARTIAL?/false,mode==ZERO || mode==EXCESS ? 125 : 1,mode==PARTIAL?/' "$O/check/host.c"
bash "$O/check/host.sh"
(cd "$O/extra" && git apply "$D/uptime-current.patch")
sed -e 's/for p in stream command output ipc/for p in stream output/' \
    -e 's/for host in 0 1/for host in 1/' -e 's/for clock in 0 1/for clock in 1/' \
    "$O/extra/host.sh" > "$O/extra/sequence.sh"
bash "$O/extra/sequence.sh"
bash "$P/check-profiles.sh"
bash "$P/defaults.sh" "$O/default.sha256"
(cd build && sha256sum --quiet -c "$O/default.sha256")
```

静态选档使用[标准流变更时的独立清单](https://github.com/SDCOM-0415/MeridianOS-archive/tree/02e0d25dcba8393e1559a70a0a4cabb6f814a6a9/stage3/3a87435564c8e99c1af4a6e1b1e8254ca357b66f/native-shell-stdio-reply)（按该记录用 `build.sh` 在 `3a87435` 生成 `final-shell.sha`，本次核对已留存清单），不沿用旧前端二进制摘要。该提交到本次基线间，Shell、SDK、参数命令、时钟及只读时间取样源文件均无变化。

```sh
echo "a4a3c72ebb374b392cb24039ae250c377ac73644295823b4793f5c86dd486493  $O/final-shell.sha" | sha256sum -c -
grep ' native-mrdsh' "$O/final-shell.sha" | sed 's|  native-|  build/native-|' > "$O/check/shells.sha256"
bash "$O/check/matrix.sh" "$O/current" new
```

关键输出与完整日志 SHA-256：

```text
clang ipc hostname=1 uptime=1 checks=707 samples=653 clock_leaf=15 staged=8 OK
gcc stream hostname=1 uptime=1 checks=696 samples=645 clock_leaf=18 staged=0 OK
clang output hostname=1 uptime=1 checks=714 samples=661 clock_leaf=18 staged=12 OK
checked build/native-mrdsh-hostname-uptime/mrdsh 16384 7f654c7ed73d390f3fc3638bd024b60b212797cb69075532d45341caf14cc652 template 638976
digest-match build/native-mrdsh-hostname-uptime/mrdsh template + packer 1/16
checked build/native-mrdsh-ipc/mrdsh 20480 7bb39759d5cf414694dd4edce8c1d82e61d6596a63dcd73850d81cbbfecf04de template 658944
digest-match build/native-mrdsh-ipc/mrdsh template + packer 1/16

94c208a61746a4aec2cb6c158fe2d247ea65f18b38ad6cfa4b956964a128a75c  default.log
24266ebf33bf7eb9af3dd078dd344145e2c3744c7b75b3953566dae3bd3beb53  host.log
c1891b88bd0eb7cec5203ac8f7f783577c8aad0b6f4228f702c9bcb7c180b93d  matrix.log
8be92891380a0941d85c1a07de830e91427b0ccf693c66208b7e7bc02f46d852  prior-host.log
89b18956b9fe433e08e64a2b0de216a823d6b548630ae8ce4afd6541134ff4f1  profiles.log
a117b665f52c249340fd0dd81f556b32459912f3dd55eb2efccdc9f290ecdaf3  sequence.log
2ef373f73831c1bb3ec9f1d301bcc70655d8569f139b95ab592a032e22ffdd20  default.sha256
777f19e97e8cb7db24646c1663e737a9f4ae7b1d5af54d493dc4c9161078991e  shells.sha256
01518a560e37cc6a654f02b7248d2befe4c1fab332b4c086ed4e5c696375de3c  adjusted/host.c
c763aaea9c3b26afda438c0d6a5827c42f76b93d6b9844e4d715e5b9b2355ffb  extended/host.c
7c3cd401c4c4e7a1beb5e09a2e99e07d4784bc663f97fd554218fa8d4fe9c5b7  uptime-current.patch
```
