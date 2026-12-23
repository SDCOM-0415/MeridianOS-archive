# 3A-4 SDK Scope：同树默认构建与双启动补证

- 测试：2026-12-23 UTC，Dot Linux x86-64 本地容器，固定工具及源码；未使用外部 CI。
- 本地候选提交：31fe7b7e5501ce5d3afa410c659d6179d0945712
- 候选源码树：071ff4866433aa13957b8da17d0c3fb14d6a5856
- 精确对照父提交：deebc7c06c2644b25ff9e494f7ae44f58fa7586e
- 父源码树：fc745a834e2471c7ba9b476ad603ee099090c48f
- 存档固定脚本：f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da，通过两树自己的 Makefile 校验 SHA-256。正式测试用默认模块/选项，没有启动或执行 SDK 产物。
- 这份补证仅覆盖现有内核/引导回归；裸 SDK ET_REL 两语言、宿主 API 与故障及独立可携目录的证据留在原 SDK 包，不把宿主验证当成 Meridian OS 用户态运行。

## 复现

1. 新建候选和精确父的干净独立工作树，分别使用全新 BUILD 目录。固定主机工具版本见环境日志。
2. 各运行 make BUILD=<new-build> clean、make BUILD=<new-build> tools（已有原样固定缓存可放至 make -s BUILD=<new-build> tools-dir，不改校验）和 make -j2 BUILD=<new-build> all check iso usb。
3. tools/audit.sh 比较普通、Live PE 和 BIOS 层级；脚本预期两组输出分别在副包工作目录下的 parent/clean 和 build/clean。tools/verify-media.sh 从每套实际 ISO/USB 提取并比对 UEFI/Legacy 载荷。记录包含完整制品 SHA-256；不把 CodeView/PDB GUID 和据此变化的内嵌完整性校验误判为代码变化。
4. 候选树串行使用 make -j1 BUILD=<candidate-build> smoke。SeaBIOS/OVMF 在原版固定脚本创建的虚拟介质中启动，QMP 检验实际使用 TCG。原始 PPM 逐像素无变化转换为 PNG，见 tools/capture-stock.sh 和 firmware/。
5. 未在物理电脑、KVM 或实际装机环境执行；不验收 GUI、完整 SDK/用户 ABI 或 Meridian 用户态执行，也不替代独立 SDK 包。

## 早期失败

首次 PE 对照在父 clean build 尚在进行时执行，找不到父成品；保留原始日志，等两组构建结束后重做，不改任何候选源码。
另外原工具缓存不含 llvm-readobj，改用同一固定工具环境的 objdump 并复核 PE 节头 RawSize。实际介质核对首轮日志记录了两输出名均为 clean 的外置诊断目录冲突，改用角色区分后重跑成功。均不涉及产品或引导路径更改。

## 结果

- 候选与精确父默认干净构建均通过 all、check、iso、usb；原版 host 检查见两套独立日志。
- 两树普通 PE 都为 473,600 B（.text 356,352、.rdata 87,040），Live PE 都为 1,012,736 B（.text 370,688、.rdata 611,840），Live payload object 均为 524,730 B。BIOS Live 上限 1,031,680 B，余 18,944 B；无原始文件大小、节布局或编译代码变化。逐字节对比：普通 PE/BIOS 安装硬盘镜像仅 CodeView GUID 8 字节不同；Live PE GUID 8 + 普通嵌入 GUID 8 + 普通嵌入校验值 4 字节不同。未用 PDB 或完整 PE 摘要的路径相关差异判断系统功能。
- 真实成品两树 ISO 文件系统和 El Torito UEFI PE、USB FAT ESP PE，以及 El Torito/USB BIOS 固定偏移处的载荷，逐字节等于该树 Live 链接成品。此步骤为介质静态验证，不声称另行从 Live ISO/USB 启动。
- 原版双固件 make smoke 返回成功。OVMF 1280×800 GOP、SeaBIOS 1024×768 VBE 各有七张实际 QMP PNG（两 VT、目录等），通过冷启动/复位、页/堆、PCI、PS/2、PIT、线程、VirtIO 包自带合成盘读写后恢复原字节、TTY、串口及现有受控异常自检。烟测的临时设备不是真实盘；无 guest 应用从 SDK 执行。
