### 受保护终端：宿主组件与独占租约

2026-12-26 UTC，Linux x86-64 容器，rustc 1.85.1、GCC 14、Clang 19.1.7。独立复验基于主仓 4f962fad0e1fb45389f66591985109b15aaf685e 加本批受保护终端 5 文件（树 68d608628ecdbb2ec5304b8e33cba4cb27f52632）。未执行来宾或采集真实按键；本项无画面。

- `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 PROCESS_TASKS=1 NATIVE_CONTEXT=1 NATIVE_GATE=1 SERVICE_TASKS=1 EXT4_PROBE=1 NATIVE_SESSIONS=1 NATIVE_HANDLES=1 NATIVE_STREAMS=1 PTY_PAIRS=1 PROTECTED_CONSOLE=1 build/installed-root/boot/{main,protected-console}.obj`：通过，独立终端对象 text/data/bss = 8,382/1,220/1 B，SHA256 `d9b8c1ffdac58e0fab09f9fe764e3fed068ecc0929220ce3be4bb08899e5d732`。无前置配置、取值 2、yes 均拒绝。
- `bash host/run.sh build out`：用当次生成的五个 ELF 摘要编译真实 protected_console、tty_input、pty，分别配 C 夹具 GCC -O2 ASan+UBSan 与 Clang -Oz。两套均通过 absent、novault、late、root、home 共 10 档。前三档不取得设备。每个有效布局各扰动完整租约 240 个字节位置，覆盖重复提交、超时、撤销、设备/挂载更代、首任务离线、隔离切换、独立 PTY 不串流、满队列重试。设备、调度、核验方和会话账本均为宿主模型。无真实登录授权，也不证明持久化。
- 关键段（两套、两布局计数相同）：`holds/released=9 conflicts=240 arms=160 attempts=144 deposits=141 discards=143 edits=16365 purge=590 checks=166 sessions=135 in=903 out=1159 backpressure=2 callbacks_refused=14`；`CONSOLE_HOST_PASS`。
- 初次 LeakSanitizer 不支持当前 ptrace 环境，停用泄漏检查保留 ASan/UBSan。次轮 GCC 通过，Clang 指出夹具初始化中两次 serial 自增未定序；改为分开推进序号，第三轮通过。收紧无核验方不可独占后第四轮全部重过。上述失败不能计作通过。

全量日志 SHA256（仅留摘要）：

```text
b5be01c342081c3713089e29e1da7a1ded007a285d468ca534e2fc8871ea0b5b  host01 LSan 环境不支持
c0851a0906c620ab803a75af4fa949aeed6f33774668682586a332456539948d  host02 夹具编译失败
364fc630a5d1110f13e539c65404ae56eab407d2c3574987ea016daab9926189  host03 初版通过
c24e8ab93868b96857c84915762fbb9d196dacb0aa81ea7363b6b07b0b8fa3df  host04 收紧后通过
56f8fa6174abed244d4f32e79746448221aa1336c8cb14a62efe393968241957  build1 初版组件通过
325b937e4562de93c4095cabe89b924f405689ba48cb89167a94d656c46310ff  build2 部署对象与配置检查通过
6463306f79d7fd1023778c6238fba157b527b0a5fca1403ca965040f24d102d1  build3 收紧后部署对象通过
```
