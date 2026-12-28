# S3-RUNTIME-1：固定前台 Shell 的单项环境查询（宿主）

- 2026-12-28（UTC+8），主仓 `66d92efee25df301dacb1575802a88b8e2e8a883`。实测基线 `f0a45bd78a7b09b1412122314fda98345f8a3bf8`，基线树 `0c521ade3f3f19ffb7c4d9ce3d0432c90ce7dfc1`，候选树 `550e91a757f20c036e2b447e664a711f8eb53822`。
- x86-64 Linux 宿主容器，GCC 14.2.0（UBSan）、Clang/LLD 19.1.7、Rust 1.85.1。离线编译和宿主程序调用；无 QEMU、固件加速参数或画面。无真实用户登录、授权配发、目标 ELF 执行、持久文件或通用 IPC 验收。

## 复验

令 `H` 为本目录绝对路径，`before` 与 `after` 分别是基线和候选干净检出，PATH 选对应工具链，`RUSTC` 支持 x86_64-unknown-none 目标 core，默认 rustc 具备宿主目标。

```sh
(cd before && bash "$H/build.sh")
cd after
bash "$H/build.sh"
python3 "$H/compare.py" ../before
bash "$H/host.sh"
git diff --check
```

## 测试范围和结果

- 标准流构建不提供 env。仅显式前台 Shell、HOME 输出与 IPC 构建增加 `env NAME` 一项；旧完整映像适配器不改。输出就是命中值和 LF，空值只有 LF，状态 0；未设置时零字节、状态 1；无效名（含超 64 B）由原 SDK 命名检查拒绝，错误用法状态 2，不输出其它变量。坏启动环境中即使有非请求变量含 NUL，也由原启动整块校验拒绝，在 INFO、PID 或 I/O 前结束。禁止整份列出和重定向，不改环境、不记录历史。
- 宿主运行真实 C Shell、Rust 解析器、启动块编解码与 mrdargs C 程序，回包和句柄均为合成模型。GCC / Clang 各跑 4 个标准流样例，显式 command、output 与 IPC 加两个查询功能各 37 个样例。覆盖原值（含第二个等号和空格）、缺失/空值精确区分、64/65 B 名、3900 B 值、1/7/256 B 短写、语法拒绝、原有 echo 展开、无文件服务时不把重定向内容写入屏幕、普通 mrdargs 原样输出收到的参数。所读快照与紧邻 SPAWN 的 X 值及实际 mrdargs 参数一致，WAIT 和 CLOSE 完整收尾。未走真实部署授权或内核调度。
- 两侧独立的 16 个 Shell 组合和 2 个子程序构建均成功；6 个默认、独立或流式产物逐字节一致，12 个显式 Shell 变化但保持原 20,480 B 布局。最紧的 IPC + 主机名 + 单调时间组合 R=3,992、RX=16,276 B，余量是 **4 个 RX 页中的 108 B**，不是整个文件余量。未扩容或删功能；新 Shell 必须重新核对摘要，未生成或复用批准。
- 前一轮同源宿主测试也通过（每种编译器 3 个标准流、每个前台档 27 个样例）。最终只增加覆盖用例，没有更改候选代码。

### 原始日志仅记录 SHA-256

```text
ed27835aba52cc52ba09f958468e816c84fb38d6a2a829056bb505617e24bafe  host.log
d1f1af585721f96c46858ec1bb39f4d8cf32304309a987e64c07f47bad568660  host-final.log
a4de3180050c593f3524fd4a26e940e0012a819332165d3cca9899af5c54d05e  matrix-before.log
dc9d1c454a5d47b89aa016f8c4c1c44df26ccd2d3ccfb40f15462bb9dae121ab  matrix-after.log
37d9d4e4604cfbd0c503568ad905dd43a0c549023e67324b1cc7d4233d9cea45  compare.log
9ae2629c90e8dbe9a0c3d929b346c91623a1b34add359a64503cc92d877270e9  replay.log
```

### 关键输出节选

```text
gcc std PASS ordinary env lookup/spawn cases=4
gcc command PASS ordinary env lookup/spawn cases=37
gcc output PASS ordinary env lookup/spawn cases=37
gcc ipc PASS ordinary env lookup/spawn cases=37
clang std PASS ordinary env lookup/spawn cases=4
clang command PASS ordinary env lookup/spawn cases=37
clang output PASS ordinary env lookup/spawn cases=37
clang ipc PASS ordinary env lookup/spawn cases=37
PASS 6 default-or-independent artifacts byte-identical, 12 explicit Shell variants within original ELF limits
```
