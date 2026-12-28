# 3A-3：挂载服务读超时的源码与历史证据对照

2026-12-28（UTC+8）。隔离 Linux 容器。主仓基线 `af31a8dffbd45a318f98da8d986bc8b1fb040b51`，文档提交 `542ec4ef1fa2f94e89449b87f05a4dd8370ef4d1`，候选树 `eae5d4b62aa5169ef1ca8ceae9fb53d06ca86e79`。只改 `docs/installed-system.md`，没有改变期限、权限、构建或代码。

- [旧双固件周期读取](https://github.com/SDCOM-0415/MeridianOS-archive/blob/9ca3e8a0ee89117e565ce655e7b32cdad5e1ffbe/stage3/92ca1df3ca5c62110c02259aabcbc8b4d4882227/login-runtime-preview/IO-SPAN.md)：未合入树 `66cba57` 的 `later 52` 是存储服务首次交换通过后的周期读；第一次 pending 核对即到期。原十列日志未见本次采样阶段。
- [旧 Legacy 首读](https://github.com/SDCOM-0415/MeridianOS-archive/blob/924086caac14d650dc4a037efbe57f6e7e4ac754/stage3/ea20b2188cb8bc793cb8447d9075864759831905/login-runtime-preview/ULTRA-LEGACY-INPUT-GATE.md)：`81 62 0 53` 是首次 184 B READ 的第二次 pending 复核到期，与前项不同。两项都不能据此归因为磁盘物理延时。
- [启动入口拒绝](https://github.com/SDCOM-0415/MeridianOS-archive/blob/b7559399bbaa1360e8d57e632a9452306a23ff86/stage3/4f962fad0e1fb45389f66591985109b15aaf685e/installed-service-admission/REPORT.md)：`init not published` 不是挂载超时。当前源码未接入所需的可信凭据来源，不将历史组合来宾日志归到主仓构建。
- [宿主时序投影](https://github.com/SDCOM-0415/MeridianOS-archive/blob/05ff5932687ade6748695489e24282b2c2640350/stage3/c5b4e1b4ffb6e1016bae0a74c603a7f40354c278/mount-first-read-timing/HOST.md)及当前源码核对 `op 1/2`、`step 1/4/5/7/8`、采样返回与设备通知含义。首读跟踪不覆盖周期读取；`io=0` 单独不能证明未读过盘。

复核：对基线独立检出执行 `git apply --index <diff>`、`git diff --cached --check`、`git write-tree`，核验仅有主题文档变更，逐条检查 3 个源码链接和 4 个固定存档引用；读取主仓后核对文档 blob `462dc4db71e7a23487b01806f88a23983fb574a4`。文档补丁 SHA-256 `84ccf381034fef9b4b7bbdbc10e0923a0d2176d22338e239ad22ae4b14c8068a`。子代理目录的暂存操作受环境写限制，未申请更高权限；根代理在独立检出验证。

仅源码与存档审阅，无新运行日志、截图、来宾、QEMU 或部署验证。未定位统一的实际超时原因，也未更改任何 3A 勾选。
