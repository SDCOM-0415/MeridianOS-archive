# 3A-4 原生交互 Shell：实例内易失历史

- 日期：2026-12-27 16:59–17:12 UTC（北京时间 12 月 28 日）。本地隔离容器，Linux x86-64，Clang / ld.lld 19.1.7、Rust 1.85.1（含 x86_64-unknown-none 的 core）、GCC 14.2.0。纯宿主，无 QEMU、硬件加速或来宾画面。
- 主仓基线 5e95d81a38d5227a9942c7d8ef9eebe6d57689c5；冻结候选树 b3e4e7bfc957da5f061ee5839aa5a6a065486f37。只验证下述用户态 Shell 功能，交付主仓提交 `3355272730fd0e1cd943d163abdc4eb268d01d22`。
- 工具：项目 Makefile 独立目标，无需启动介质工具或网络。宿主夹具使用合成普通命令和内存回调，只接受 INFO、PID、READ、WRITE；没有运行目标 ELF、创建进程或写入用户文件。静态 ELF 只核对布局与字节。
- 结论：独立构建、宿主功能、重链接及 echo 差分通过。LeakSanitizer 因宿主限制未验证；来宾、真实登录、前台程序、持久 HOME 均未验证；不勾选路线图。

## 复核命令

在匹配主仓源码根运行，QA 指向仓库外的可写夹具副本。差分还需上述基线存在于本地 Git 对象库。独立构建和源码索引导出的无缓存目录均做过同一组目标。

```sh
make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 native-shell native-mrdsh native-mrdsh-command native-mrdsh-output native-mrdsh-ipc
python3 "$QA/verify.py"
bash "$QA/qa-history.sh"
ASAN_OPTIONS=detect_leaks=0 bash "$QA/qa-native.sh"
bash "$QA/qa-echo-diff.sh"
```

## 结果与边界

- 已核对索引差异、七处文档引用和 Markdown 围栏。两次构建结果逐件相同，四档 mrdsh 的文件页数均与基线相同，R/RX/RW 分段，RW 零文件字节、仍为五页。默认、command、output 各 16384 B，IPC 20480 B；shell.o 无未解析符号。
- GCC -O2 + UBSan 和 Clang -Oz，分别编译默认、command、output、IPC 版 Shell，共八次回放，每次 118 个片段或入口检查，不是 944 个不同场景。另对默认档做 GCC ASan/UBSan，并以宿主夹具重链接实际 native-shell/shell.o；各 118 次通过。重链接时未给目标对象本身插桩。
- mrdsh-history.c 的 sessions/filtering/lengths/ring/redirect/cli：两个实例交错、半行读错再续、显式 -i 与批处理、变量源文、空白/语法错误、关闭回显及恢复失败、127/128/4096/4097–4100 字节、37 次写入后保留最后 16 项、2103 B 满表的单字节短写。对显式覆盖和追加用内存事务，空表导出不开目标，开写/传输/收尾异常无标准输出回退。未用真实账户资料或登录输入。
- loop.c 的 end 在 EOF/exit 填零整个会话。可恢复的 MSH_INPUT 则保留原半行。inspect-entry.c 与 program.c 只在宿主夹具中同编译单元：向已存一条的独立实例注入半行读取失败或下一提示符写入失败，均返回 125；11 个独立入口用例逐字节确认返回时 history 区全零。仅指该用户态工作区，不是内存介质擦除、安全存储或日志脱敏证明。
- echo 与基线差分：两个编译器各比较 4×7×3×16×7 = 9408 种前缀、命令拼写、分隔、参数和重定向组合。状态、回显控制、输出、内存暂存结果逐字节相同。四份原始输出 SHA-256 均为 0afcc0aedf14147df4c481fbd2060d32ec58e1153415251f598c4cdf2717b58a。
- 源码核对而非来宾实测：installed_session.rs 原有 /bin/mrdsh -i 和行回显 PTY；pty.rs 另写 LF，127 为载荷。loop.c 中 launch 返回后无当场错误才记录，之后的 CLOSE/WAIT/提交结果不追删。测试未执行这些外部进程操作。手写敏感参数不会自动识别；普通行前加空格可跳过记录。仅实例内历史，不自动写盘、不恢复历史。
- 开发中记录：基线及八轮尺寸复核均构建成功；前两版功能检查每档 111、115 次通过，最终 118 次。初次在前版运行未设 ASAN_OPTIONS 的 qa-native.sh 时退出 1，关键段为 `LeakSanitizer does not work under ptrace`，原始日志 SHA-256 473a0bd1263606a293bcde875ec147dce88f8827234251220d71a8a28be37f18。后续关闭不支持的泄漏扫描，仅验证地址与未定义行为；不将泄漏检查记为通过。全量日志保留散列与上述结论，不附中间物。

