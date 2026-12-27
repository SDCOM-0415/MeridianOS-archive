# UEFI 就绪证明细分：启动到登录提示，未看到 Shell

- 2026-12-27 CST，归档主仓 733b04733c24b0042c12ea97b092a661849274ad；实际私有树 `2e96413774ce4e7b9107994c538fce1827d77b6a`，从 `f0e66f31b03533d61c245682afe4648edb575fca` 增加默认关闭的失败后类别，补丁 SHA256 `774bf5088428e77c99d484edc64e5a5c847d3bcea0a796564b96345b26ed5e11`。授权、复查、时限和返回未修改，宿主批准/撤销等 44 项 × 4 个开关和树组合全部通过，日志行为一致。
- Linux 容器，`make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-programs live-resources installed-root-base installed-root-tool` 构建，独立 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 installed-root-iso` 封装。校验后运行独占 q35 TCG，UEFI 一轮、离线、合成只读，只使用固定一次性合成输入且直到三服务就绪及对应空白提示才发键。
- 真实 ROOT、三服务就绪、Name 与 Password 画面均出现。固定驱动一轮合成输入（仅观察 28 个请求，文本不存），等待要求的 Shell 画面超时。关闭虚拟机前串口未显示 init 退出或新失效枚举，无法确认保护输入是否收齐、发生了哪一层撤销、身份是否核验，不能宣称 Shell 运行。暂无新双固件稳定启动证据，不勾路线图。
- 空白 Password 截图与既有归档文件 SHA256 `d7bcd8567679b371924b8c936559174749535c6760d8c99a96f509798c34039e` 一致，不重复存档；无 Shell 截图或结束写入计数。关键日志：`INSTALLED: init and three services signalled ready; no login implied` 与 `timeout waiting for expected protected scanout state`。
- 全量只留 SHA256：运行 `0d3439656deca071db92ff8cb58e321a90a55e293e0ee0ddfb366bf3b44bdcda`；UEFI 串口 `8660a3d7883aa5283db2537621ada24f9d89b6e6a8e86e0c88ed55c0612848e5`；ISO `688dd4224268b2002e5b9bfff7dc4156f3209723fb62f47ca75b57a757cc9f78`。
