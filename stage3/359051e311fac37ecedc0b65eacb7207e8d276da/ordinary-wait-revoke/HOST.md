# 3A-1 普通前台 WAIT：会话撤销与退出交错（仅宿主）

2026-12-27，隔离的 Linux x86-64 容器，无虚拟机、硬件加速或截图。只验 WAIT 与回收；不验登录、真实 CPU 抢占、公平性、用户程序执行、正向 IPC 或持久写入，不改变路线图。

- 对应主仓提交：`359051e311fac37ecedc0b65eacb7207e8d276da`。
- 首轮基线 `36359fcd078d49e8928d8d68442836cf4e200f61`，候选树 `d2baffd1fbc4871a98659bac3afed1c90dc6b5bb`。
- 同步基线 `3227ef242379433d1a45e0c91405a7e87bf76f55`，候选树 `225950059efce296fd43d5bff68dddd17789e3f3`。中间只改 HOME；本次主仓改动仅为 `src/kernel/installed_command.rs`、`src/kernel/installed_session.rs` 和 `docs/installed-system.md`。两次 `git diff --cached --full-index --binary` SHA256 同为 `2777a100b9ecb794c846c7c0ae9cd6c22c84d86d4bf0b28a3a9587fc5fe5209a`。
- 工具：GCC 14.2 -O2 + UBSan 或 Clang 19.1.7 -Oz，Rust 1.85.1 选 2/z 并开启溢出检查，LLD 19.1.7，Make 4.4.1，NASM 2.16.03，xorriso 1.5.6，Python 3.13.5。存档测试工具按主仓固定 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 及逐文件校验取用。

## 宿主复现和边界

将 `replay/` 的内容放在空工作目录内，与主仓检出目录 `src/` 同级。检出对应基线，确保可读首轮基线的 Git 对象。把上述三个文件的提交差异用 `git -C src apply --index` 应用，保留暂存状态供 audit 核对；用 `git -C src write-tree` 比对候选树。工具见主仓 BUILD.md。rustc 所需宿主与目标库均已就绪时不需设置额外环境；可用 `MRD_RUSTC` 选择目标编译器。原树对照只将两个受改 Rust 文件还原成首轮基线，已核对这两个基线版本逐字节相同。

```sh
sha256sum --check --strict SHA256SUMS
bash qa/programs
bash qa/matrix    # 首轮，0..17，每例 timeout 5
bash qa/compile   # 默认 check；installed-root-programs，IPC，OUTPUT=0/1
bash qa/audit     # diff --check、主题链接、登记调用点、错误配置应拒绝
# 在另一个空输出目录、同步后的检出和相同夹具上，另跑交错用例：
git apply --check race-extra.patch
git apply race-extra.patch
bash qa/programs  # 补验复用了同一批已构建 ELF；此处可重新生成
bash qa/matrix    # 18..21
```

