# Meridian OS v0.1.0 发布核验

- 日期：2026-12-21。
- 主仓提交：`f52925b31af76e8c06aa9e00482a0a5192930fb6`；`v0.1.0` 直接指向该提交。
- [Release ISO 运行 50728695440](https://github.com/SDCOM-0415/MeridianOS/actions/runs/50728695440)：由维护者推送标签触发（事件 `push`），首轮成功，无需手动触发。
- GitHub Actions 构建、单元测试及 UEFI / Legacy BIOS 的磁盘启动 smoke 通过；随后完成 ISO 打包。GitHub Release 于 12:35:33（UTC+8）公开发布；CNB 标签同步、Release 创建和附件上传步骤均通过，镜像作业于 12:36:03（UTC+8）完成。CNB 结果来自工作流，未独立下载验证。
- [GitHub v0.1.0 Release](https://github.com/SDCOM-0415/MeridianOS/releases/tag/v0.1.0)：`MeridianOS-v0.1.0-x86_64.iso`，18,307,072 字节；GitHub 附件元数据 SHA-256：`9b24e3a1ff1ac9c48d60733ab7abb3a45e3b0c31ead2f220c4fd1893668784e0`。另有 `SHA256SUMS` 附件。
- `v0.0.1` 标签仍指向 `33943e86c1245ed522236647a75403a1f8de98ac`，本次没有改动旧标签或旧发布。

## 验证边界

本目录已有容器中的实际 ISO 光盘启动证据（QEMU / TCG、SeaBIOS 和 OVMF 均到 TTY / Shell，含截图和串口日志）。该本地 ISO 与 GitHub Actions 生成的正式发布附件的 SHA-256 不同；不要用本地镜像的校验值验证正式附件，也不要把本地光盘启动结果或发布工作流的磁盘 smoke 当成正式附件的独立光盘启动测试。未验证 VMware、真机或 USB 启动。此前标签推送失败的记录保留作历史，本页是后续成功发布的结果。

核验使用 GitHub REST GET：`git/ref/tags/v0.1.0`、`git/ref/tags/v0.0.1`、`actions/runs/50728695440`、`actions/runs/50728695440/jobs`、`releases/tags/v0.1.0`（均相对于主仓 API 路径）。
