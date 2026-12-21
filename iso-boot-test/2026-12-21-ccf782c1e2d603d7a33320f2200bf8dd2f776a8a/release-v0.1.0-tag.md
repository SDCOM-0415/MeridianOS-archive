# v0.1.0 发布跟进

2026-12-21（UTC+08:00）。维护者将 Release ISO 改为由 `v*` 标签的推送自动触发，目标提交 `f52925b31af76e8c06aa9e00482a0a5192930fb6` 只修改发行工作流触发条件与版本来源，ISO 源码和构建配方仍与本目录光盘验收一致。

实际尝试非强制推送 `git push --porcelain origin f52925b31af76e8c06aa9e00482a0a5192930fb6:refs/tags/v0.1.0`；容器 Git 没有 GitHub 写入凭据，返回 `could not read Username for 'https://github.com': terminal prompts disabled`。复核远端尚无 `v0.1.0`；`v0.0.1` 仍指向 `33943e86c1245ed522236647a75403a1f8de98ac`。没有手动触发工作流，也没有直接推 CNB。待具有写权限的客户端推送该标签后，再核对 GitHub 发布和 CNB 同步。
