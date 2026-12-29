# 2026-12-29 · PCIe 宿主缺陷复现（修复前）

主仓：`83bb487b741d4a36c2ca4432c604448e6290985e`。Debian 13 x86-64 隔离容器，GCC 14.2.0 -O2 + UBSan、Clang 19.1.7 -Oz；宿主合成寄存器，未启用虚拟机或硬件加速；无图形界面。

命令：`sh run.sh /path/to/baseline before`（配套 `pcie_guard.c` 与脚本同目录）。

两种编译器均复现三个错误结果。脚本的 before 模式断言的是**旧缺陷可复现**，返回成功不等于旧代码验收通过。两种固件的表和寄存器均为测试输入，不是 VMware 运行记录。

```text
root(v2,type4)=0/32 nonroot(v4,type0)=1 Q35_0xf0000000_admitted=1
BASELINE known defects reproduced: 3 setups (expected failures)
```

1. 版本 2、类型 4 的 32 个 VMware 根端口全被拒绝。
2. 用于区分字段的合成版本 4、类型 0 被误接纳。
3. 256 MiB 的 Q35 窗口误接纳基址 0xf0000000。

原始翻译单元 8 档 COFF 编译通过，不能排除以上逻辑错误。原始日志 SHA-256：`9d440306c09092ae62a6368ba850ba295ec8901bde163deba79e4de38593cf0a`。
