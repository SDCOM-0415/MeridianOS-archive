# 正式登录来源的公开源码复核

2026-12-28。审读主仓 `ab71a8bf175e3ee402960b7749854b0ace9d9b87` 的公开源码；由 `d1a15540742e05c892cf4f6365a47092ad6953e1` 将顺序和缺口补入 [已安装系统主题文档](https://github.com/KSL-SERVER/MeridianOS/blob/d1a15540742e05c892cf4f6365a47092ad6953e1/docs/installed-system.md#正式登录的可信来源与验收顺序)。只改文档。主仓干净重放、`git diff --cached --check`、章节次序、原围栏与新增相对链接全部通过。没有构建/运行新代码、QEMU、实盘、驱动访问、批准材料、口令、账户激活或会话实例。

- 源级逐个核对控制台、受保护记录及登录相关的 11 个接口引用均是定义，没有公开部署入口的消费方调用。泛型适配器只提供离线方法，不提供已有真实签发实例。
- 读盘预检和调度发布是不同门槛。须先有可信控制台保管、启动认证和会话签发来源，再发布根视图；受保护文件的首次复核在五角色核对后、首任务尝试前，永久控制台不持短时保护。不得把 READY 或成功绑定当成一次已发布的普通会话。
- 现有无日志小盘的 ROOT/HOME 不是离线记录事务的日志卷，也不是已初始化且有受保护创建号的有效 HOME；不允许在已有卷上改属性或降格检查以凑验收。读到锁定记录并不代表账户已启用。当前部署目录的随机服务与原生 logind 缺实际受信分配，不能借维护档或无关消息替代。
- 源码复核涉及 `src/boot/installed/main.c`、`src/kernel/{protected_console,installed_authority,installed_providers,installed_login_files,installed_session,ext4_login}.rs`、`src/user/logind/native.rs` 和主题文档。只比较公开源码内容，不使用消费方输出当作授权。此前宿主诊断和来宾维护启动都不验证正式交付；3A 的路线图条目未变。
