# 挂载服务首条 READ：同一请求两次 pending 的间隔

- 日期：2027-01-01（UTC+8）。主仓：`b394545fab09739b6eed1ba32d4e9c9535233c8f`，对照：`74af5553448d3724802ea65531582ffc3ecd1d68`。
- 环境：Linux x86_64 独立容器，Rust 1.85.1、GCC 14.2.0、LLVM 19.1.7、NASM 2.16.03。仅宿主测试和 x86_64-unknown-uefi COFF 目标对象对照；无虚拟机、无加速、无可截取的来宾画面。
- 结论：候选的私有时序观测测试 156/156 通过，对照原有行相同预期 156/156 通过。未运行实际挂载、读盘、双固件或登录；没有判断超时根因或证明它已修复，未验收路线图条目。

## 测试边界与命令

在临时副本的 `src/kernel/installed_child_io.rs` 末尾附加宿主测试模块，使用原始 `State::selected`、`Exchange::trace_check`、`Turn` 和失败输出函数。提供合成请求、时钟参数和内存日志接收器；未调用真实授权、调度器、设备或完整 pending 流程。基线按原调用点使用 `trace::checked(n,x.turn)`，去掉预期中的新增行。每例独立进程，失败输出连续调用两次，断言排空前不打印、排空后只打印一次及完整行内容。目标对象对照未加入测试模块。

用 NASM 从同版源码组装 clock，五个 `MERIDIAN_DEPLOYED_<角色>_SHA256` 只取 `printf 'synthetic compile test %s' "$role" | sha256sum` 的摘要用于对象编译；不是部署清单、核准或测试介质。`extra` 分三档：关闭为空，首读为 `--cfg os_installed_mount_trace`，周期在首读档上追加 `--cfg os_installed_mount_periodic_trace`。关键命令如下，宿主仅跑启用观测的两档。

```sh
nasm -f bin -Wall -Werror -DCLOCK_FX=0 src/user/x86_64/clock.asm -o "$MERIDIAN_NATIVE_CLOCK"
flags=(--edition=2021 -D warnings --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks --cfg os_installed_authority)
rustc "${flags[@]}" "${extra[@]}" --test -C opt-level="$opt" src/kernel/process.rs -o "$exe"
MODE="$mode" "$exe" pending_host::pending_span --test-threads=1
rustc "${flags[@]}" --crate-type=lib --emit=obj --target x86_64-unknown-uefi -C no-redzone=yes -C panic=abort -C opt-level=s -C no-vectorize-loops -C no-vectorize-slp "${extra[@]}" src/kernel/process.rs -o "$file"
llvm-nm -u "$file" | sort
cmp off-baseline.obj off-src.obj
git diff --check
```

## 结果

每档 39 例：绑定、第一轮或代理到期、撤回、排空、首读成功、成功后周期分支、回程到期、逆序、采样失败、缺转交、歧义、重复选择；分别在第一或第二轮注入序号、代次、选中、长度、服务索引不符或替换槽；其余覆盖 0、1、9、10、24、25、49、50、74、75、99、100、101 和 u64 最大值。

```text
first O0 39/39 PASS
first O2 39/39 PASS
periodic O0 39/39 PASS
periodic O2 39/39 PASS
off externals PASS
first externals PASS
periodic externals PASS
trace-off identical object PASS
```

- 首轮第 0 拍、第二轮恰到第 100 拍原截止：合成断言为原八字段 `2 1 7 1 4 1 1 1`，原分段 `1 1`，附加桶 `7`。第二轮时钟即使未通过也保留桶；缺少任一时钟、不匹配或归属不确定时没有新桶。成功且回程正常仍无首读行，周期超时不继承首读桶。此为包含介质复核和两侧授权检查的混合区间，不等于设备耗时；没有输出也不能推断成功。
- 关闭档两对象逐字节一致，SHA-256 均为 `fe27c3ad3b09f251c7bf91cdc8ea56ac91eff8a9190c05fae082b5ad5e8618e2`。各档未定义符号集与对应基线一致；新增行仅在候选开启档出现。没有新增采样时钟或调度接口。

## 失败记录与全量日志 SHA-256

- 首次抽取基线只复制 src，报 `couldn't read .../sdk/rust/native_v1.rs`，补同版 sdk 后通过。日志 `bf845a22309885d5a9feb3c22d83184449a183fb741b51f4e87df09eb1d17d39`。
- 首次宿主链接缺 `os_panic` 与 `os_ipc_retire_v1`，仅在临时测试模块补若调用即终止的符号。日志 `07af580ebeac34dcd043512d8e5f92cadb711a5aac8811f8c99310f347948428`。
- `before-replacement` 的原分段预期写成 `1 1`，实得 `9 9` 且没有新桶。新槽本来就未跟踪，修正测试预期，基线也验证为 `9 9`。三次均只调整测试准备或预期，未改候选源码。日志 `21e584c015b14dc5271831689d7ae91b2856b67b8c4d2fd8872f354f9c860323`。
- 最终候选宿主 `a76194bee25d6cd492861609300e2426925303d37bc1f3b968af35f8003acb0a`；基线宿主 `aae55df00a2d009a12e9ee17263df987a0c23b831ac8f35a7e370151645bb94f`；COFF 对照 `245f18e41b3f86608482da9e4a46e3d5153b69a583bad4f6e1622e4dfa907698`。


独立重放：首轮时钟为 0、次轮等于原截止并在封存失败后保留桶，1/1 通过。日志 SHA-256 `c83ec50120ce33aadb0c4b890daeac7c0c86ee55fbe40057058db0b5aa27fdf5`。
