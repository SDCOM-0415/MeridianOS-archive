# 3A / S3-EVENT：内核 PTY 从端可写就绪

- 本地候选 0e1bc6557e8631e06b806c7e5913ff8787a1f0ed，源码树 3f0dfe739be0bdc00c7b5d9d378faab512868614，准确 GitHub 父 5421e2f29187020beb3c30f01c1f0e2d6b0e4650。测试日期 2026-12-23 UTC，Dot Linux x86-64 本地容器；固定工具提交 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，固件 QEMU TCG（QMP 实测）。
- 私有版本化 PTY v1 独立尾成员；校验同一从端所有者和事件集合，门槛 1–64 字节。当前主端接收环有足量才报 WRITABLE，达到阈值可唤醒已挂起线程，低于阈值撤销；不预留容量，后续写仍可能返回 FULL。任一端关闭或模块停止终结写来源，原读来源仍可排空到 EOF。无主端、管道写端、用户 ABI、Shell/启动变更或默认订阅；不代表完整 PTY 或 S3-EVENT。
- 宿主使用实际 Rust PTY/事件和 C ABI，ASan/UBSan：涵盖两类 typed producer、owner/代次错误、队列满、重绑、回显占用、源释放、关闭原语回归及 16,384 次跨 64 个阈值的确定性容量对照。
- clean 默认和只写裁剪通过 all/check/iso/usb 及双固件原版 smoke。默认普通 PE 476,160 B／Live 1,017,344 B，BIOS 上限 1,031,680 B，余 14,336 B；裁剪 Live 1,016,320 B。对 ISO 文件和 El Torito EFI、USB ESP，以及 ISO/USB BIOS 固定偏移逐字节核对已链接 Live PE。
- 专项 Live ISO 在 SeaBIOS/OVMF 各真实验证：独立读写 level、主端关闭后先排空再 EOF、达到 64 字节前等待线程仍 parked、到阈值唤醒、超时、停启/旧句柄拒绝，以及只写裁剪后旧读接口和字节不变。通过 COM1、PS/2 正常输入及截图，Live 介质和合成 VirtIO 测试盘的客体零写零 flush、完整哈希不变。原版 stock smoke 的内置临时 VirtIO 写入测试会恢复原字节，不算 Live 推断；不是真机或 KVM 验收。
- 首轮外置全向量夹具 Live 1,040,384 B，第二轮压断言文本后仍 1,035,776 B，固定上限正常拒绝。保留首次源/失败。最终只把必要真实用例留给外置夹具，完整向量仍在宿主，专项 Live 1,029,120 B；未修改产品源码、默认功能、BIOS 上限或引导器来适应夹具。

## 复现

在候选根运行 tools/build.sh NEW_BUILD 匹配的固定工具缓存；裁剪用另一个 BUILD 再追加 PTY_WRITABLE=0。用 tools/stock.sh EVIDENCE_DIRECTORY 对应 build/default 和 build/cut 串行运行 stock；宿主用 tools/host.sh HOST_OUTPUT_DIRECTORY（预先创建输出目录）。介质检查用 tools/verify-media.sh BUILD_DEFAULT BUILD_CUT。

另建同一精确提交的独立工作树，运行 python3 tools/apply-fixture.py EVIDENCE/tools。使用固定脚本以两个全新 BUILD 运行 make all iso（第二个追加 PTY_WRITABLE=0）。在无其他 QEMU 活动时串行运行 python3 -B tools/guest.py OUT bios BUILD live、同固件 BUILD_CUT cut，然后替换为 uefi 重跑。实验不读取或写入宿主真实磁盘，所有 PPM 到 PNG 转换都核验像素一致。

首轮夹具日志末尾的 PASS 是外置 shell 在构建错误后仍打印的错误提示，不代表镜像生成；以固定工具的 PE exceeds 错误和无 ISO 为准。正式夹具脚本检查了 Make 退出状态和实际 ISO 文件。