独立的 `default-before/src` 和 `default-after/src` 分别为同步基线与同补丁树。执行 `bash qa/default`、`bash qa/command-off`。即各自 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all iso usb`，再按 `qa/env` 的显式部署依赖但关闭 COMMAND、IPC 和 OUTPUT 构建 `installed-root-programs`；只离线构建。

夹具只改宿主副本，合成已绑定会话、服务身份、初始进程记录和挂载/映射见证。用真实调度器、模块注册表、PTY、IPC 主体、服务授权比对、原生请求解码与分派、进程退出 FIFO 及收养回收；用 ucontext、受限栈、整数时钟替代底层执行。测试直接构造分派入口的调用上下文，不执行 CPU 门；登录源没有 take/commit，不能完成登录。未模拟的 ELF、用户映射、I/O 等路径意外调用即陷阱。未登记收件箱策略；真实 INFO 不宣告接收/发送，领袖 RECV、子项 SEND 都返回 UNAVAILABLE。

## 结果

初验 18 个不同场景，补验 4 个交错。每轮分别按条件编译 COMMAND、COMMAND+IPC、COMMAND+IPC+OUTPUT 三档，各配两种 C 编译器。原树和候选树各 108 + 24 次执行；合计 **22 个独立场景**，不叠加预检或独立复跑数。

- 基线每档 11 例撤销时领袖仍 PARKED，需要夹具显式取消才能收尾；日志中 12 是救援后的 CANCELLED。候选在相同 11 例令领袖 READY，醒后拒绝收取（DENIED=6），不向仍阻塞的子项伪造退出。覆盖显式撤销、视图/PTY/任务/子权变化、存储绑定/挂载/服务失效、先挂断再撤销、先被唤醒再阻塞、未到期有限 WAIT。单独挂断不是会话撤销。
- 先取消与到期分别保留 CANCELLED=12、TIMEOUT=11。正常退出、延后释放、取消重等、RETRY 重等、注入 24 次时钟样本的路径只取得一次退出字 `0x0000000180000002`，重复等返回 CHILD。样本导致 12 次调度换栈，不是 12 次硬件中断证明。
- 交错 18 至 21：退出 FIFO 已由监督者收取、子项已 EXITED 但尚未收取 FIFO、领袖已被同键唤醒但未运行、子项自身查权发现视图改变。每档旧版立即 READY 2/4，候选 4/4；均不可借已排队的退出结果越权。最终两个栈各归还一次，来源释放一次；撤销不消费退出记录，由监督者在脱栈后收养。
- 两个基线加补丁分别通过默认 `make check`（5 个宿主程序及 23 项 Python，QEMU 文本来自模拟测试）、IPC±OUTPUT 离线链接和文档 6 条新增/改写源码链接核对。缺少 PS2 时 `make -n INSTALLED_COMMAND_TRACE=1` 如期拒绝，未绕过依赖。初期夹具失败：非标准 BUILD 路径被可重现构建拒绝；宿主漏了不可达 init_receive 陷阱及 UBSan 库次序错误致链接失败。改回 BUILD=build，补陷阱、调整夹具链接次序后通过。

关键记录（每组 6 档运行日志逐字节相同）：

```text
case=0 base=1 immediate=0 rescue=1 result=12 value=0 switched=0 frees=2 releases=1
case=0 base=0 immediate=1 rescue=0 result=6 value=0 switched=0 frees=2 releases=1
case=7 base=0 immediate=1 rescue=0 result=12 value=0 switched=0 frees=2 releases=1
case=8 base=0 immediate=1 rescue=0 result=11 value=0 switched=0 frees=2 releases=1
case=17 base=0 immediate=0 rescue=0 result=0 value=6442450946 switched=12 frees=2 releases=1
case=21 base=1 immediate=0 rescue=0 result=6 value=0 switched=0 frees=2 releases=1
case=21 base=0 immediate=1 rescue=0 result=6 value=0 switched=0 frees=2 releases=1
```

两次候选 IPC / IPC+OUTPUT 的 kernel.base 分别为 699904 / 707584 B，SHA256 如下。

```text
4d65c34be3d765b692b88e6f32cdd280c9d550122b89e087e53cca747208c8eb  build/installed-root/kernel.base
5ce0577881132a2bb63490b9b27335ff1856aed504a99ada74780cbf51fb5c8f  build/installed-root/kernel.base
```

同步基线与候选的默认 6 件产物逐字节相同。Live EFI 1018368 B（余 13312 B）。

```text
476160 28e82755c711a7dc57756662554714c2a432819a08c0ac749b25033136be485c  build/esp/EFI/BOOT/BOOTX64.EFI
1018368 afaa47edcb61681a6f6a043bf6514b8b4bc61f199c280a1a5b26555b2bbe94bd  build/live/BOOTX64.EFI
1048576 6ed0a838d27d088c74dc6b91feec3491d60c3fed4157c638f8d79a52401f7c11  build/meridian-bios.img
2097152 df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  build/virtio-test.img
20260864 401252394a618afa1760e11fb04417d930e8035baa03859e2429e428fe97cdc7  build/MeridianOS-x86_64.iso
67108864 8b9dedc779143d964873f9e19fbe064e8876dc7aa684548e7593633d985093bf  build/MeridianOS-x86_64-usb.img

COMMAND=0: cmp equal
675840 build/installed-root/kernel.base
1476cf0024c9baf8b2cfcaa7e14098a1b8535bbb55ede6627797e6aa0fe53154  build/installed-root/kernel.base
f6d450ae2c173f3e4d80721d6fbedc7e845e695e3b3c00c83c90171039f6dd9e  build/installed-root/boot/process.obj