## 关键输出

```text
native-shell: 19208 bytes, no unresolved symbols 27c544628f7f41a46d0977caf4a4ba2b9eb717955bee0a06f0c3b3f0e1ad4be8
build/native-mrdsh/mrdsh 16384 bytes R/RX/RW 3232 10525 18624 sha256 51eed3b7e62edb02998bae493d5442d4dfd9aff20073b22d925f262232920cb2
build/native-mrdsh-command/mrdsh 16384 bytes R/RX/RW 3296 11293 18632 sha256 3522e1fc4e32b8074d69137d93c7512e8d6edcfe2a97e95bce965f7bdf354d8f
build/native-mrdsh-output/mrdsh 16384 bytes R/RX/RW 3296 12285 18648 sha256 bf45d7a988e59bd3eea5a1e18f206cd5f235309ea502511b09ba1536d6f4edf5
build/native-mrdsh-ipc/mrdsh 20480 bytes R/RX/RW 3312 13277 18672 sha256 be735f3fc54bd57d700fc3c762784fa8d82e54c73da9dff80d513cc6bbe1a55d
PASS calls=118 session=18672 rows=16 payload=127 max_output=2103 max_chunk=256 short_writes=2103 interleaved=2 exit_eof=cleared fatal_read_prompt=cleared cli=11 stage=memory-only
gcc echo-switch differential 9408 identical; stream sha256=0afcc0aedf14147df4c481fbd2060d32ec58e1153415251f598c4cdf2717b58a
clang echo-switch differential 9408 identical; stream sha256=0afcc0aedf14147df4c481fbd2060d32ec58e1153415251f598c4cdf2717b58a
```

## 交付树复验及散列

6 项私有复跑源码的清单 SHA-256 `37fa21e151477988a0c7ad30844261ee2180e1bb1b3a681a845295b301c93e5f`，全部匹配；完整日志散列清单 SHA-256 `8479e7c7af2c0c1956def85b8c1e33071ff9764b551e47811d2524eeac117106`。主代理另外在独立检出构建上面五个原生目标，日志 `adc7046de1e4b6f2543e9a50f549e32633ebb82b8f8f656ef6b367ce0af3af83`；首遍夹具复制漏一个文件，编译未完成，日志 `08d1929ca87af39d69d90c0c213d99ed6f4d9a1024ee84c9535b1f105a9e05b0`，改用完整校验的复跑目录后八组各 118 检查通过，日志 `f0a82e22f86766c96308761f0385cf6dd690798e06bf191a4a97016f81b5e670`；ELF 与七处文档引用通过，日志 `e6f07a16032e39868d4f0093d7a50e1ca835965617a00ddb37281e493a026617`。另同构建参数运行 `all check build/live/BOOTX64.EFI iso usb`，5 个宿主程序和 23 个 Python 用例通过，普通 EFI、BIOS、Live EFI、ISO、USB 与基线逐字节一致（日志 `9426e1c2b784908d0c12977815938c473e0d4918f2209f2af9a029072838e874`）。未启动来宾。
