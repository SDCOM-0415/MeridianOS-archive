# 受控内建父子：仅在对端正常退出时关闭发送方向

2026-12-28（UTC+8）。基线 `9a0100d69afee11bae4cf81d4938e141d0754970`；对照的候选 Git 树 `7eb1b1a240125e07407db95cef37cd91fd572bb3`，正式提交见存放本报告的主仓完整 SHA 目录。隔离 Linux x86-64 容器，Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2.0 + UBSan、GNU Make 4.4.1、NASM 2.16.03。Make 校验固定存档工具 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 的 11 项摘要。

**结论：宿主构建及静态检查通过，不是用户程序运行或服务退出验收。** 此记录不含 QEMU、真机、加速器、真实硬盘、真实账户或截图。仅修改已显式启用的内建程序及其构建选项和文档；不改调度、进程/句柄回收、授权、角色、映像选择、系统调用或时限，不启用已安装系统的任何账户。

## 复现

在两个干净检出分别运行。Q 为本批测试文件绝对目录，O 为仓外空日志目录。[profiles.sh](profiles.sh) 使用 `make -j4 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 ... all check iso usb`；[verify.sh](verify.sh) 与 [plan.c](plan.c) 只检查构建物，不执行目标代码。

```bash
common=(PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 NATIVE_WAIT_DIAG=1)
ipc=("${common[@]}" NATIVE_HANDLES=1 NATIVE_WAIT_IPC=1)
# 分别在基线、候选检出执行以下三项，分别令 label=base 和 label=candidate
bash "$Q/profiles.sh" "$O" "$label-default"
bash "$Q/profiles.sh" "$O" "$label-noipc" "${common[@]}"
bash "$Q/profiles.sh" "$O" "$label-explicit" "${ipc[@]}"
# 在候选目录连续切换，不清除前一档
bash "$Q/profiles.sh" "$O" candidate-implicit "${ipc[@]}" NATIVE_WAIT_IPC_EXIT=1
bash "$Q/profiles.sh" "$O" candidate-revert "${ipc[@]}" NATIVE_WAIT_IPC_EXIT=0
bash "$Q/profiles.sh" "$O" candidate-reenable "${ipc[@]}" NATIVE_WAIT_IPC_EXIT=1
bash "$Q/verify.sh"
# 在另一份无旧产物的候选检出执行
bash "$Q/profiles.sh" "$O" clean-implicit "${ipc[@]}" NATIVE_WAIT_IPC_EXIT=1
bash "$Q/verify.sh"
for tag in default noipc explicit; do cmp "$O/base-$tag.sha" "$O/candidate-$tag.sha"; done
cmp "$O/base-explicit.sha" "$O/candidate-revert.sha"
cmp "$O/candidate-implicit.sha" "$O/candidate-reenable.sha"
cmp "$O/candidate-implicit.sha" "$O/clean-implicit.sha"
```

## 检查结果

- 10 次构建都通过 5 个宿主测试程序、23 个 Python 用例及介质生成。默认档的 EFI、BIOS raw、受控盘、Live EFI、ISO、USB 六件与基线逐字节相同。既有无通道 WAIT 档和有消息档分别再比较父/子 ELF 各八件，均一致；从新档切回原消息档又重新开启，以及另一目录从无旧产物开始构建新档，各八件摘要均与目标档匹配。
- 5 个无效 Make 组合与 1 个缺少消息档的 NASM 组合被明确拒绝。预期诊断包括 `NATIVE_WAIT_IPC_EXIT=1 requires NATIVE_WAIT_IPC=1`、`WAIT_IPC_EXIT needs WAIT_IPC`。没有其他异常失败。主仓文档相对链接、唯一锚点和 `git diff --check` 通过。
- 用实际 `os_early_elf_plan_v1` 检查原消息档与新档的两对内建 ELF，均为单页 RX。静态检查 D-028 调用字及 EFI、Live EFI 中的准确映像，原消息档父/子 621/494 B，新档 611/338 B；新子项只有原 EXIT 路径，没有 SEND 或 CLOSE 调用字。Live 1,029,120 B，原 BIOS 限额 1,031,680 B，余 2,560 B。未提高限额或裁减默认功能。

原消息档仍要真实传递 16 字节并阻塞 WAIT。新档要求**先阻塞 RECV**，由子项正常退出清理唤醒并检查 CLOSED、零值、64 B 接收区完全不变，只有父项显式 CLOSE。之后收取已可用的子项退出结果，WAIT 无额外唤醒。以本批构建和主仓 `docs/native-process.md` 的「对端退出诊断」联合判定：`recv-wakes=1` 不可省略。仅见子项退出或 CLOSED 不能证明阻塞，静态调用字亦不能证明实际执行。此档未覆盖普通账户与会话、服务注册或崩溃、已部署系统或双向服务通信。

新档八件 SHA-256：

```text
92d10fb053e2c875571d53260108bd0201238788fc17c9655c217d327ef18b08  build/esp/EFI/BOOT/BOOTX64.EFI
b6dee0e1dd6233b0a6ff8799d608296c01ae6232269875be12b11dfd57b3c78b  build/meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  build/virtio-test.img
57d7c3e2bf96716fda7b63bdf108534dfeceabd6e9c2f8714fb68f6c22316a7f  build/live/BOOTX64.EFI
5969a16395c4c0b5bb4a667e5e6081542e6cca2c886e7cc905c4536c3e683cf9  build/MeridianOS-x86_64.iso
4476993f596e9036d21acf7aee3253059e4bbb9ff147dc6f995b4131900a359f  build/MeridianOS-x86_64-usb.img
49b24d9b3a10fc1a0446a52e00b1760b25850626f6ebe50c5736893d1315eb9a  build/native-parent.elf
19af75002360a5afed9279c22e8bacbfa6ecd74f00c20c05e2507bc7a6e98664  build/native-child.elf
```

完整构建及静态检查日志仅留 SHA-256：

```text
7e66d4b0e010e4d1d6f72ca2e305efa7792b0445c0e6cae7f96038f57652bad7  base-default.log
dcd75faa77d94d58fad4b00b1c9f9f48e1d916e68a2479a835ffb9489d8057e0  base-explicit.log
e71074a6affada7d952db51946890687c7c703019ddaabdce8e8129f7a97f4ea  base-noipc.log
46111482d419fd478a030d93ec4e598c2144795087d6d02566dbb7d134caba4e  candidate-default.log
7445e19c90ec2d94a3b8a13f3630a5e5acee4b6581251db06551a4235d1d9f9f  candidate-explicit.log
0a4f1e44b22f132af728335ebc717c3b222eb62ebbdf7e5cacb77c8baf44901a  candidate-implicit.log
3969aa051da498b862709fc714419cad7ebb6811300f252a7baa74bdfa6b56fe  candidate-noipc.log
d7d060f3e3d4b8922357cc357ee774a34223e72d6fdd7012a5be80590e85d5b2  candidate-reenable.log
f240dbe1c8076aba1b509de6e1892f23328c474c5bc65da021fbb391efa6288d  candidate-revert.log
d6316a00da680dec2d111ea655be8deb8565f6a457730335656fe7944326f01b  clean-implicit.log
51706fe466c15d2daf55632daa64114f40cdabac11108d0f7423c04912a1f22c  static-clean.log
51706fe466c15d2daf55632daa64114f40cdabac11108d0f7423c04912a1f22c  static.log
```
