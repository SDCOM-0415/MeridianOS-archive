# 已安装系统服务：设备就绪失败跟踪

2026-12-26 UTC。初始程序基线 78e97e2e23ec527db05a3601acec228862b12394；后续正式仓仅添加独立 HOME 库，本次不调用该库。只读人工 GPT/ext4、单核 q35 TCG、断网、独占。各次重新封装并核对布局 A 的系统清单与五程序。

- 有界 PS/2 候选 fa787728ea551a5263b07c71066544b66506d1ce：两次 Legacy、一次 UEFI 均启动 init，但在任何键盘输入前以 0x101/9 结束。**三场都没测到键盘修复**。
- 临时静态诊断首次 Legacy：设备服务常规退出前报告发送 READY 失败，随后 init 收 READY 被拒绝，mount 服务被收回。另一轮设备服务返回时钟检查失败，mount 服务也报告时钟检查失败。均未启动 logind，未看到普通登录提示。原因尚未细分到某个时钟分支或某段超时；未据此调整期限或取消任何读取复验。
- 另一次较早的 Legacy 已捕获实际三服务就绪及登录提示；不能把某一轮的成功扩大成稳定双固件验收。

    MRD TEMP QA: collecting device storage role
    MRD TEMP QA: storage readiness send failed
    MRD TEMP QA: init readiness receive denied
    INSTALLED: init departed; reason=257 code=9; stopped

另一轮的早期原因是 storage clock check failed。所有失败窗口均没有发送任何键。没有取得完整块统计的失败窗口不补报零写统计；两种附件配置为只读。不含私有批准、账户、记录原文或任何完整跟踪。

| 场景 | 串口 SHA-256 | QMP SHA-256 |
| --- | --- | --- |
| Legacy，慢速计划 | 856539981096e747eff1c3f0ee69992fc856f0fd8f553d4cc7e5064afd3d1ea1 | 4a85d71be6751bbc4e6cb6e90dfbadffbb10edf7b46f2457294ccf9ed0e78145 |
| Legacy，普通速度计划 | 856539981096e747eff1c3f0ee69992fc856f0fd8f553d4cc7e5064afd3d1ea1 | e7061b4d1384ee1ffbfc1afbf970ee6e5e339ebf3991e5bdee7b9d6f99572103 |
| UEFI，普通速度计划 | 06f04b3645d78a5f424a15e8b77636b1c7c1d8c3d43dbb9efc912401746593e7 | 1c2fc585c0ec50d63f485447589cf0b874d7539e957f2d50caf11c05f04cdcc5 |
| Legacy，只查 READY / 首轮 | db37735fc37a3f41663ce95b00a27c104a99bf5c437b44bd48d652b2fa2a3bc2 | 7f37cd9095c8571bdec201724e722c43fc348b359f214b55b4b6f3b48933ab2b |
| Legacy，只查 READY / 第二轮 | c33bc9440d054fc1633c9c7ccd917588076cd80a44bd7e6a2ca10a19b66ef927 | fdf19a31b7000f2cdaf071de5fe7c97263a27784dbabdbe8625767b3163e61a3 |
