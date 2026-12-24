审阅提交 [`10d60d5`](https://github.com/KSL-SERVER/MeridianOS/commit/10d60d52771015298dea7de2627ce9df0ce61db8) 与本地实测源码树 `79123b97cce764ee2516bda88d0dc3b409ae52ed` 完全相同。主仓 main 未改、未启动远程 CI、未发版。

# S3-BOOT 3A-3：宿主根资料暂存

2026-12-24 14:02–14:10 UTC。被测本地源提交 `1e3f6558074e9ab3c0fef9fd21587610417762ab`，tree `79123b97cce764ee2516bda88d0dc3b409ae52ed`，对照父提交 `bd69ee499b20e79c63980a36a9a59fbf9df46e11`。最终矩阵从同一索引树独立导出，不依赖未提交文件或已有缓存。

环境：Debian 13 x86-64 容器，非 root，nice 19、make -j1；GNU Make 4.4.1、coreutils 9.7、findutils 4.10.0、diffutils 3.10、GCC 14.2.0、Rust 1.85.1。仅宿主，无虚拟机加速、截图、介质、真盘或网络。未作固件启动验证。

## 复核入口

```sh
make -j1 VERSION=dev root-stage
make -j1 VERSION=dev root-layout
make -j1 VERSION=dev root-stage
make -j1 VERSION=v0.4.1 root-stage
make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 root-stage
```

按 BUILD.md 的三个 cmp 和 mrd-resource check 核对。dev 预览 1,229 B 与基线逐字节相同，摘要也是目录键。25 个目录仅规划；实际 root/ 子树只有 6 个目录（含 root/，0755）、3 个文件（合计 49,377 B）。构建者身份未变，0:0 只是计划；未生成 HOME、虚拟挂载点、程序或安装镜像。

```text
root-stage: build/root-stage/c3de8bc889353443e5ad5f9dd2d711958bce652a6d434979d53a4ed5a0985a3c
file	/etc/meridian/defaults.conf	0644	0	0	defaults	41	9c1217a510b4470bf879d1d2bc0105d23ebbbcd5076204ddb2e1c5c86cf9dbee
file	/usr/share/meridian/MERIDIAN.RSC	0444	0	0	tty	37978	01ca32cada38ebfa2ba9a3da49a354f34f5d58400a823b55df0da8454304d88c
file	/usr/share/meridian/LICENSE	0444	0	0	license	11358	c95bae1d1ce0235ecccd3560b772ec1efb97f348a79f0fbe0a634f0c2ccefe2c
```

## 结果与边界

- 9 个 make 正例（含干跑和独立预览）、47 个预期拒绝、4 个独立 RSC 检查、2 个同键并发写入者符合预期。干净目录含中文及空格，改变时区和 umask 后清单、路径、权限和数据仍一致。版本 48 字符可用，49 字符拒绝；等长改动默认文本后分键保留原树。RSC 原件通过，末字节变动、截断、追加均报 `invalid data`。
- 47 次均以非零返回：配置/版本/目标限制 11，输入链接/空缺 10，构建前缀链接或错型 4，夹具替换的绝对、点段、空段目标 5，同键异物 17。异物包括空目录、文件、内外链接、硬链接、FIFO、额外隐藏或换行名、缺项、内容、建议 UID 和权限差异；结果保留 inode、内容、模式及 mtime/ctime，未改旁侧哨兵。伪造的旧缓存、.d 文件和内部输出路径参数未被采用。
- 关键输出：`root-stage: linked output directory`、`root-stage: unsafe name`、`root-stage: existing tree differs, not replaced`。两次同键并发生成均成功，inotify 仅见一次目录键 IN_MOVED_TO；正常返回后无临时残留。仅在可信检出和受控本地目录验证，不证明断电恢复或防恶意并发替换。
- 额外对照首次失败：两个不同目录直接比较 `make -n VERSION=dev all check iso usb` 触发 AssertionError，仅第 234 行既有 PYTHONPATH 绝对检出前缀不同。两树依次置于相同路径再比，原始输出逐字节一致；`make -n VERSION=dev LIVE_RESOURCES=1 EXT4_RSC_CHECK=1 EXT4_DIR_DIAG=1 iso usb` 与 `make -n VERSION=dev live-resources` 同样一致。以上三项只核对命令计划，不算实际内核、介质或 ext4 测试。文档锚点、围栏、未改变勾选及 git diff --check 通过。

## 原始记录 SHA-256（不附全量输出）

```text
efe314a35a227d19c64f1893dc1d44ca09b1f58c9ade4a92a4e06fef33fb4e67  基线 PASS
2749607ea3287476d01d2a58eb510d8e40eda77cc7d36b71b2f940d8fef4d3db  初稿预览和重复生成 PASS
4e58e7172f8f82b2ef0a06b57086eee0ade2d220ab7f421f8215c8b8248d9fb4  中间稿分键和关闭语言拒绝 PASS
2bc558b8980e290f0e4bedebf00484026b814bf30b1b77dbe5a2260a28666b37  最终矩阵 PASS
b956809718c4cff4bf1535e5070d7a86b95013a4172ad57cee16146e6160d2f8  首次跨目录命令逐字比较 FAIL
89f8e52fdbfd67f77ba736670f69446daa0da967bad2bfa9373d7bd944c46461  同路径重测与文档命令 PASS
```

独立复核：从同一 Git 提交干净导出，`nice -n19 make -j1 VERSION=dev root-stage` 连续两次均得到同一清单键 `c3de8bc889353443e5ad5f9dd2d711958bce652a6d434979d53a4ed5a0985a3c`；核对四个输出文件的大小和模式，未生成 ISO 或 USB。原日志 SHA256 `eadee9602bd33af46f36572245ce0070b0c7dfd74ba84c42aefdfd360998fb5c`，通过。
