# UEFI 登录：受保护终端在收取输入时失效

- 2026-12-27 CST，归档主仓 934a5262b2af7aa987b95911e33f95a2539992c4；实际是未合入的私有树 `01dbfcfb0b92447e3f9ac95ac0ced9b443c77f68`，从 `f184a0113af8bff6eea519d9bd13e7d074d0ce99` 增加单次匿名阶段观察（补丁 SHA256 `be29d1f26e6bf0bc8d8d426def92654032bdc860d4c584a401b59abb6939e210`）。新增显式默认关闭的 `INSTALLED_LOGIN_TRACE=1`，未修改正常校验和截止期限。
- 完整构建与封装通过。同容器 `make VERSION=dev REPRODUCIBLE=1 installed-root-programs live-resources installed-root-base installed-root-tool` 及独立 `make VERSION=dev REPRODUCIBLE=1 installed-root-iso`；独占 q35 QEMU TCG，仅 UEFI 一轮、离线合成只读盘。固定驱动只在服务就绪与画面匹配后提交既有一次性合成账户，不尝试替代输入。
- 三项服务就绪，真实根卷启动确认；Name 与空白 Password 提示出现，一次测试输入后系统停止。只观察请求计数，未保存输入。未达 Shell，也未进入正常结束的写入计数阶段；没有保存或重启检查。Legacy 不在此窗口范围。与上轮 PNG 相同，复用 [Name](UEFI-LOGIN.png) 和 [空白 Password](UEFI-PASSWORD-PROMPT.png)，不重复保存。
- 串口关键段：
  - `INSTALLED: init and three services signalled ready; no login implied`
  - `INSTALLED QA: handoff stage loss-at loss: 2 2 39`
  - `INSTALLED: init departed; reason=258 code=0; stopped`
- 匿名阶段 2 为已发布口令提示，3（受保护输入交齐）未达；首个丢失类别 39 为设备读取失败。此轮定位到读取路径，不能确定具体设备硬件原因，不能推断凭据验证有机会运行或它的结果。未发布诊断源码，未验收普通登录。
- 完整日志只存 SHA256：助手窗口 `0c8c5d1155768f187268c41e4afc08232b79b2ed895cb8e430a776eee08cc3e5`；UEFI 串口 `329366b63f2e397759ca89c716fa671e55c149201d8374e541a2083261769062`；ISO `c3689fd6192a4d22d862f28b79e0c3150caa2c408b8716ac4d442d7994fbcd33`。
