# 3A / S3-EVENT：内核匿名管道写描述符可写就绪

- 候选 581d5ecc446c30f80da3df5f8d8cd6b9bbbc7644，源码树 d753919e3c39c07e0492d37d0efdcf0eb0391d45，准确 GitHub 父 2eb03eb3180f4d62b8ead0f6f2566c5a11419fc9。2026-12-23 UTC，独立 Dot Linux x86-64 本地容器，QEMU TCG。固定存档脚本 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 经 Makefile 的清单逐文件验 SHA。
- 可信内核的现有匿名管道写描述符可显式绑定版本化写就绪接口：同一所有者与现有代次核对，1–64 字节阈值，是当前可写容量而非预约。端点状态和通知在同一既有 guard 下更新，任一端关闭独立终结写来源；关读后写和新订阅仍为 BROKEN，关写后的读来源按原规则先排空再 EOF。读/写/PTY 写的 typed 来源互斥。未接原始管道、用户 ABI、执行、Shell、启动或外部通信。
- 宿主 ASan/UBSan：16,384 次覆盖 64 个写阈值的容量、背压和槽重用，32,400 次原读回归；分别核对错误来源、所有者、代次、容量、取消引用、EOF 与 BROKEN。可写功能依赖现有读事件编译开关，不支持的显式组合被 Make 拒绝并留底。
- 干净默认和 PIPE_FD_WRITABLE=0 均使用标准 all/check/iso/usb。默认普通 PE 476,672 B，Live 1,018,880 B，固定 BIOS 上限 1,031,680 B，余 12,800 B；裁剪 Live 1,017,344 B。ISO 两种 El Torito 及 USB 两种 PE 逐字节核对，无调高上限或选择裁剪替代默认。
- SeaBIOS/OVMF 专项 Live 使用的是合成 VirtIO 样本盘，无客体写入和 flush，退出后 ISO 和样本盘哈希不变。stock smoke 的已有小测试盘会按原脚本可逆写入复原，不等同于专项 Live 零写。不声称已接用户态进程、系统调用、真机或 KVM 验收。

## 复现

在候选根运行 tools/build.sh NEW_BUILD 已固定的工具缓存。另在全新 BUILD 追加 PIPE_FD_WRITABLE=0。tools/stock.sh EVIDENCE_DIRECTORY 对应 build/default 和 build/cut 顺序运行原版烟测。tools/host.sh HOST_OUTPUT_DIRECTORY（先创建目录）运行同版生产 Rust/静态 C ABI 的宿主测试；tools/verify-media.sh BUILD_DEFAULT BUILD_CUT 核对实际 PE 在两种媒体的放置。

从同一候选开另一工作树，运行 python3 tools/apply-fixture.py EVIDENCE/tools/fixture.h；分别用两个全新 BUILD 运行标准 make all iso，后者加 PIPE_FD_WRITABLE=0。按顺序执行 python3 -B tools/guest.py OUT bios BUILD live、同固件 BUILD_CUT cut，再改 uefi 依次重跑。脚本验证 QMP 未用 KVM、实际客体 COM1/PS2、原始图无损转成 PNG，同时保留进程退出后写入、flush 和磁盘散列整表。

结果：默认及仅写裁剪的 SeaBIOS/OVMF 原版 make smoke 均通过。两固件各通过正常/裁剪专项：未达 64 字节阈值时实线程保持 parked，达阈值才被唤醒；读端关闭唤醒并保留 BROKEN，关写保留缓冲并最终 EOF；复用旧票据拒绝，裁剪旧读接口仍传真实字节。上述构建和 QEMU 首轮没有非预期失败；files failures/ 下保存明确不支持的配置负控原始日志。外置夹具 Live PE 为 1,028,608 B，未改变正常 BIOS 上限。
