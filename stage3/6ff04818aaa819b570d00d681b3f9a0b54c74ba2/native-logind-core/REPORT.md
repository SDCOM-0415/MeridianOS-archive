# 3A-4：普通登录核验与会话清理核心（仅宿主与裸目标组件）

- 日期：2026-12-26 UTC。主仓提交：`6ff04818aaa819b570d00d681b3f9a0b54c74ba2`。基于 `4ce153d75e486c84c634e23d93b052a78ba6ab22` 的独立候选树 `de81cbef9711b3df5a2b017d2358a1a0d20114f7`。以下为合入前该树的结果，不能代替后续整合或来宾验收。
- Linux x86-64 容器；Rust 1.85.1，Clang/LLD 19.1.7。无 QEMU、KVM、来宾、磁盘或终端画面；没有截图、镜像或测试打包件。仅使用合成用户、挂载视图、服务端判定与事务，未提供任何真实密码、校验记录或密钥。
- 干净检出后 `git apply --index --check`、`git apply --index`、`git diff --cached --check`、`git write-tree` 通过。只修改首账户库两处方法可见性及注释，新增 logind 库和说明。核对 10 处文档链接/锚点。补丁 SHA-256：`6c23af7eca2879f6aa993059d4a4f194473b129431c9a74b16f2776f44a10214`。
- 主仓文件 SHA-256：`src/user/logind/lib.rs` = `6fd14cb5fe240acf1b304f9e5b3d15fb622b8f37bed4cdbb89cf90fffe32dc8e`；`src/user/first_account/lib.rs` = `cf7a0337fe1b74306b2f285b603649ec53fbf9c4e271c8dacb81ca001ed4c252`。

## 复核命令与结论

1. 宿主：对 `N=0,3` 各执行一次。以 `rustc --edition=2021 -Dwarnings -Copt-level=N -Coverflow-checks=yes --crate-type=rlib` 依次构建 first_account 和 logind，后者使用 `--extern first_account`。同档用 `rustc --test logind.rs -Cstrip=symbols` 及两项 `--extern`、对应 `-L` 编译独立夹具，`check --nocapture --test-threads=1`。两档均 8/8 通过。夹具 SHA-256：`412ae375814fab162ca833197535267c062ecfbb5a9f1d57d17afd1ef24d3db1`。
2. 使用主仓 logind README 的裸目标命令，另传已安装 `x86_64-unknown-none` 的 `--sysroot`；两库均通过。按 `rustc @sdk/targets/x86_64/rustc.rsp -Cno-redzone=yes -Ccodegen-units=1` 构建两份对象，使用 SDK 默认优化等级 2。用 `clang @sdk/targets/x86_64/clang.rsp -mno-red-zone -fpie -std=c17 -ffunction-sections -Isdk/include -c sdk/src/bytes.c` 编译 SDK 字节库。
3. `ld.lld -m elf_x86_64 -r -static -T sdk/targets/x86_64/component.ld --gc-sections --fatal-warnings`，以 `nm` 列出的 Service::open、poll、Drop::drop 三个对应符号为 `--undefined` 保留入口，`--defsym=memcmp=meridian_memcmp_v1 --defsym=memcpy=meridian_memcpy_v1`，链接上述三个对象。保留的可重定位组件 `nm -u` 为空；不含进程入口或具体代理。未执行目标代码。

关键日志：

```text
driver: 360 B, challenge: 176 B
A+B: 2048 synthetic cycles, 2048 checked releases; no secrets, KDF, guest or disk
test result: ok. 8 passed; 0 failed
PASS first_account bare rlib
PASS logind bare rlib
text  data  bss  dec
6657  0     0    6657
PASS no undefined symbols in retained service object
```

每档分别 1,024 次 A 和 1,024 次 B 合成会话循环，核对每次仅兑换一次、释放未确认时不接新请求、注销/锁定/撤销/首任务退出后释放。另覆盖缺提供方、HOME 不可用、时钟边界、错误控制消息、跨代和错属主记录、核验期间记录变化、过期、最终拒绝、回执不符或丢失、停止与清理接管。调用真实 first_account::create/status 配合合成文件系统，发布的 MFAC v1 仍锁定；未进入密码查询或授权。**合成 Checked 仅测试协议，不是密码验证。**

