# 3A-1：普通互斥锁的单跳时间片权重继承

2026-12-24 UTC。实测本地候选 `4241201369223dea5afb7535eac7f36615a562d5`，树 `11b5b521c8f2fce00efd1b5340bad35df9a2a91b`，父 `c355b489535d051c5e58dc204ecbfe5825a48232`。后续合并树需要独立回归。未勾选 S3-SCHED 或 3A。

**实现范围。** 仅可信单核内核计算线程。基础 1/2/3 tick 的轮转、FIFO 交接和可修复锁不变；只在本轮基础时间片耗尽时，按仍直接等待该线程普通锁的最大基础权重延长，最多至第 3 tick。过期、取消、交接和解除最外层抢占保护都会影响后续判断。条件等待本身不参与，阻塞重获锁才参与。无跨锁链传递、协作服务抢占、实时保证、SMP 或通用故障恢复。没有真机、长时间压力或独立重建两次的可复现性结论。

## 核验

- Debian x86-64 临时容器；Clang/LLD 19.1.7、Rust 1.85.1、GCC 14.2、NASM 2.16.03、xorriso 1.5.6。固定 GitHub Raw 缓存 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da` 由 make tools 核验。干净构建、5 个宿主程序和 23 项 Python 测试通过；默认普通 PE 477,184 B，Live 1,019,904 B，低于原上限 11,776 B。相对代码与配置一致的 `8aa54415e500ab0ff1323cd4a5dbd5ec28e569ab` 默认构建，各增加 512 / 1,024 B。COFF 线程描述符 232 B，旧字段偏移不变。
- 宿主使用产品 C 调度器、Rust 时间片与同步层，替换 HAL、分配与上下文切换，不代替实际中断。128 组权重与期限交叉、两把锁降权、FIFO、条件通知/取消/超时后重锁、跨组第 126 个工作线程、八把锁和饱和时钟等 22,892 项断言通过。独立模型 163,840 次决策与 262,144 次状态迁移一致；普通锁与混持时返回或显式退出的四次预期停机均命中。原限时 join、修复锁及基础选择器对照通过。C 模型 ASan/UBSan，换栈夹具仅 UBSan；未声称 Rust 插桩或 LSan 通过。
- Q35 TCG，单 CPU，256 MiB，禁网，仅临时盘。SeaBIOS / OVMF 各 3 组，共 6/6。默认 smoke 含冷启/复位、两轮 sched、双 VT、受控扇区写读还原及预期异常；**不算零写**。默认只读 Live ISO 两组和外置专用调用方两组均检查 COM1、PS/2、VT1/VT2、启动及临时盘 QMP 零写零 flush、摘要不变。QMP 画面只在本地检查，不向本批新增截图或中间产物。未从 raw USB 启动。
- 专用调用方仅替换 main.c 目标，其余 77 个对象和干净构建逐字节相同。真实 PIT 验证：无等待者 1 tick、普通/高权重等待时 2/3、撤销/到期恢复 1、晚到高权重不插队、条件等待与强制重锁区分、同轮中等权重竞争者仍得 2 tick。两固件各回收 15 线程；SeaBIOS 检查 179 次，空闲页 64,375/64,375；OVMF 检查 178 次，空闲页 52,400/52,400。检查数包含等待轮次，两个固件均通过全部七例。没有将专用调用方写入默认系统。
- 文档：核对 README、AGENTS、roadmap、design、decisions、bringup 的相对路径与代码围栏，180 处文件路径通过；未检查远端 URL 与片段。README 无具体调度承诺需改。公开头文件只更新注释。

**保留失败。** 首次独立模型复用旧夹具时，重命名的 C main 缺少显式 return，被 -Werror 拒绝。仅修改外部夹具，复测通过。首轮专用镜像在新工作树重编，严格对象比较发现 47 项不同，其中 46 项只有 COFF 时间戳 4 字节不同；未启动此版。改用同一批干净构建输入，仅重编外部 main.c，严格复核通过。两者均未更改产品源码。

## 执行记录

```text
nice -n 19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 tools
nice -n 19 make --no-print-directory -j1 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check iso usb
nice -n 19 bash ../tests/host.sh final-host live check fatal lifecycle model edges chains
nice -n 19 bash ../tests/compare.sh compare-1
nice -n 19 bash ../tests/makeprobe2.sh probe-2
nice -n 19 python3 -B ../tests/guests.py pit1 bios:smoke uefi:smoke bios:ordinary uefi:ordinary bios:iso uefi:iso
```

末项在独占窗口内按上述构建参数调用 smoke-bios 与 smoke-uefi，外置用例从相同工具缓存读取启动接口。命令为实测记录，不代表本目录带有夹具。key.log 摘录关键结果，raw.tsv 只列原始文本摘要与所属检查的结论。
