# 普通会话提交、发布和回收边界（宿主）

2026-12-28，主仓 `6e241e2d7456b2129a04f7a785577a78cbc7165c`，树 `9fa0b18c26d9a9cc38b05e20b4175896facacb00`。独立 Linux x86-64 容器，rustc 1.85.1、Python 3.13.5、Git 2.47.3。仅宿主，无虚拟机、加速、屏幕或截图。主仓未修改。

## 接线判断

- 部署 `src/boot/installed/main.c:183–196` 可选登记命令策略和终端，随后登记启动授权者。实现文件中 `os_process_boot_credentials_v1`、`os_console_vault_v1`、`os_process_login_source_v1` 只有定义，无调用。受保护终端不等于凭据提供方。缺少更早前提时可能先报告控制台不可用，不保证走到凭据错误。
- `src/user/logind/native.rs:97` 传入 `None`，`lib.rs:236–241` 在启动和就绪前拒绝。库的 `Active` 来自 `broker.state`，不是内核任务发布通知。本树未接入会话冷却决策方，未复现或修复其策略。
- `src/kernel/installed_session.rs:384–415` 先交付绑定，之后仍可因读回不符、服务失效、原期限到达或封存失败而回滚。成功路径在同一保护内写入会话及进程记录，最后调用 `os_scheduler_init_finish_v1(..., true)`；调度器只在此分支发布任务（`scheduler.c:722–735`）。这次调用正常返回才是可依赖的发布边界，不是 `commit` 返回、PTY 切换或首个用户调用。
- 发布前取消（`installed_session.rs:321–338`）与已发布撤销（`:107–135`）都调用 `release(Claim)`。后者独有的事实是按同代会话取走 `live`。原生退出先写退出原因和状态；控制台先轮询 PTY 再收取任务（`process.rs:484–512`），因此普通退出也可能在 `detach` 之前经 `native_session_pty.rs:129–149` 撤销。回收时任务是否还活、是否曾经绑定、是否已有终端均不能反推出发布结果。

后续接入真实签发者时，发布事实只应来自同一保护内的调度提交确认，关联原服务代次、请求、会话、首任务和 PTY；不能由调用端声明。未获确认的回滚不能免除失败等待。已发布也不自动证明正常注销，显式撤销、非零退出和正常退出都可到达同一释放回调。必须在清理确认后才允许再用终端。现有 v1 释放参数不区分这些结果，本次未改 ABI、未添加空回调、未修改限速。

## 验证

从该主仓干净检出运行，`$TESTS` 为本组两个测试文件所在目录：

```sh
rustc --version
python3 --version
python3 "$TESTS/publication.py"
```

测试脚本在临时目录分别用 Rust `-Copt-level=2` 和 `z` 编译原有首账户与 logind 库，仅调用 `Service::open_installed(None, hz)`。另以原文截取的 `publish`、`open` 收尾、绑定比较、期限、撤销、PTY 轮询和清理分支运行宿主状态夹具。仅选择 `os_installed_init`、`os_native_streams` 对应条件；凭据、实际授权、I/O、真实调度、映射、锁、服务、设备与终端均不在夹具中。桩仅记录事件或返回指定状态；没有 C 提供方、登记、有效身份或目标程序执行。调度器和退出写入仅核对源码。

第一轮每档 40/40 通过，含 16 个提交返回真后未发布、8 个发布再清理；完整日志 SHA-256 `46f167e6a7f6ed8626fbe8e0c9e16e3640d6842e788bced86220580650543d32`。扩展轮包含第一轮，另加零退出、非零退出和任务失活时先轮询 PTY；每档 13 路 × 4 个合成序号 = 52/52 通过，完整日志 SHA-256 `8c6345554653582a3e0ddf1c2bb04cc17b8c4cfc7d42c412ad0669011df08dab`。四种无分配输入每档均拒绝。两轮不可合算为不同覆盖。

关键日志（两档一致）：

```text
real logind library: absent assignment rejected 4/4
Expired x4: commit discard retire pty-drop destroy release
SealFailed x4: commit seal discard retire pty-drop destroy release
ExitZero x4: commit seal publish release pty-drop
ExitError x4: commit seal publish release pty-drop
synthetic transaction: 52/52, commit-true unpublished 16, published 20, same-claim single release 52
```

结论仅限接收端状态顺序和缺少分配时的拒绝。未验证真实控制器冷却时长、认证、普通用户登录、来宾退出、持久化或双固件；不作为路线图勾选依据。

独立复跑：同一干净源码的 O2/Oz 各 52/52，logind 缺分配各 4/4 拒绝；全量日志 SHA-256 `caf55ddd6ab35ac22c071154c0fd001811ee8f7915a35a89a22050726d812d57`。宿主夹具保持相同边界。