## 前序与失败记录

在较早基线 `2ede34e48490aec627cd9c4817b31d5450392b3b`，初次直接编译裸目标因默认 sysroot 缺少 `core` 报 E0463；指定配套目标 sysroot 后成功。另在 `-Copt-level=s` 下，两份库可编译，但保留服务入口额外检查独立对象闭合性时，现有 Deployment::validate 仍引用 Rust `slice_end_index_len_fail`，未通过无未定义符号检查。改用 SDK 默认优化 2 重新链接通过，没有改写校验或提供空函数。最终基线重做宿主与 SDK 全组。完整日志不入仓，仅列 SHA-256 与结论：

| 记录 | 结果 | SHA-256 |
| --- | --- | --- |
| initial-compile | 宿主通过；首次裸目标 E0463 | `b7494f0320d082c121605793d306d045219762aaef8167f413aba9570ba516b4` |
| sdk-target | 补齐目标 sysroot 后通过 | `1cf16c9c4e10dc311c3b3abf20586c495a35cb064185d8d9e2a320e2a0b7b74a` |
| updated-compile | 拆分记录后两档编译通过 | `f727cf14e7fd444c84fb9fcea2561e92b32b31e8b16e9676dbf08d7e5799b02a` |
| host-driver | 初检 8/8 | `dfee2b95427dad5ac56d1bbd134806a466ee23ffdf2d7ac64d4b4d9babaa6266` |
| replay | 前一基线干净重放通过 | `d63af5540aec11953a39410155234e506c83cc95c9243a449b8693982e277578` |
| replay-host | 前一基线两档宿主各 8/8 | `80405bef16177be67baa357cea223480ca12c68c9c1d10f3657c2c80af473dd7` |
| replay-sdk | 前一基线库及部分链接通过 | `171a09ddca88625a4cd4c9a725144c577f0793ec15d346876fe870212dee9e63` |
| replay-object | 优化 s 保留段仍有未定义符号 | `c2295bafa1369d373567402417c11ca2bd8410e6632df6d2ac019296c4b1252a` |
| account-validator | 优化 2/3 对照无该引用 | `567609a8b3b1d3c29348e0a91609f3b229ee02659a7dd2fef51c6b851e5ed3e6` |
| sdk-component | 前一基线优化 2 保留段通过 | `172235a7514ee016c140513ab01ec9eec5ffc76f11f538ed7ecf3c3bd71f7b00` |
| current-replay | 4ce153d 干净重放通过 | `ef03aba0cde9a670e2d505ff75281a16f45d811c74caa02d55dccc17a2e38996` |
| current-check | 4ce153d 宿主两档及裸目标通过 | `722acced76a08b28e7e88310ee599918a809e715895aa33967e26fcaa074f55e` |
| check-final | 复核夹具命令后同树复测通过 | `7aee2478a70b7f18a82afdd67029ba6aa192941dd89fd62d3b3dbb65c2dcf685` |

**未验证**：可信授权来源、真实持久账户与安全输入、密码 KDF、跨进程会话和密钥环撤销、从已安装根启动的登录服务、用户态 Shell 及文件保存。现有只读根存储视图不提供这些能力。无启动或内核变更，不以本项勾选任何 3A 条目。

## 最终主仓树复验

在会话凭据提交 0b22a1bfa0f4ac8bd30f2bc2c104800daf739daa 的同一基线树原样应用三文件补丁，最终受测树为 6c7fb5900e201075ee0b1df5c44f555ce8decb1c。独立复验保留补丁原内容，Rust 宿主 O0 与 O3 各 8/8，并完成同一 SDK sysroot 的裸目标编译和可重定位链接；未定义符号为空。最终复验完整日志 SHA-256 71cbf632d5815097ebc3bea7e230e9b4c31a0426b253adfef463d39be2df9ec0。未启动 QEMU 或用户进程，无来宾或生产登录。宿主复验程序不随此记录公开。
