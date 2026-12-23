# 3A-2 / S3-IPC：可信内核显式命名

- 本地候选 eadc0c57eb51b1f3ff6a7fadd5f310e89a46b0b7，源码树 924beea5d9e84b6698d89c8c84555e1454dff261，准确父 d0d7f1d7ab7d200da546fc11d1c327c2df2ea6b4。2026-12-23 UTC，Dot Linux x86-64 本地容器，固定工具提交 f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da 经 Make 校验，QEMU TCG。
- IPC_DISCOVERY 独立可裁剪，每个现有 IPC 端点只能有一个名字，全局最多四个。1–24 字节 ASCII 小写短名，严格编码、尾部和保留字段。一份登记票据只允许该端点的实际所有者撤回，迟到撤回不得删除新的同名登记。成功关端点或退役所有者由既有同一保护同步清除名字。无用户身份、服务真实性证明、隐式执行/启动或自动发布。只返回现有端点生命周期标记，不新增 SEND/RECV 权限；原 FIFO 和 S3-EVENT 合同不变。
- 主机构建采用生产 IPC/事件 Rust，通过 ASan/UBSan；包括名字重复、非法编码/长度、四名上限、旧票据、权限、回收、512 次重复登记生命周期及 16,384 次既有 IPC FIFO 事件回归。真实目标 COFF 另独立验证不启用 IPC_EVENTS 也不依赖事件符号，不导入宿主 memcmp/bcmp。
- clean 默认和仅裁剪 IPC_DISCOVERY 都通过标准 all/check/iso/usb。普通 PE 474,112 B，默认 Live PE 1,013,248 B，距固定 BIOS 限额 1,031,680 B 余 18,432 B；裁剪 Live 1,008,640 B。ISO/El Torito、USB 的 BIOS 与 UEFI 载荷均逐字节核对。真实产品和夹具均核对 EARLY_RUN=0、EXT4_RUN_SAMPLE=0。
- 首轮产品和外置夹具目标 COFF 链接均发现 Rust 派生数组比较引入了不可用的 memcmp，保留原始失败；最终仅改固定字节比较，不加宿主库，不变导出接口。另有不合法的开关组合拒绝负控。没改 BIOS 上限。本轮不涉及文件/根卷、网络、凭据、用户态程序或 3B。

## 复现

在准确候选树按原 AGENTS 使用固定工具，执行 tools/build.sh NEW_BUILD TOOL_CACHE（默认）和在新输出目录追加 IPC_DISCOVERY=0 的裁剪。tools/stock.sh EVIDENCE_DIRECTORY 顺序运行相应 build/default、build/cut 的原版。tools/host.sh HOST_OUTPUT_DIRECTORY（先创建目录）验证主机；tools/verify-media.sh BUILD_DEFAULT BUILD_CUT 校验实际媒体的已链接 PE。

另准备同提交的独立外置夹具工作树，运行 python3 tools/apply-fixture.py EVIDENCE/tools/fixture.h，固定工具分别以新输出运行 make all iso 与 IPC_DISCOVERY=0 make all iso。使用 python3 -B tools/guest.py OUT bios FIXTURE_BUILD live 及相同固件带裁剪构建的 cut，再顺序运行 uefi。QMP 校验 TCG、Live ISO 只读、客体写/flush、哈希和真实显示，测试只用受控内核线程申请名字和传一字节纯数据。

结果：默认/裁剪原版双固件 smoke 及双固件正常/裁剪专项均通过。QEMU 实测两个协作线程争同名只有一个成功、查询不授收发权、旧票据不能删同名重登、端点关闭和 owner 退役清理，既有授权 FIFO 和接收事件照常。专项每次实际 QMP 监测零写入、零 flush、ISO 与合成盘 hash 均不变。原版 stock smoke 的既有可逆临时 VirtIO 测试会写入和恢复原字节，不作为专项零写的证据。不称真机/KVM或用户服务已验。
