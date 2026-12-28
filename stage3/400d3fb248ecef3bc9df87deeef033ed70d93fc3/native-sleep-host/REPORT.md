# D-028：固定前台子项自身定时睡眠（宿主与静态部署验证）

- 2026-12-28（UTC+8），主仓 `400d3fb248ecef3bc9df87deeef033ed70d93fc3`。基线 `144dd7147898c1df3e9b6cb8f8e2d6504a37bd0f`，基线树 `ce3c8bef94458d854c8fc995f511dcf64210b063`，候选树 `408441bc843cf0d5287efe57fd34905973c2c722`。未改路线图勾选。
- Linux x86-64 本地容器。GCC 14.2.0（UBSan）、Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03。未运行 QEMU/真机、受权登录或目标 ELF，没有启动介质、加速配置、截图、凭据或封签。本批 **没有现成普通 ELF 消费操作 13**，也未新增演示程序；是实际已接线的可选 ABI 与调度底座，不是来宾或端到端验收。

## 边界

- `INSTALLED_SLEEP=1` 依赖 `INSTALLED_COMMAND=1` 及前台档原依赖。没有程序、首任务、会话或文件准入改动，不启用或读取额外的批准。关闭档不声明能力、操作仍 UNKNOWN。仅已通过真正硬件门、原映像与会话复核的固定普通前台子项在 INFO 看到 13，Shell、系统服务、内置诊断及可信回调不获得它。
- 操作 13 的首字为同源 TICKS 绝对有限期限，其他字全零。到期或过去（含 0）成功返回零；未来按同一期限停泊；无期限保留值拒绝。操作无句柄、用户指针或目标任务。保持 `Guard` 原有 supervisor/task 两字段，使用现有恰好单层调度保护，整个停泊不借出账本、会话、映射或用户缓冲。未添队列表、任务位或容量。
- 停泊键是 `src/kernel/installed_command.rs` 的 `SLEEP_QUEUE` 静态对象地址，不是值 13；不同于进程 WAIT 每槽键、IPC 和 PTY 各私有键。既有 `native_sessions.rs::Ledger::revoke` 仅对原会话表中的实际任务调用同键唤醒，任务号不复用，其他入口不能借此关闭或控制谁的等待。调度器在截止拍取消时先判到期；调用恢复后再核权，已撤销时 DENIED，不把到期伪装成功。原 `process_native.rs` 下一轮再次审核，失权不再进入用户态，而走原退场；独立核验失败若未触发会话撤销只在期限或恢复后发现。当前唯一主动取消调用来自撤销；不承诺普通应用的外部取消或新增控制入口。

## 复验

令 H 为本目录绝对路径，before/after 为上述相邻干净源码树，另备空的临时结果目录。PATH rustc 需有宿主及 UEFI，RUSTC 须按实际目标选同版可用 core（x86_64-unknown-none 与 UEFI，含 `@rustc.rsp`）。

```sh
cd after
bash "$H/host.sh"
bash "$H/build.sh" ../before /path/to/temporary-results
bash "$H/pe.sh"
git diff --check
```

- GCC/Clang 各验证关闭 48 案、开启 48 案（实际 ABI 编解码），覆盖完整绝对字、0/过去及保留无期限、非法余字、零成功回包和错误不带值。生产 `scheduler.c` 的 park/wake/expire 与真实 Rust 调度策略经每档 897 案（513 次模拟 HAL 转场），检查运行 guard 深度恰 1、睡眠到期前/同拍/之后、其他 WAIT/IPC 样式队列或被复用槽的旧任务号不能醒、返回时清理 queue。模拟器不具备授权者，不执行实际上下文切换，不声称真实来宾的撤销。
- 实际 COFF 部署对象关闭、单启、与 IPC + HOSTNAME + MONOTONIC 组合编译通过，切回关闭逐字节恢复。关闭的 ABI 对象、部署进程对象、固定 mrdargs 与固定 Shell ELF 四件与旧树逐字节一致；未改源应用，不自动启用功能。启动 ABI 编解码/进程两侧受同一旗标约束。无前台档开旗失败，未改旧布局及操作。
- 第一轮仅用 bare sysroot 包装 RUSTC，找不到 UEFI core（E0463）；只按字面目标分流的第二轮漏掉响应文件所指定的 bare core（E0463）。均保留摘要；本地包装按字面目标及响应文件分别选已有 core 后通过，仓库不加入包装脚本，也不下载或替换工具链。
- 同一候选干净工作区的可重复未封签部署 PE：关闭 657,920 B，开启 658,432 B，均不超原 Legacy 容量 1,031,680 B。关→开→关，再关闭时整份 PE 逐字节回到原关闭构建。不是启动验证。三项预期拒绝的开关输入（缺前台档、旗标不为 0/1、与内置时钟诊断同开）均退出 2 且指向各自配置限制。

```text
PASS INSTALLED_SLEEP=0 PE bytes=657920 SHA256=1d864c2d18258501a6387d79d6ef5b85a7f663802a88d3a2d60a7458004f269e
PASS INSTALLED_SLEEP=1 PE bytes=658432 SHA256=52f84b8a3e2847a0756c8f7c5a8cb44211168c527a838e0a9dc39af472aa1d89
PASS INSTALLED_SLEEP=0 PE bytes=657920 SHA256=1d864c2d18258501a6387d79d6ef5b85a7f663802a88d3a2d60a7458004f269e
```

根代理在精确候选树复跑：宿主六行结论完全一致，PE 三档 SHA-256 同样一致；两次正式复跑退出 0。

## 原始日志 SHA-256（仅存摘要）

~~~text
489ff82ef7fd3ef9efd57fc9ad278d7ecb7cb39224ee8e4eb4c64dc45183090f  sleep-build-mixed-fail.log
939bb7a15001319bbbee305379429c298e0e136657d0d26d19db804c75b0d1bd  sleep-build-rsp-fail.log
3602929ec8ca12e7a576cb67b3755091bd085f84117eb32d55fcb1eb6a02177f  sleep-build.log
862b54a058aeead3b37232c668c92252dcdc1be1943d1ab394fafdaa73b68185  sleep-switch.log
801b34b0daea5fd272d00802624e3c4fd362ec170692a23cfe68d9e127072030  sleep-invalid.log
124bc1d20e889ce65163cdde47af7b5ed0d90d08abf6f5254234a3a9329614ac  sleep-pe.log
4452021625cca2c73c6112eab4b17cd42a006e225eb837fc0c271844fd9fed4b  sleep-host.log
4452021625cca2c73c6112eab4b17cd42a006e225eb837fc0c271844fd9fed4b  host.log
154a0d9ffb390c73179236eaadc48cff6b3ec8dc4ca4b7a7196430e74f9ae7d1  pe.log
~~~
