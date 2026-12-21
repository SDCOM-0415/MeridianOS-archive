# 推送后的镜像核对

- 日期：2026-12-21（北京时间）。
- GitHub 主仓：`582a6bceb224d54a93371854f4f48c099806f18c`；该提交的 push 事件下 `sync-to-cnb` 运行已完成，结论为 `success`。
- 从开发容器运行只读命令：`GIT_TERMINAL_PROMPT=0 git -c credential.helper= ls-remote --exit-code --refs https://cnb.cool/SDCOM/MeridianOS.git refs/heads/main`，退出状态 0：

      582a6bceb224d54a93371854f4f48c099806f18c    refs/heads/main

- 结论：CNB 与 GitHub 的 main 指向同一提交。未手动触发工作流、未直接推 CNB、未推标签或发版。真实认证或网络故障未人为制造，异常路径见本目录隔离测试日志。
