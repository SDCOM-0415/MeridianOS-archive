# 独立开发保管方：宿主边界

仅运行宿主：真实 login_owner、login_password、first_account、logind 和 D-029 编解码器，对接模拟内核与终端。程序摘要和卷标识为合成值，MLPV 仅使用一次性随机测试输入；不读真实介质，不包含可启动的授权文件。**不验证 fw_cfg、实际终端显示、mountd、服务 READY、登录成功或任何固件。**

从同版主仓根目录执行（外部目录中的三个文件保持相邻）：

```sh
for CC in clang gcc; do for OPT in 0 2; do CC=$CC OPT=$OPT bash "$TESTS/check-host.sh"; done; done
```

Rust 1.85.1、Clang 19.1.7 / GCC 14.2.0；GCC 构建另开 C 侧 UBSan。A、B 分别覆盖注册顺序、预检、启用/冻结、持有/绑定/脱离后不复活、角色和世代、终端别名、ACK、模拟两项监督见证、隔离和会话拒绝。逐字节扰动 512 B 收据与 304 B MFAC+MLPV；世代和 nonce 属宿主授权输入，改为**另一有效非零值**不是介质不符；和独立预置不符的构建、策略、卷、角色、账户、记录则必须拒绝。全量原日志不入仓。

关闭开发档的 login_owner 单编译单元 COFF 对比：x86_64-unknown-uefi、os_installed_verifier、opt-level=2、panic=abort、codegen-units=1、禁红区及循环/SLP 自动向量化，同路径下与 4c74aee 对比一致。SHA-256 62626460a2e7ab0f89d114e00c381f67e275b42cf4b46cdd41d7867a9e8d39e9，无开发接收入口。此比较只覆盖该对象，不是整包对比。

同一保护内的单向失效附加 3 例：监督确认前撤销、确认后不经下一轮轮询直接撤销、首次提示后撤销；撤销后即使收到肯定通知也不得重新开放。宿主直接调用失效接收端，不代表实际来宾 STOP、异常或硬件路径已运行。

**结果：**四档均通过。每档 A/B 各 863/863（47 生命周期、512 收据逐字节、304 记录逐字节），合计 6,904/6,904。宿主失效通知在模拟内核端直接触发，不执行实际进程退出。摘要见 `host-logs.sha256`。
