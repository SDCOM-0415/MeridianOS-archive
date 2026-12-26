### 三组件补测：登录中途与 PTY 使用时立即撤权

2026-12-26 UTC，同一正式树 `d925ee7eb913ac0373e495cef178f3a83c3cf0bf`、宿主环境和两份只读样本。沿用同一套 Rust 对象和合成后端，夹具在两个时点分别断开专用设备、撤销凭据来源或撤销启动授权：`CASES="DEVICE_SECRET CRED_SECRET ISSUER_SECRET DEVICE_PTY CRED_PTY ISSUER_PTY" bash host/check.sh OUT FIXTURES`。两布局 × GCC UBSan / Clang × 6，共 **24/24**；样本 SHA256 均未变。

- 秘密输入中断：未交付或消费，零显示、零命令、无普通会话，回收 4 项。
- 普通 PTY 中断：只有原提示符 7 字节，未送命令。每例暂存、消费、废弃、会话释放各一次，回收 5 项。
- 两组均核对原终端与后端租约一一释放、合成输入和暂存缓冲区已清零、旧 PTY 不可用，`resources=clean`、`writes=0`。仅宿主模拟撤销，无真实拔插、来宾登录或截图。

运行全量日志 SHA256：`88b83cf882cfbfa75b22bd7044634de4dc607ae849ac80ee168e493a70769c9b`（24 例通过）；前置单布局六项调通 `f79fd3f356c6bbc2a932a317299cf30cc73d0ffae1a18d74e740f9cf95aafb8d`（不另计）。
