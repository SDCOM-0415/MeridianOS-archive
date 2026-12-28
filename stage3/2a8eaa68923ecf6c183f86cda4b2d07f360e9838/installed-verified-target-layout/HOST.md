# S3-BOOT：严格接收后的目标布局输出（仅宿主子项）

2026-12-28，独立 Linux 6.18.64 x86_64 容器，Rust 1.85.1、Python 3.13.5、Git 2.47.3。无模拟器或硬件加速，无图形界面，不涉及截图。

- 主仓基线：`f74d1fe8c230642117aabee1e19fc9e230db6136`。候选树：`f6561d2cbe8f6df6f6e8d058b35705f4602c1858`（树，不是发布提交）。
- 验证对象仅为固定公开布局、显式参数过滤与输出语句。未提供或伪造独立部署核准、构建对照、部署计划、交接记录或封装 PE；未构建严格工具、未运行任何核验命令。未创建目标树、卷或镜像，未读设备、未启动来宾。不是硬盘启动、服务、登录或阶段验收。

## 重现及结果

在含上述基线 Git 对象的候选源码根目录，`CHECK` 指向存档的 `check_target.py`。测试文件不进主仓。

```sh
git diff --check f74d1fe8c230642117aabee1e19fc9e230db6136
python3 -u "$CHECK"
```

- 公开 MRDSYS 库和普通工具以 Rust 2021、`-D warnings` 编译链接；普通工具不执行。单独提取未改写的参数过滤段：普通与严格配置各 100 组，前者未裁剪，后者仅精确的四参数形式裁掉末项。测试中的 BYTES、SHA256 是无效占位字，不送进核验器。
- 单独编译实际纯投影函数与标准输出语句。A/B × 前台程序关闭/开启 × O0/O2，各组合 17 次一致。独立固定表逐字节对照：普通 A/B 559/575 B，前台程序 A/B 586/602 B。ROOT 19/20 行，B 另有前置 HOME 卷根。四次关闭管道读端均返回 BrokenPipe 错误。
- **仅测试端**按完整独立预期拒绝 4,644 次截断前缀（含两档优化重复）、多余行与 B 缺 HOME。输出不是安装指令；下游须等退出成功再检查所有行，不能边收边部署。命令发送失败可能留下前缀，不可使用。
- 原始纯布局检查通过，日志 SHA256 `37622a495aa69573df234cba3465465c3ba117570249aeb248defbc6937869bd`。加入真实闭管检查后的最终检查通过，独立干净检出重放补丁，候选树、检查结果与完整日志逐字节相同。两次最终日志 SHA256 均为 `550dd8a3eb0ea7b623c4a33a90ffae8441cfffef8bf661e6787c3afa43b31ca8`。补丁检查和新增文档锚点检查通过；环境无可选 rustfmt，未做格式化器检查。

## 核验顺序和失败路径（读源码，不是运行结论）

1. `install_bundle.rs` 仅在编译了 `mrd_pinned_programs` 且恰为 `verify-system BYTES SHA256 --target-layout` 时裁掉最后的选项；保留第 5 个参数拒绝多余输入。原参数分派、输入限制、核准计划编码、完整 PE 复核、早期镜像复核及 `system_package::check` 与基线逐字节一致。只有明确的 A 或带独立标识的 B 通过语法及编码检查；无未知布局回退。
2. `system_package.rs` 原文件整段不变。仍须先校验清单副本、固定构建与目录、文件、程序及可选前台程序，接收树不接纳新增的 home/root 目录。任何前置失败经原错误路径返回；摘要子进程的输出由原代码捕获，失败诊断写 stderr。只有最后带选项的 Verify 分支才调用投影并写 stdout；旧 Verify 分支保持安静，原封装输出不变。
3. 纯函数只收独立 HOME 布尔值；目录名、文件名和模式来自固定布局与固定扩展。先在内存组装全部行，再 write_all 和 flush。标准输出仅含格式版本、条数、卷角色、类型、模式、相对路径，不含输入内容、部署标识、摘要或授权数据。目标元数据为 0:0，B 不准回落到底层 home。

发布复核：主仓 `2a8eaa68923ecf6c183f86cda4b2d07f360e9838`。另一个干净检出独立复跑同一纯宿主测试，日志 SHA-256 与终轮一致。已用主仓公开的匹配工具链和固定缓存额外编译普通工具及严格工具，只链接不执行；未封装的 kernel.base 在基线和修订逐字节一致。另在同一目录前后 `make all check` 默认档均通过，EFI、BIOS raw、受控测试盘字节一致。**没有调用实际核验或输出真实计划。** 以下仅保留该次构建及宿主日志完整摘要：

```text
550dd8a3eb0ea7b623c4a33a90ffae8441cfffef8bf661e6787c3afa43b31ca8  .qa/host.log
090764fb16a4af07cc0f9fa35b9c4524b2303c8776313f97d8c0aa5b06cc37b4  .qa/build.log
972c0c8cfd86fe91c5263ea4cac719440ffe20e009ea29733077be880e60dcd4  .qa/old-build.log
263fb395a6d4bf51c04f95edf3ddfe2330cd19ac55b5cb20f7f857bef49e2a20  .qa/default-before.log
bf90a1cc5b0fdb26fa2b3d8ae70decbc40075c21dd423c6f5f101b0b41c7b004  .qa/default-fixed.log
e8f31eb38e7b8e33f9c5544505a1ff3f4c41d55f66cd79f100d2f41261e6f721  build/installed-root/kernel.base
07a1aaa8821d8549d550841f08f24e916fd2d123b5f82b92cdd5efa3e1448a19  esp/EFI/BOOT/BOOTX64.EFI
dcae5379b2632a81a39fe678188d0e66326e32c2e0c9e733b9c4bafcdd42c72f  meridian-bios.img
df8f6474387f89f86a7da508343c180804b8bb10525fed66e99aab4ccfc69597  virtio-test.img
```
