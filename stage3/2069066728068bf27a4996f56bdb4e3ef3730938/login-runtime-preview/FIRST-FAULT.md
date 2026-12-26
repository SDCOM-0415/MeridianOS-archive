# 已安装服务首次故障记录：Legacy 与 UEFI 不同

- 时间：2026-12-27 CST。归属主仓 2069066728068bf27a4996f56bdb4e3ef3730938；独立调试树 `6666707849d62dc85052839a2638cc3b1d3f6ce6` 从未合入的 `1f0e3655ff312b88d1731294334e82ddbcb305c5` 构建，并不等价于该主仓提交。诊断补丁 SHA256 `fc0c57cdfd650c245a6d7f455bb816405e86888ee92d802bc37ce4fe16a6a4ec`。没有叠加 PCI 缩减候选。
- 宿主：同工具链容器，开启可选已安装角色和默认关闭的 `INSTALLED_READY_TRACE=1`；`make VERSION=dev REPRODUCIBLE=1 installed-root-programs live-resources installed-root-base installed-root-tool`，再执行 `make VERSION=dev REPRODUCIBLE=1 installed-root-iso`，以干净目录正常完整链接封装。早版 Rust 目标对象未链接（动态数组索引产生未解析边界检查），终版使用固定槽下标；最初光盘打包临时空间不足，释放合成镜像空白块后重新封装通过。终版 9/9 宿主模型，覆盖两槽的实际 dispatch 重试、不覆盖首次返回，宿主日志 SHA256 `bda28bbf3bd1618559c197b94c7e3f6579b1bc0eeae78cb9e291d33d95f675f9`。
- 来宾：独占 QEMU q35 TCG，Legacy/UEFI 各一轮，离线合成只读盘，逐项复验 ISO 与介质哈希。只等待启动，不注入按键或凭据，未进入 Shell，未运行存盘验证。未捕获有意义的用户态画面，不附截图。没有更改原先期限、权限或启用策略。
- 两轮均是 `INSTALLED: init departed; reason=257 code=9; stopped`。这是 init 就绪阶段的通用失败，不能单凭串口终止码推断失败角色。

| 固件 | mount：绑定 / 首读 / 发送 / init 收取 / 两次时钟 / 退出+1 | device：同列 | 观察 |
| --- | --- | --- | --- |
| Legacy | 81 81 82 53 1 1 12 | 0 0 0 0 0 0 0 | mount 绑定和首读通过；READY 发送返回超时，init 接收被拒，未观察到 device 首次交换。 |
| UEFI | 81 81 81 81 1 1 8 | 81 81 81 81 1 1 0 | mount 与 device 各自首次 READY 发收通过，随后观测到 mount 退出码 7。尚未区分其后续错误与 logind 等待的先后因果。 |

每个交换以阶段十位、结果个位编码：8=第二次检查后完成回调；5=第一次检查拒绝；结果 1/2/3 分别成功/超时/拒绝；零为未记录。现有时钟返回的 1 表示当时未过期，无附加时钟读取。仅在服务回收、启动失败后打印匿名枚举。
  
- 全量本地日志仅留 SHA256：运行 `42814d2f60fb2dfb3bde94bfd41fabfa24fe6608433d65aeea8fdcaab7c59d92`；Legacy 串口 `7bee685394a0099717ed6abe77c1d79a1ed8068d26a02f9b9092d8c2ca43efb4`；UEFI 串口 `2caa2a209810c1ac92dc6f323458a4a05f3f0edb5ed79b63fdc5cb33e88cb071`；ISO `d50489f5a98fc6d7fa7834647170cb73c7eaee4c49842d31832e513058a7039c`。
- 两轮均未通过启动验收；诊断树不用于正常运行，没有路线图勾选。
