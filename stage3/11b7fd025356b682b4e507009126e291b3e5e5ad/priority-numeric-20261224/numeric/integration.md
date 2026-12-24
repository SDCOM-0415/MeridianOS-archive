# 数字分组的实际整合验证

2026-12-24 UTC，测试本地 `725c1861daccab3ec3c3db975dff66e5b26729c6` / 树 `6c26baad46c1f76e4ba02e341d5855036c89e707`，父 `7f893bc`。独立候选 f80fce7 的四次 ISO/USB 实测见 README，此处不重复声称 USB 在整合树起机。

Debian 13.7 x86-64、工具 f3a1cfb，干净 `make tools` 后 `make -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 TIME_ZONES=1 all check iso usb` 通过，Live 1,027,584 B、余 4,096。编译日志原始 SHA256 `13251f9998a423ebd01a3bcc7298749afb075234d46df7e34c3cf8dbe7b6bd84`。

11:26:30–11:27:08 UTC 在全局独占窗口运行 SeaBIOS、OVMF 两个只读 ISO，`python3 -B numeric-live.py <记录目录> <bios|uefi> <build> enabled iso`。显式设置只影响对应 VT 的 `free local`，旧 `free` 不变；无效设置回退，双路 TTY/语言实证。两盘零写、零 flush，7 个构建物前后摘要相同。记录只含必要文本，图片不另发布。
