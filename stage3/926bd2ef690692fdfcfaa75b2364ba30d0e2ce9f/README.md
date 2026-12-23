# S3-CONFIG 易失设置：显式内核通知

源 8e63a45fe1d961208f7bdcfb8c9baec01aab7c97，GIT 树 54a8904b414226ca3dff2378c54b6316d4d4c7e8，父 1265be72eed73d25da971157b98130518147a52c。日期与工具在 build/tools.log；x86-64 持久执行机，QEMU TCG，无 KVM 或真机。工具固定缓存仍经 Make 验证；没有远程运行。

兼容配置表 V1 前缀，CONFIG_EVENTS 默认仅随两个现有设施同时编入，并可独立裁剪。默认没有订阅、启动/服务重载动作；一个信任服务上下文明确绑定其事件集合，独立工作线程可真实 park/wake 而不留持有配置模块引用。源只带就绪/作废状态，没有值、代次、回调或授权内容。重复成功可合并，确认必须使用所读的当前代次，非法提交保持已有快照，不唤醒。Stop 发布 CLOSED，旧源不会进入新绑定，重启已读取的代次无效。只有可信串行服务继续调用配置 API，未扩大至一般线程或用户态；没有持久设置、账户数据、Shell 写、设备写、根执行或任何新启动步骤。不是完整 S3-CONFIG/S3-EVENT。

复现：

1. 清洁检出精确源树，准备已经核验的 TOOLS_COMMIT 缓存并复制到 make -s BUILD=BUILD tools-dir 指示目录（仍由 Make 验哈希）。四个 BUILD 目录分别执行 make -j3 --jobserver-style=pipe BUILD=BUILD OPTIONS all check，和 make BUILD=BUILD OPTIONS smoke。OPTIONS：无、CONFIG_EVENTS=0、CONFIG_SNAPSHOT=0、EVENT_SETS=0。tools/screens.py 从 pinned smoke 真实 QMP 图重存无元数据 PNG。Stock smoke 仍执行原版 Virtio 写入/还原验证；专项 Live 不执行该写测试。
2. 在同树终端中执行 bash tools/host.sh EVIDENCE，实际链接 config/event_set/timer/module Rust 对象和 ASan/UBSan 静态用例。调度钩子模型覆盖锁上下文写失败、权限、满源表、异源种类、代次、无野生引用和 4096 槽回收。Real guest 下由内核调度真实 park，不是 host mock。 tools/regressions 中额外重跑既有 PTY 与 pipe-FD 事件宿主用例，启用新源种类。
3. 在另一同树干净 checkout 执行 bash tools/fixture-build.sh EVIDENCE PINNED_MAKE_CACHE。只有临时 main 注入外置向量和受信任服务泵，标准串行上下文调用真实模块，不将夹具变成 Shell 操作，不运行不相关的早期样本。按四个 BUILD variant 逐个执行 python3 -B tools/guest.py EVIDENCE/guest bios|uefi FIXTURE_BUILD live|bridge-cut|config-cut|event-cut。实际 QEMU 日志、COM1 与 PS/2 VT 检查、两个 framebuffer 图和 QMP blockstats，启动介质只读，合成 scratch 盘 SHA 不变，客体写入/flush 为零；到提示符后读数量也不增，不将固件外部保存变量算成 guest 实体盘 I/O。
4. 校验 CONTENTS.sha256 和 python3 -B tools/audit.py，聚合产物不含构建缓存、镜像、主仓夹具、不重复上传个人设置。

保留失败记录：首轮宿主夹具缺独立 clock_resolution stub；首轮裁剪夹具暴露 Config 专用 settings 在移除 Config 时未用（-Werror）。两者只改外置夹具。任何随后启动/验收失败见 failures/，未覆盖项不视为通过。
