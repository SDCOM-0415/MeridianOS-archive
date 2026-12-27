# 挂载／设备服务空接收：同轮复核

2026-12-27，主仓 `3bc0e089093a1531e489f83d4dd7bf1a9b815fc2`，父提交 `d87c5ebfb72cd9710aa0cd9f7684959d9dc00e3f`，实测树 `5a0f81eeab935d8a1fea4b506a2d155fe20b3913`。仅 `docs/installed-system.md` 与 `src/kernel/installed_child_io.rs`。原始 Rust 修订与[早前源码候选和宿主记录](../../a5ece7229277364488cd192d17f7727d487c9edb/installed-service-wait-recheck/HOST.md)中复核的实现逐字节一致。此轮不计入新的独立场景。

首次有限期空接收保留原停泊与 FIFO 顺序；VFS 当轮归还即复核原权限、代次、接收跨度和时限，已绑定但归还未确认则拒绝。本地预绑定空轮询仍可等待；对端发送只提示重查，未交付的消息不能让服务就绪；不修改期限或授权。

## 同一主仓树的复验

- 独立检出精确父提交和新源码，GCC+UBSan/mountd、Clang/deviced 各在 A/B 合成布局复跑。基线各 106/106，本修订各 488/488，按组无失败；复用相同的宿主模型和用例，不叠加早前矩阵。模型运行真实的 Registry、IPC 和 D-028 编解码；设备、存储、调度和权限是宿主夹具。不是读取真实来宾磁盘。
- 默认 `make -j2 VERSION=dev REPRODUCIBLE=1 SOURCE_DATE_EPOCH=1798050328 all check` 执行 5 个 C 宿主检查和 23 个 Python 检查。默认 EFI、BIOS、early、Virtio 四份构件与既有默认基线逐字节相同；不重复运行同一默认维护镜像。
- 单独启用既有安全启动与 IPC 运行框架、`INSTALLED_COMMAND_POLICY=0`，离线链接安装系统模板通过。没有实际凭据、独立部署授权或封签，未运行可验证该改动的来宾镜像；无法据此判断首次真实 READ 超时是否解决。真实根卷启动、普通登录和持久写入均未验收。

原始日志与构件 SHA-256：

```text
b4975c9661d04c60dae1f503672d0781f9a0598fb43d22146869e3dc45cec303  baseline-gcc-mountd
ec2e5c9b6b91254a3bed8c4095f2c107bef24f402a44c322760ed1a93b7e29b8  baseline-clang-deviced
5ca9fa2cd82ac9c1f41200058b8c053697b2fff9b04d57222f31435714614a71  revised-gcc-mountd
bcf6ee67772ae7481a758590344f2a8ce9f3efa0ede9fca53698bf13c0c450f5  revised-clang-deviced
fe5d33c750e3b74d11e312495d6fa57874f1f66e5a8e0de2fee049c0db55b636  default check log
4c3d196fc6e3a434a05790cc20df4197b42f147590cdabae8d16c57458ef0342  optional template link log
c9843f88f5bc8ac94da45fc46c2bf4de6f4c5474ef7ec809cc7293663a7686d5  unsealed installed template
```
