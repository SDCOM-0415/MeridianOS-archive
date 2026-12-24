# Live 资源双介质宿主预研 · 非产品格式

2026-12-24 UTC。主仓 `f93781b30445c609c0c19268be6288d7e54acfdb`，树 `31f5a6304759f9f12d8f9161d68bef14a589488a`。本次仅做宿主对照，没有改主仓或启动 QEMU。首轮试验的 PSF2 和 JSON 不是最终的 RSC v1，不作为固件接口或验收通过的依据。

本地 x86-64 Debian 13.7 容器，Clang/LLD 19.1.7、Rust 1.85.1、NASM 2.16.03、GNU C/C++ 14.2、Python 3.13.5、Make 4.4.1、xorriso 1.5.6、mtools 4.0.48、dosfstools 4.2。三组使用相同的路径规范化、UTC 固定时戳和 `VERSION=dev`，每组对照 268 个源码文件及模式、逐项检查固定工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。以下为实跑命令摘要，`tools/` 为外置夹具，不随证据分发。

```sh
export LC_ALL=C TZ=UTC SOURCE_DATE_EPOCH=1798050328 VERSION=dev
python3 -B tools/live_resources.py checkout resources/MERIDIAN
python3 -B tools/live_resources.py --verify checkout resources/MERIDIAN
cc -std=c17 -Wall -Wextra -Werror -DOS_SHELL_HOST_TEST=1 -DOS_EXT4_PROBE=1 -DOS_CIVIL_TIME=1 \
  -Icheckout -Icheckout/include tools/reference.c -o work/reference
work/reference > work/reference.data
python3 -B tools/data_checks.py
python3 -B tools/archive_build.py clean-control control
python3 -B tools/archive_build.py a resources
python3 -B tools/archive_build.py b resources
python3 -B tools/archive_build.py second-independent-root resources
python3 -B tools/review_media.py clean-control b second-independent-root
```

- 宿主字表与 `os_tr_language_v1` 对照 504 个字形共 129,024 像素、171 组共 513 条文本，表内所需 353 种非 ASCII 字符都存在。6 个普通文件共 56,693 B，包括版权及许可。92 个损坏、缺失、路径或来源偏差案例按预期拒绝。
- 首次试验 `a` 在封装前因 `ValueError: unexpected Makefile recipe` 安全中止，夹具误写 `esp.img` 而非 `root/esp.img`。首次订正时替换计数断言预期 3 实际 4，同样未写入。仅收窄外置脚手架两处锚点后重试。
- `clean-control`、`b`、`second-independent-root` 均通过 `make all check`（5 个宿主目标、23 项 Python 测试）、`make iso usb`、5 项 PE 一致性和 FAT16、FAT32 的 `fsck.fat -n`。两套资源试验 12 项结果逐字节相同，与对照相比只变更 ISO 和 USB 文件。ISO 20,264,960 → 20,328,448 B；USB 67,108,864 B，前 1 MiB 未变；Live PE 1,020,928 B，上限余量 10,752 B。
- 两套均从 ISO 可见目录、El Torito FAT16、USB FAT32 回读共 36 个文件。独立检查范围、目录、固件文件、簇链与 FAT 副本，内存副本共 52 项异常按预期拒绝。此时仅放置数据，PE 不消费外部资源，未验证固件交接、硬盘零写或运行时回退。
- 后续 RSC v1 初稿仅在本地以该父版本作编译与 `make -n` 预检。移到集成版时 Makefile 上下文变更，`git apply` 在旧位置 1031 拒绝，未部分套用；按当前上下文重新定位，保留时区及复现规则。最终验证另按对应产品提交记录，不把草稿列为验收。`raw-logs.sha256` 保留原始文本记录及失败日志摘要。

