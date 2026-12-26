# 专用键盘输入与服务守护：失败路径定位

日期：2026-12-26 UTC。主仓基线 `78e97e2e23ec527db05a3601acec228862b12394`；临时诊断树不发布。SeaBIOS、q35、单核 TCG，明确使用受信 RDSEED 正向档。仅人工光盘和布局 A 只读盘、无网络，固定 PCI 配置；测试输入只在日抛夹具中。

1. 组合候选加静态诊断后，真实三项服务就绪，进入名称提示。一次只输入合成名称，在口令提示前首次出现执行资格失败；子服务陆续收集，init 以 `0x102` 终止。
2. 加入子任务和设备的固定分类后，两个隐藏提示均显示。首次记录为设备输入状态无效，继而终端及服务组判定不可用，再终止运行中的已装任务。分离了设备的首个拒绝与后续调度撤销：`0x102` 不表示口令验证结果，也不是 init 自行退出。
3. 更细设备分类的这一轮，在输入任何字符之前 init 返回 `0x101 / 9`，即每子项就绪未确认，未再次到达同一设备路径。不把另一个故障当键盘修复或口令错误。

```text
MRD TEMP QA: device input state invalid
MRD TEMP QA: terminal not current
MRD TEMP QA: group security not current
MRD TEMP QA: installed execution admission false
INSTALLED: init departed; reason=258 code=0; stopped
```

没有完成登录、进入 Shell、执行普通程序、持久写入或双固件正向验收。失败窗口部分 QMP 统计未取得，不补报通过数据。只归档枚举类别和全量文件摘要，不包含输入文本、扫描码、保护后的记录或任何完整跟踪。

| 测试 | 私有诊断源码树 | 串口 SHA-256 | QMP SHA-256 |
| --- | --- | --- | --- |
| 1 | `dc8ca1139cee297ac80f07fae10af30b4d8fbf4c` | `42cd7f0ba09c4779ca8e6e14b5304ede8982bfef02e42f80b822d3c22e3a518b` | `7f89a8175ae907048bc0cc92e0750f55f9a85d3bac7e2fcbe902aebccc95e680` |
| 2 | `8f53dfe2654dae49b703db79683866f4ef43a213` | `86a49465601ca1f372f0fc71b25d85e4ffb9377e0be342cf324cbc33bb091be4` | `67d440798026521a5c23087e79232b019275097518ee2e1be7d08307a65871f4` |
| 3 | `9607ca25a9eca7932631e9529cdd7b8cb6da530d` | `c41805c3d757ec149b168bc3fc6c6bf79541531af5186b16bc83ed6a1a9dadf8` | `c3fda93cb0aeba46bf9a28b14e236791a56c27c859d4462f1434202b739b2f02` |
