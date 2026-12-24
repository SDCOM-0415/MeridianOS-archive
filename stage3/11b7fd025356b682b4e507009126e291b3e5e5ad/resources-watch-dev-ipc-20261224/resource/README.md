# Live 只读字体与语言清单 v1 · S3-BOOT 增量记录

2026-12-24 UTC。本次源码 `18b274c76702fbe3c5c40600bf03028fdb478e1f`，树 `419f6f8fbf56c0f5065a5614f27ab98de711a3a9`，父 `0fc3efe09885b1d396bbf56c4249a87c7f5b4fa4`。启动时仍使用**从同一清单编译而来的内嵌表**；本次不是固件动态读取、外部资源回退或只读系统树验收。主仓默认关闭，未增大 BIOS 上限，未改固件交接或磁盘布局。对应 D-025，不关闭 S3-BOOT 或 3A。

## 环境与命令

本地 x86-64 Debian 13.7 容器，Clang / LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU C/C++ 14.2、Python 3.13.5、Make 4.4.1、xorriso 1.5.6、mtools 4.0.48、dosfstools 4.2。两次独立干净检出，分别核对 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 份工具缓存和验证程序 SHA-256。以下为实跑命令摘要；`validation/` 代表本次外置夹具，不在主仓，不随证据分发。

```sh
export TZ=UTC LC_ALL=C VERSION=dev SOURCE_DATE_EPOCH=1798050328
# 在各自干净目录运行，mode 先 1 后 0
nice -n 19 make -j1 REPRODUCIBLE=1 LIVE_RESOURCES="$mode" tools
nice -n 19 make -j1 REPRODUCIBLE=1 LIVE_RESOURCES="$mode" all check iso usb
nice -n 19 bash verify-media.sh build
bash validation/programs/extract.sh opt1 from-opt1 1
bash validation/programs/extract.sh old1 from-old1 0
python3 -B validation/programs/negative.py opt1
python3 -B validation/programs/options.py profiles1
ASAN_OPTIONS=detect_leaks=0:abort_on_error=1 UBSAN_OPTIONS=halt_on_error=1 \
  python3 -B validation/programs/render.py opt1 render1 validation/runs/from-opt1/fat32/MERIDIAN.RSC
bash validation/guest/validate.sh v1 'bios-iso uefi-iso bios-usb uefi-usb'
python3 -B validation/programs/compare.py
```

## 结果与限制

- 09:02:28–09:06:52：两套 `make check` 均通过 surface、boot-map、tty、console、shell 和 23 项 Python 测试；运行 `verify-media.sh` 各 5 项通过。默认 ISO、FAT16、FAT32 均无清单；启用后三处回读清单和许可文本均一致，且四份 FAT 文件系统 `fsck.fat -n` 成功。
- 普通 PE 均 476,672 B，逐字节相同。Live PE 均 1,018,880 B，距 1,031,680 B 上限 12,800 B；两模式仅相差 8 字节 RSDS 调试标识。相较父提交默认版，当前默认 Live PE 变化为 2 个 RSDS 各 8 B 及内嵌普通 PE 对应的 4 B cksum，普通及 Live 各自的 .text 均未变。ISO 由 20,260,864 增至 20,312,064 B；USB 保持 67,108,864 B。详见 `products.tsv`，不含产物。
- 37,978 B 清单含 504 个 16×16 字形及原许可、171 组英/简/繁文本。13 个正常输入通过；130 个错误输入按预期拒绝且无输出，包括损坏、截断、尾随、错配及重算校验后内容仍非本构建原表。cksum 只检出意外损坏，不鉴定来源。时区、裁剪、恢复默认分别为 174、145、171 组，均无所需宽字符缺失。非法配置、资源与程序配置不一致、损坏缓存均按预期拒绝；恢复缓存通过。
- 首轮宿主渲染在第一组像素比对通过后因 `LeakSanitizer does not work under ptrace` 退出 1。重跑只关闭泄漏检测，ASan + UBSan 通过，未验证泄漏。使用 USB 回读清单重新生成数据表，分别编译现有 locale、text、surface、pixel_codec 与内置表对照。513 条记录共 16,015 个 UTF-8 字节，504 字形图、宽字符换行、重绘、RGBX/BGRX 各 1×/2×；两条路径共检查 19,101,600 像素，一致。
- 09:11:42–09:12:47：仅启用版实跑 4 次冷启动，QEMU Q35 TCG，1 vCPU、256 MiB、禁用网络，SeaBIOS bios-256k 或 OVMF 4M 独立变量副本。只读 ISO（IDE CD）或 USB（xHCI）及仅供此测试的 2 MiB Virtio 文件盘；串行运行。9 次交互/次启动，COM1 与 PS/2 混合：`hostname → history → lang zh-CN → history → lang zh-TW → history → lang unsupported → lang en → hostname`。核验成功切换、无效命令提示、返回英语、RAMFS 及双 VT。空白测试盘的 `MODULE unavailable id=6 status=-7` 对应可选 FAT32 初始化不可用，随后 `TTY: virtual consoles ready count=2`，并非语言模块失败。
- 四次 QMP 实图分别与从介质回读清单独立建立的英文、简体、繁体历史标题和用法提示模型核对，每次 20,880 像素，合计 83,520。启动介质与测试盘两次采样均 0 写、0 flush，运行前后摘要未变。`guests.tsv` 保留四次截图摘要；每固件两种介质截图字节相同，整批截图额度已在总验收中使用，本补充仅存文本。关机由宿主测试夹具终止，不是关机测试。本次没有重新启动该提交的默认版，父提交启动记录不替代该证据。
- `raw-logs.sha256` 只记录原始日志与报告摘要，含首轮失败；`SHA256SUMS` 校验本目录精简记录。未发布任何镜像、缓存、原始帧、构建产物或验证压缩包。

