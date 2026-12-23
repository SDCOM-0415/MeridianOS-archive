# 3A-1：以显式信任的 RDSEED 启用内核随机数服务

2026-12-23（UTC+8）。主仓 `5d8479c1c4f59464e7ea60a84dfd302ebde1ab3e`、正式干净受测提交 `95f22cfbff2ea04d769f577eeeb61b1debdf8668` 的完整代码树相同：`2e4104538a1b517c7950e6b839afb488fd61be4c`。

- 复用 BearSSL 0.6 的 HMAC_DRBG/SHA-256 最小子集。官方 MIT 许可及五份 C 源逐字节核对；启用组 EFI、Live EFI 和 BIOS 映像均含许可。宿主通过 NIST CAVP 的 120 条标准功能向量。
- 默认不编入。只有显式 `TRUST_RDSEED=1` 且取得可信种子才供数；缺 RDSEED 不用 RDRAND 或时钟替代，重播种失败不修改调用方缓冲区，`rng` 只显示状态。
- QEMU TCG 下 SeaBIOS/OVMF 两组干净构建、4 组 smoke、6 组正常树状态/重启及 2 组外部探针均通过。外部探针故意让重播种失败，验证拒绝后终端仍可用，探针未进入产品源码。
- 日志不含运行期随机字节、种子或密钥。只确认实现功能，不证明真实硬件熵质量，不提供用户态、认证或 TLS，也不关闭整个 3A-1。完整复测见压缩包内 README。

[BIOS 启用](bios-ready.png) · [UEFI 启用](uefi-ready.png) · [BIOS 缺少来源](bios-absent.png) · [UEFI 缺少来源](uefi-absent.png) · [BIOS 故障探针](bios-fault.png) · [UEFI 故障探针](uefi-fault.png) · [日志与复测](evidence.tar.xz)
