# 3A-4 部署登录：凭据接线、拒绝和冷却复核

2026-12-27，x86-64 隔离宿主，Rust 1.85.1、GCC 14.2 + UBSan、Clang/LLD 19.1.7。**未合入的候选，测试仅限宿主拒绝路径和离线构建。** 未运行来宾、未读取实际核准或凭据、未产生有效授权、未执行真实登录或密码核验线程，无截图。

## 对应源码

- 正式基线 `36359fcd078d49e8928d8d68442836cf4e200f61`（tree `1ffb4b4037fec012b8bc407375bb06997e063c62`）。私有的部署登录与存储服务等待组合 tree `d7160f483f3635a8d12fd1b20d591430cbe1b15e`，差异 SHA-256 `d92b5f6c5bee9cddd031807e63968d26d58028028d195f5c66e85b163c2bb837`。设计说明随 `a7e39a9` 新规则迁入 `docs/installed-system.md` 和 `docs/native-process.md`，未恢复旧文件。
- 初始凭据接线差异 SHA-256 `947f6e153f66a169d41aab5dda0e500b81d682f6651d03da9006712052c7cf3c`，最初以 `a5ece72` 为基线。独立源码审查按顺序追加冷却修正 `207c8c5dd53d13d0cf889c3adf2ac7db6f5ac3e8dc5252935109413ec4c074c9` 和交接前撤销修正 `7c88d9f11e8e73541a0a2d99a65cf09011d9410ee9b09aaae4d18071b775613f`；最终代理 blob `5e0ac5d16bad458e4fd3e42c90138c73a8b37886`。

## 核对项

- 同一永久控制台在冻结授权表前一次性登记受保护终端、普通会话来源和凭据后端。半途失败、重入、丢回执、提前冻结等不重新开放登记。默认不启用；未批准档在读受保护记录前拒绝。独立部署策略按角色绑定本次 ELF、能力档、受保护记录和对应卷／代次，不自引用 PE 摘要，不以文件存在、服务就绪或记录可读替代授权。密码算法与参数不变。
- 原始接线宿主测试：GCC+UBSan 与 Clang 两档累计 124 项存储适配器、62 项真实未发布读端用例。每组含 2 项登记成功但不能预检放行、27 项拒绝、2 项所有权守卫终止。两优化档 × 五种功能配置均拒绝同尺寸 ELF 替换、误卷与过期代次；18 项不支持的构建组合拒绝。宿主调度、设备及未接入的存储接口为替身，不能作部署授权。
- 独立审查找到两处失败冷却边界：耗时操作后拒绝时重新读单调时钟，取不到有效时间则停用并取消原请求；验证通过但尚未提交终端交接就撤销，也计入冷却，已进入会话后的正常注销不增加延迟。匿名时钟 100 Hz；旧拒绝例使用 123、实际拒绝发生于 124，截止 323 不符合预期 324。修订候选重新执行 Linux O2/Oz × 普通/固定前台四档，每档 9 个时钟条件和 5 个额外交接条件均通过，UEFI 对应四档对象通过。两次独立复跑与首次测试重复，不相加。未使用实际输入、账户或授权。

## 最新组合独立构建

`make -j2 check` 的 5 个 C 宿主程序、23 个 Python 检查通过。下例是在匹配 Rust freestanding 目标工具链、隔离构建目录中执行的拒绝档，未接入专用设备也未封签：

```sh
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 \
  PROCESS_TASKS=1 SERVICE_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_SESSIONS=1 \
  NATIVE_HANDLES=1 PTY_PAIRS=1 NATIVE_STREAMS=1 INSTALLED_AUTHORITY=1 \
  PROTECTED_CONSOLE=1 INSTALLED_LOGIN_FILES=1 TRUST_RDSEED=1 \
  INSTALLED_LOGIN=1 INSTALLED_LOGIN_PIN=0 INSTALLED_PS2=0 INSTALLED_COMMAND=1 \
  installed-root-programs
```

```text
176e765553b2e69be547c4205c024c8b2fb062c6ef2a882fd98341632f50cb23  unsealed PE
565d9c1eebcfaa8cf3c887a62c879032f024bf80aaa6023e102266b0f4a43a6b  command Shell
f4fa3d4d58206b3f4ebe209c5d3426437b113b04f2e72adc9919359eab00dc3d  deployed logind
946a299467ed5a8bc3e809c0ca36cd84b3c9e8085d80263e7654a310479d0bc2  raw check log
2f72ccef2d71eb9aed8e6beee5ad6cb3331949eaf6697b8e54a6448445a363dc  raw link log
fb648ebe54effa24914d945543f41c117250c08332abf952ef5b6ec2c1bad9b1  raw independent clock log
51bd9db0a2df684042be6abcba735832fcf69ef7b556168935dd0def76ad2d21  raw independent claim log
```

实际来宾仍须独立核定专用设备、熵源、保护卷与当前程序集，按同一构建生成准确的清单及新封签；不能复用旧封签。未覆盖来宾启动、普通登录、真正抢占／IPC 或重启保存，3A 不勾选。
