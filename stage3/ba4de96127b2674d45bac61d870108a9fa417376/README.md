# Meridian OS 3A-4：维护 TTY 的 echo

- 日期：2026-12-23 UTC；从冻结的本地基线 `f832efda9330dbb9d6f7e2544a705ef34c9d4f1c` 开始；主仓基线由集成方按相同树核对。
- 本地验收源 `42332001ffdf2c45010b22cba05bf7b27d444b49`，Git 树 `02dcf12ba6179708f29b1ce64ffb231ea42ee40a`。归档时以最终主仓提交 SHA 命名；独立的提交对象可以沿用相同源码树。
- x86-64 持久验证环境，QEMU 10.0.13 / Q35 / TCG、单核、256 MiB、无网络；SeaBIOS VBE 1024×768、OVMF GOP 1280×800。Live 由真正的 El Torito ISO 启动，挂只读光盘和可写、一次性的 Virtio 数据盘；裁剪配置为正常 BIOS/UEFI 启动介质。固件哈希和工具版本见 `build/tools.log`，源文件及镜像哈希见 `build/*.sha256`。
- 固定工具：仅使用完整 SHA `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的现有缓存，适用的每个脚本仍由 Makefile 校验。无新脚本进入主仓；不包含工具缓存或中间镜像。

## 复现

在全新、无 `build` 的等价源码检出中，设置本机编译器、QEMU 及对应的 `OVMF_CODE` / `OVMF_VARS`。提供一个已按 Makefile 校验且对应上述完整 SHA 的本地固定工具缓存；在路径中将 SOURCE、EVIDENCE、PINNED_CACHE 替换为对应目录。以 Bash 运行；Python 3.12 和 Pillow 用于截图和证据。

```sh
cd SOURCE
bash EVIDENCE/tools/build.sh EVIDENCE PINNED_CACHE
python3 -B EVIDENCE/tools/glyphs.py > EVIDENCE/host/glyphs.log
bash EVIDENCE/tools/host.sh build EVIDENCE/host > EVIDENCE/host/run.log 2>&1
bash EVIDENCE/tools/run-guests.sh EVIDENCE build
cd EVIDENCE
python3 -B tools/audit.py
sha256sum -c CONTENTS.sha256
```

上面构建脚本执行 `make all check iso` 和原版串行 `make smoke`，另用 `SHELL_TOOLS=0 SHELL_RAMFS=0 SHELL_FAT32=0 SHELL_LOCALE=0 INSTALLER=0` 运行 `all check`；裁剪缺失可选模块时按 Makefile 省略完整 Shell 测试，另外做真实双固件交互。宿主 echo 夹具复用固定测试的服务替身，真实 C Shell/TTY 经过 ASan/UBSan，链接已构建的未加插桩的 Rust 对象，LSan 未执行。

## 结果和边界

- 两条 Live 路径均验证空行、保留空格／字面引号和符号、`--` 消歧、UTF-8 传输／拒绝、127 字节行限、三语帮助、两 VT 独立的回显设置及准确恢复画面、相邻 `tty`、`whoami`、`raw`。两条裁剪启动均仍可通过 COM1/PS/2 使用 echo 和盲打恢复。
- `guest/*-proof.json` 包含每次运行的断言及真实 QMP 读、写和 flush 计数（写 0、flush 0）和运行前后镜像 SHA。UEFI 私有 OVMF 变量文件不属于 OS 盘统计。原版 `make smoke` 明确另外做可逆 Virtio 写/读/比对/恢复及预定 #UD 负例，不把它列入 Live 零写盘。
- 所有图片为 QMP 的原始像素无损转 PNG；`*-vt1-blind.png` 到 `*-vt1-restored.png` 逐字节相同，`*-vt2-keyboard.png` 与之不同。中文只依赖现有字库。UTF-8 回显/历史限制：COM1 提交后的输出字节不变；输入编辑按字节显示 `?`，不记录非 ASCII 历史，屏幕不支持的字形退化。未变更默认启动、TTY 行编辑、进程、执行、持久数据、重定向、变量展开、用户态 ABI；不是 POSIX echo 或用户态 Shell。未做 KVM、真实硬件、USB 介质或 Phase 3A 验收。
- `failures/` 保存初版功能通过但中文帮助有缺字的源记录、测试日志与独立字库检查；最终仅替换缺字文案并保存两个字库可用的本地化画面。首轮裁剪 OVMF 20 秒内未见串口启动提示：保留原始超时、空串口、QMP 和当时画面；正式探针仅将启动等待提高至 90 秒（不放宽命令断言）。另保留归档打包脚本首次正则引号错误，已修正，未影响源码或 QEMU 运行。
