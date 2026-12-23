# 恢复默认 BIOS Live ISO / USB：Shell 前端按体积编译

修复提交 18860acdd07e813e19f8ced82f04289f78873826；树 fb06983d858a759c2105e92b5d832698675b1250。基线 75835a342241259e4b1ad2df395b2b4b833a96b4（主仓 b9f27fc518b6d8744e0c50bd74876f08e95fe267 的同树）。UTC 见 build/verified-utc.log；固定工具见 build/tools.log。QEMU TCG，本地 Linux 容器；不使用真实磁盘。

## 归因与修复

默认基线普通 PE 489,984，Live PE 1,045,504，超过固定 BIOS 打包上限 1,031,680 字节；原始失败记录保留。全 C/C++ -Os 探索的 Live 933,888 字节，只用来定位。正式修复仅改六个 Shell 前端 C 对象为 -Os；普通 PE 472,064，Live PE 1,009,664，余 22,016 字节。普通 PE 的 raw .text 减 17,920，Live 的 raw .text 同样减 17,920；Live 的 raw .rdata 再减 17,920，等于其中嵌入的较小 ordinary PE。全量节及 payload 对象证据见 build/size-audit.log、build/payload-object.log。未改变 PE 的链接选项和入口/导出合同、默认组件、加载地址或 BIOS 上限；没有把 BSS/虚拟尺寸差计入限额节省。

## 复现

1. 精确基线按 Makefile 固定修订及逐文件摘要校验工具，用 make BUILD=build-baseline all check iso usb 重现默认布局拒绝。探索用相同 C 选项仅将 -O2 换成 -Os（trial-c-all-os.log 记录完整编译命令），不属于正式修复。
2. 精确修复树的干净 BUILD：make BUILD=build all check iso usb；另做 make BUILD=build-cut INSTALLER=0 all check iso usb。两种配置分别 make BUILD=... [INSTALLER=0] smoke。tools/size-audit.py TREE 核对两份 PE 的 raw 节、PE 入口、导出、嵌入 ordinary 及 Stage 2 原始字节，非 Shell 代码/重定位未变，且被优化对象外部 C 符号不变。tools/screens.py BUILD DEST 逐像素转换 stock QMP PPM。
3. tools/live.py EVIDENCE/guest bios BUILD default iso（也做 usb），installer-cut 对应 build-cut，两种固件均测。实际只读光盘/USB、COM1 与 PS/2、两个 VT、内存自测与维护命令。只读模式 QMP 写入和 flush 为零，介质哈希相同；stock 自带 VirtIO 往返会在其隔离回归盘写后恢复，并不归为 Live 零盘写。
4. 安装与升级使用同一修复树、默认模块、本地虚构版本 v80.0.0 和 v80.0.1，不是发布、不打 tag。两次 make BUILD=build-versioned VERSION=版本 all iso 各复制 ISO 为 v80.0.x.iso。tools/install-upgrade.py EVIDENCE/guest BUILD bios 或 uefi 会创建纯空白 128 MiB 合成盘，真实原版向导确认、安装、拔光盘冷启、写入 DATA 测试文本、新 ISO 启动升级、再次拔盘冷启。文件、分区边界与整个 DATA 的摘要不变；只有指定合成盘在明确向导提交中被写入。没有根卷执行、加载策略变更或主机盘操作。
5. 解包后 CONTENTS.sha256 可以复验。后续几何分支没有提前合入，未验证其实际新组合；真机和其他工具链也未验证。

## D-027 新父与实际结果

发布候选为 790541099b61dd978e5c2b355654b6ba3f683926 / 树 ecf3c201e32654ebab7b5a461a645a5f8e392411，精确父为 8ddb474fa8a2268c4f1d3a557a99a10f731a842d。维护者的 AGENTS、BUILD、README、compatibility、decisions、design、roadmap 七份文档逐字节未改；Makefile 与首轮修复相同。两份默认 PE 同尺寸同机器码，普通 PE 只差 8 个 CodeView PDB ID 字节，Live PE 只差 19 个字节（两处 PDB ID 与内嵌普通 PE 的校验和）。因此没有把它们当作完全相同的镜像，而在 D-027 树直接重建和复验。分别从真正的 ISO 主树、El Torito EFI FAT 映像、USB FAT 映像、BIOS El Torito 原始负载与 BIOS USB 原始负载提取，并逐字节核验该构建的 Live PE。

D-027 的 BIOS 和 OVMF 都完成默认 ISO/USB 与原版 stock，且各通过 SATA 合成盘的完整安装、拔光盘冷启、升级、拔光盘再冷启。两条安装线都用原版未插桩默认配置和虚构版本；QMP 证明 Live 光盘零写/flush，明确的向导提交只写独占合成目标盘。整个 DATA 哈希、分区表与文本 KEEP.TXT 内容保持不变。历史工作树的 INSTALLER=0 与默认各跑 ISO/USB 双固件；D-027 默认产品也再次分别验证。

首轮失败另存：基线 PE 超限；报表初版错误把合成 COFF 字符串符号当成 C ABI；第一版安装测试漏匹配 banner 的分隔符、第二版漏匹配磁盘前置编号；旧实验在 SeaBIOS 虚拟 VirtIO 完成安装后，固件报 No bootable device，保留 QMP 截图，未把该 VirtIO 冷启当成通过。最终直接在 D-027 用 Q35 SATA 重跑并通过。第一版介质提取将 2048 字节光盘启动头误当成 USB 的 512 字节头，已改为按生成文件的真实长度求偏移；不改产品或绕开限制。未试真机、其他工具链或新父的安装器裁剪复跑。
