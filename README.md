# MeridianOS-archive

Meridian OS 验收证据存档仓库，不影响主仓（GitHub SDCOM-0415/MeridianOS，CNB SDCOM/MeridianOS 镜像）。

## 存什么

- [构建工具](scripts/README.md)（`scripts/`）和配套单元测试（`tests/`）。主仓通过 GitHub raw 按完整提交 SHA 取用，并逐文件校验 SHA-256。

- 构建镜像、串口日志、QEMU 截图等验收证据（按阶段/提交 SHA 组织，如 `stage2/<sha>/`），镜像和截图均使用普通 Git 对象。
- 压力测试脚本（`stress/`，只存本仓库，不进主仓；阶段关闭验收时取用运行）

## 不存什么

- Token、私钥、真实磁盘数据或其他敏感内容
- 主仓的内核/引导器源码（在主仓维护）

主仓路线图 `docs/roadmap.md` 跨阶段验收制度第 6 项引用本仓库。
