# Meridian OS 3A-4：维护 TTY 的易失变量

- 验证日期：2026-12-23 UTC。干净的本地验收提交 `52ed103254964f0903edd8709cd213db9cbc48b9`，Git 树 `17e62c18ba94fab6b072ed51a4be2976d0fdfe04`，冻结父提交 `a5dff1cbc74260125929534f6410992246205769`。归档发布方按相同树核对主仓对象。
- x86-64 持久验证容器，QEMU 10.0.13 / Q35 / TCG，单 CPU、256 MiB、无网络，SeaBIOS VBE 1024×768 与 OVMF GOP 1280×800。固定脚本快照 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`；只借本地缓存并由原 Makefile 校验。宿主 C ASan/UBSan 使用真实 Shell/TTY，链接的 Rust 对象未加插桩，不运行 LSan。

## 命令和限制

- `env` 保留最前面的四项 `HOSTNAME`／`USER`／`LANG`／`TTY`、值与顺序，可再列出该 VT 的易失变量。`env NAME=value` 赋值、`env NAME` 查询、`env -u NAME` 删除。名字区分大小写，ASCII 字母/下划线开头、后续可有 ASCII 数字，最大 16 字节；每 VT 八项，保留值的 UTF-8 字节、空格和等号，最大 64 字节。内建值不可写；空值可存取。定义不留于命令历史，不能用作密钥或凭据存储。
- 默认 `echo` 和 `echo --` 输出字面文本，原 `echo on/off` 及盲打恢复行为不变。仅 `echo -v 文本` 单次输出 `$NAME`／`${NAME}` 的值，未定义为空，`$$` 输出字面 `$`。输出最多 256 字节，不含末尾 LF；格式错误或超长不会输出先前拼接的前缀。引号/反斜杠不参与任何解析，值不进行二次展开，输出不返回到命令解析器。旧 `edit` 会把行文本按原样留在自己的草稿而非运行任何 Shell 命令。
- 静态裁剪 `SHELL_TOOLS` 后 `env` 不显示、不执行，`echo -v` 明确报告不可用，普通/字面 echo 和回显开关保留。未改文件、重定向、用户身份或会话权限、任意程序执行、启动、持久化、用户 ABI 或里程碑完成状态。非 ASCII 输入编辑与字体退化仍沿用既有规则。
- 首轮字库检查发现错误提示中的 `引` 缺字，保留首轮候选源 SHA 和字库负例；重写提示后正式构建采用上面的最终源树。其他首轮故障若有详见 `failures/`。

## 复现

先准备等价干净源码树 SOURCE、解包目录 EVIDENCE 和固定 SHA 校验的 PINNED_CACHE。使用已配套的 clang/LLD、Rust、NASM、QEMU、OVMF、xorriso、dosfstools、mtools、Python 3.12/Pillow。不要并发启动 OVMF。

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

干净 `all check iso` 和原版 `make smoke` 两固件，以及裁剪的 `all check`；原版 smoke 内含既有可逆 Virtio 写后还原和预期 #UD 负控。双固件专项使用真正 El Torito Live 光盘，无任何写入/flush 到光盘或另附的一次性可写 Virtio 测试盘，启动介质与测试盘前后哈希一致。OVMF 私有变量文件不属于 OS 盘统计。QMP screendump 无损转为 PNG，验证真实 PS/2、COM1、三语帮助、不同 VT 状态和参数错误。未验证实体机、KVM 或 USB；不是整个 3A 或用户态 Shell 验收。