```

## 部署检查点（按同步候选行号）

`src/boot/installed/main.c:111–143` 仅注册终端和引导权限并轮询。经 `src/kernel/process_init.rs:288–292` 到 `installed_session.rs:197–225,269–343` 的注册、预留和发布，还要求 `installed_children.rs:227` 的真实 READY。基线里 `os_process_login_source_v1` 和 `os_process_command_ipc_policy_v1` 均仅找到声明和定义；本变更不接入这两项。固定子映像需要原登录预留的 CHILDREN；收件箱还要永久控制台在首个 PID 发布前另行登记可信策略，按当前 session/view 同意（`installed_command_ipc.rs:106–135`）。不是靠编译开关、参数或 HOME 句柄授权。

`src/user/shell/program.c:105–147` 检查启动参数，`src/user/shell/loop.c:306–335,451–473` 只在独立委派后用 mrdargs-ipc 发起 SPAWN，WAIT 后核对 8 字节回执和 CLOSED；`src/user/args/args.c:43–76` 核对 INFO/PID、输出、SEND、CLOSE。内核 `src/kernel/process_native.rs:164–223` 查当前真实任务再分派，不走内建诊断族；`installed_command.rs:309–355` 挂起后重查领袖；`installed_session.rs:100–118` 撤销按原任务和槽键唤醒；`scheduler.c:470–514` 决定是否命中与到期。硬件换栈和重新进入用户态不在本次夹具范围。

## 原日志 SHA256

初期 00、01 为上述夹具失败，02 初始化修复，03、04 为基线预检，不计入正式用例。builds 是对应目录下 12 个构建符号核查日志按文件名 C 序串接；run 是每档独立日志摘要。

```text
f39d47399e485b98e67411cbf40aa36d4c5711528e9940d44d449c03bc5f69a9  log/builds(12, C order)
47f60e675903af0f519047967096b72e1dc732dc948b0b091ac4295aa367549b  log/base-run ×6 each
b60675591e0a27277591f97e59fc32d17bd172479b6ddc2371b32aaf6558d01e  log/candidate-run ×6 each
28eab21b06a584708d695dd564e5c83e5c1a5de93202c76b5c362da69a45a9fb  race/log/builds(12, C order)
ebdb9c98d82aa8aff11dd378adae0a775477a39da50d42d169522f88fc06b9e5  race/log/base-run ×6 each
4f768e56fae63495fe0853530e2008d358b2d0449174108577473d7e507f9906  race/log/candidate-run ×6 each
95746e3e8337058390cac4bc5657673a7984606473b61e96b2e3dd8939b07502  log/00-repro-build
75c69df7b09f1bb6dc8c8742758b2c2bf585020897caca3c78d37b27ab108a83  log/01-build-base
d75f31e942f20394b5e8bfa144e00ec7c98b87988dff6998d3313e0b9e952b65  log/02-build-base
5e98c32d3ad211a05d9ef59d76608645d9262b6f804e3e39030deda192bbb92b  log/03-first-case
47f60e675903af0f519047967096b72e1dc732dc948b0b091ac4295aa367549b  log/04-base-values
fd4e2041e6b14e84c8e853d9ad73d8034f6fbc9d620ef4d1cd7fd40d771ba113  log/programs
eab2ae4b36cd90288cb096006f5929b7527163666bd217f00532c66633f56cb8  log/matrix
f1de389162e9baab4766c7c65b7bf22d2366eb64e5dbf433231abf4bbd681f48  log/audit
6da2b5e9f30c56be1ce836c47577e6a7d18722e0f2054c2dcb005dcb1504c1ea  log/make-check
4a4d35e968c5c879828d3fbeeab823b352eccf736e5d9e45a10a0ffd64981a25  log/make-deployment-0
136c1f39a9e9b948344685c0b1719f532a0324f0ce426118cf9ef8eec0ccf55b  log/make-deployment-1
b66b91483befefdf3cc828232aede997fca744853c685a5567d673f65bbe4b3e  log/compile
d6479f129b49262a61ffb8e2575b6a2cdeff336f86165f7539f5883a89611528  log/default-before
f570399b1aebfc9b66f2127f846ee1c28dcfe1f2c52d659caa0dbb150d8123f2  log/default-after
0b425e753194b37d17729fe261375c4d61f9e87cd285531e7fb7449a71b42f06  log/default-comparison
cad91a4e2977d8b1806deea77c3a205eb28ae26930198c9f4cbf87834e10dc4a  log/off-before
04f0ca926f8ba37bad9fada3fbd8f645bf98dc9afe6e3d9e595fb703ce30e247  log/off-after
7e2e2bdef4a2f008a35261028441d57200e6d1d3aa3e4f3fcad907e8e6317d19  log/off-comparison
049b0b0c3849e0881cf946a525375b4d3bd7e2db9e1a986e02784d62f44a498f  fresh/log/audit
63449ae298ffe09e3dff75c98b3918a3227ceac4582e69524dc288efb5100c0f  fresh/log/make-check
8c083a2fa3db141cf4c5aba8bd10ff5498cf1ae8ea148b95dc8e29bae46cfe32  fresh/log/make-deployment-0
f3976e6c79b85f62d13eb842bfdf5aa88c9f69c23c44c28bb0ea998946dac5a8  fresh/log/make-deployment-1
bf8c4cad8e20e8f30b9381d73f84583656f42f00452cdb9572038861d7ff30a8  fresh/log/audit-neg
d62089b221423c7450009a50a2e320995dc007620ddf219701c12100506d4225  race/log/matrix
d5857089d9b41a74c523f03e57fd5304c723f4f053f3509ce8c19487e02f21e0  replay/SHA256SUMS
```

## 最新主仓的独立复验

独立检出 3227ef2 并核对三路径差异和索引树；重建六个实际用户 ELF 和 clock 镜像，复跑三档 × 两编译器 × 原／新，原 18 例／档全部得到预期结果，矩阵摘要与原测试完全相同。未把复跑或编译档计作新的独立场景。编译时无法访问原始 HTTPS 取件，改用已授权的本地固定版本缓存；按当前 Makefile 逐项重验 11 份脚本／测试文件的 SHA-256 后，`make check` 和 IPC ± OUTPUT 部署模板离线链接均通过。两个模板原始摘要与上表一致。未运行本功能的 QEMU；关闭态八件产物相同，没有重复跑默认维护镜像。

原始独立日志摘要：

```text
72c9f157e0faad83745ed8388526aad3c6451bb15c451fff647056d40bb12e11  programs
eab2ae4b36cd90288cb096006f5929b7527163666bd217f00532c66633f56cb8  matrix
b66b91483befefdf3cc828232aede997fca744853c685a5567d673f65bbe4b3e  deployment-build
```
