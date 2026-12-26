# 诊断候选：双固件均到达登录提示

- 2026-12-27 CST，归属主仓 934a5262b2af7aa987b95911e33f95a2539992c4；实际临时树 `f184a0113af8bff6eea519d9bd13e7d074d0ce99` 未合入。在前一轮 `2e60b85a93ac78721de65b6a7f013b7382ec0a85` 上仅增加首次失败时输出的匿名循环分类（补丁 SHA256 `44886c7f4330b1b8ce60676f289d9805f5ad466386b890d7eb9be43c41286b02`）；未改变已有时钟读取、截止时间或授权。
- Linux 退避独占窗口，QEMU q35 TCG Legacy/UEFI 各一次；仅离线的 Layout A 合成只读介质。启用可选受保护已安装角色，使用 `make VERSION=dev REPRODUCIBLE=1 installed-root-programs live-resources installed-root-base installed-root-tool` 及干净封装目录的 `make VERSION=dev REPRODUCIBLE=1 installed-root-iso`；校验 ISO、盘和现有驱动脚本哈希后运行 ready-comparison。这轮未输入键盘。
- 双固件均确认真实 ROOT、已安装程序核验和 init 及三个服务就绪。串口关键段：`INSTALLED: init and three services signalled ready; no login implied`。因没有进入失败排空路径，本轮未捕获上次 Legacy 时钟错误的具体阶段，不能把诊断档单次重复成功当作解决间歇失败。
- 两轮 ISO / 合成盘都测得零写操作与零 FLUSH，合成盘前后 SHA256 相同：`f7ce276e917b103c0161b7c2cf9104f34f49ac06d51c8bff5713d3b68ec2f245`。未检验凭据、Shell、前台进程、保存或重启；不勾选路线图。
- [Legacy 登录提示](LEGACY-LOGIN.png) 只见空白 Name 提示，PNG SHA256 `f745f9dd9214d9a42eb5c7613e1bcacae3dc0d0ce69f410f10ba6dfa36646993`。这轮 UEFI PNG 与同目录 [上轮画面](UEFI-LOGIN.png) 逐字节相同，SHA256 `820c4262c683111d4debfb522f48d05bfc63e4d6467c37c97775e6a6efcaba85`，不重复保存。
- 全量只存 SHA256：运行 `486e5b54d90574a7880ac23c2c9a22ebc23356b8f8b483d91de4e261156a0ab6`；Legacy 串口 `aefb0aa43e2e16ff5ccae1bff75a183713118f2246aca1705d71819ceaa2fc7b`；UEFI 串口 `8660a3d7883aa5283db2537621ada24f9d89b6e6a8e86e0c88ed55c0612848e5`；ISO `ae460bacd3f6a3d82db711e9389959f07f78ee65e4ce1aedd3e9d30c03f757a1`。
