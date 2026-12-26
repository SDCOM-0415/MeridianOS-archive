# 受保护键盘状态诊断：启动未到输入阶段

- 2026-12-27 CST，归档主仓 7e8894ed15321a70bc671a80c23e465160291598；实际未合入诊断树 `4cd762cc5c272803c92592bc015c158eba37e3e4`，从 `01dbfcfb0b92447e3f9ac95ac0ced9b443c77f68` 加诊断补丁（SHA256 `d860c20b60cd6f20ffa5734fa04bbb326bbafed94d3df0375c19ef814d677c1b`）。默认关，仅在既有清理输出固定设备丢失分类；不存键码、输入内容或账户。
- 完整构建 `make VERSION=dev REPRODUCIBLE=1 installed-root-programs live-resources installed-root-base installed-root-tool` 与独立 `make VERSION=dev REPRODUCIBLE=1 installed-root-iso`；固定脚本、ISO、合成只读盘核验通过。宿主实际 C 解码与 Rust 记录、模拟端口，GCC UBSan/Clang -Oz、诊断开关两档等价，95 种可打印字符、16,384 个合成译码转换及每档 17 个正常保护拒绝路径覆盖。宿主记录 SHA256 `6eebe19627b10f4fd38b3c2dc35a1954a64a7c2a9feb0b2ba872bb87a30c4b8e`。
- 独占 q35 QEMU TCG，仅 UEFI 一轮、禁网、合成只读盘。未到登录提示、未注入按键、没有键盘状态样本。三服务未全就绪：mount 和 device 首次交换均已成功；mount 后续 READ 在第二次检查超时（`later 62`），以 7 退出；init 登录服务收取拒绝，最终 `reason=257 code=9`。此轮没有通过登录，不新增对设备读取原因的判断。未获得合格画面或结束设备计数，不改路线图。
- 完整日志只存 SHA256：运行 `77c6ead4189dad7cff1fe42c950b15455d7bd28389efad47ebd5978f4657794c`，串口 `b6e2e612b8ccdde76b83669daba5193b6a73a60d7ecd0b870bce71c6839f52bd`，ISO `03162d90617b050f0ee9cc15e2ed1b23e500e3a2ac6e3c8425342c0cea5e8330`。
