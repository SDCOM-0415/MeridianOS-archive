# 部署双盘预检：未提供独立核准时双固件安全停止

- 日期：2026-12-27（北京时间）；主仓 ea20b2188cb8bc793cb8447d9075864759831905，树 46354d7fc68802f1f9283fa11b339bbd14c08922。从该代码试链的独立拒绝档 PE 107520 B，未链接测试授权来源或模拟设备。原驻留部署记录和合成 B 清单按固定工具封装为只读双固件 ISO，BIOS/UEFI El Torito 项均已读回；完整 ISO SHA256 `6ccc5049dded9069654fe4efc53046dfc49d139bd63fbe817e2e14c3306962d9`。方法详见 [宿主构建记录](REPORT.md)。
- Linux 云端隔离容器，独占 QEMU q35 TCG，`-nic none`、只读合成启动光盘、**未挂任何数据盘**、无键盘输入。使用同一光盘依次启动 SeaBIOS、OVMF，经 QMP 复核启动盘只读、无 KVM、无 Virtio 数据设备。私有验证脚本 SHA256 `64670e1c71c7b38269113c588573d2aeb0016e3204f02584fde3dc27e1b49aeb`，只报告固定启动行与读写计数。
- 两轮均从实际对应固件进入部署内核，依次显示以下提示，最终不绑定根、不启动服务。QMP 启动光盘写入、写操作、FLUSH 都为 0；ISO 测试前后哈希相同。
  1. `INSTALLED: record read; HOME B`
  2. `INSTALLED: independent pair sources unavailable`
  3. `INSTALLED: root not bound; stopped`
- 截图：[Legacy](LEGACY-REFUSAL.png) | [UEFI](UEFI-REFUSAL.png)。两张仅显示固件和拒绝信息，无输入或账户。该组只证明**缺独立核准的拒绝路径**；未验证真实两盘获准、实际挂载、服务、账户、登录或文件写入，不据此勾选路线图。
- 原始日志只留摘要：运行 `61a34effd67a3abb53c25fa9a188929f79399b52a6a212be36230d5f96f3cae2`；Legacy 串口 `58017e690ecf53ee98aa325f37e83a564ac3f1bfca665dbaa7399ccbb44ea3a3`；UEFI 串口 `098db36f8b69609c00e82fc02bdcbdafd79ce618d48b6f646cdd693e616f345e`。PNG SHA256：Legacy `aa7f30944c143907f35c154c7357da2e85149c1765fc329e4e66c8f88eca2bc3`，UEFI `e1087fd40e13dda989408ee076e455310988975bd65940326e8365f3f6371ef6`。
