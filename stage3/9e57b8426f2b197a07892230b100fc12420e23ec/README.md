# 3A-3：RAMFS 普通文件内核对象身份

2026-12-23 UTC，x86-64 容器、QEMU q35/TCG。候选 `a0db2146e5e196d3dee2d37a5792c2b4f0f28737`，树 `109f962965e25ec287b4709ebde0e2ea31a8da79`，官方父 `2eb0cd79bd4f871ad3b615df9cccca6e3b7264e0`，父树 `d753919e3c39c07e0492d37d0efdcf0eb0391d45`。工具脚本和宿主单测固定为已验证缓存的 `f3a1cfb25e45ccb2795ba2ca961be5f6f23e22da`。无推送、tag、Release 或远程 CI。

## 实现范围

RAMFS 普通文件具有 boot-local、非零、64 位的不复用身份，身份旁表与文件发布使用同一个现存 RAMFS 锁。它不是槽、地址、描述符、内容版本或凭据。原有原地工作流逐项核对：

| 实际路径 | 身份规则 |
|---|---|
| Shell touch/write 新建，VFS CREATE_ONLY/OVERWRITE/APPEND 新建 | 新身份 |
| Shell write/touch、VFS REPLACE_ONLY/OVERWRITE/APPEND 修改已有文件 | 同节点身份保留 |
| 现有 Shell cp：空缺目的或已存在目录下的空缺同名叶 | 新身份；已有目标冲突时仍拒绝，不覆盖 |
| Shell mv 文件/目录，VFS no-replace 改名 | 原节点（包括目录移动下的后代）身份不变 |
| VFS rename_replace | 源身份移至目标名称，旧目标永久退休 |
| 编辑已有文件 :wq / 新草稿 :wq / :q、取消或重开 TTY | 已有保持 / 新发布分配 / 不发布身份 |
| 普通或递归 rm | 对应身份全部退休，重建不复用 |
| 目录、根、草稿；初始化和 TTY / 模块重启 | 不给目录/草稿发身份；不重置同次启动的已有树和计数器 |
| 耗尽 | 最后合法值仅发一次，不回绕；新建文件拒绝，既有写入、移动和读取仍可用 |

新的 v1 可选尾 `ramfs_file_identity` 只供显式 RAMFS、可信串行内核查询规范绝对路径，路径端点不可访问保留命名空间。未找到、目录、路径和无效上下文有明确错误，清空有效输出。接口只查看当前 RAMFS，不经根或磁盘路由，不固定节点，之前取得的独立旧快照不带、不补身份；不同调用的快照与身份不能假定原子成对。无 cache/page cache、锁、用户 ABI、权限、落盘、执行或系统根变更，未完成 S3-CACHE/S3-VFS；不做 3B。

## 验证

- `host-final.log`：生产 RAMFS 对象的完整操作路径 1,080 条断言，包括全部创建/编辑/原地更新/改名/退休、同名、保留目录、错误清零、拒绝重入和 128 次复用；另 58 条耗尽测试，使用源码副本仅注入受锁计数器，不进入产品。ASan/UBSan 用于宿主 C 胶水，Rust 对象未进行 sanitizer 插桩。
- `complete-stock.log`：最终干净树的默认 `all check iso usb`；无 RAMFS 与无改名分别通过 `all check`，证据见 `complete-cut.log` 和 `complete-renamecut.log`。后者保留身份，前者无 RAMFS 和身份 provider。默认 Live PE 为 1,021,440 B，距原有 BIOS 上限 1,031,680 B 仍余 10,240 B；官方父同树 Live 为 1,018,880 B。未调高上限、未裁旧功能换通过。
- `stock-qemu`：正式默认无探针镜像，SeaBIOS/OVMF 官方冷启及 reset；官方 smoke 有原定 Virtio 写后复原，不是零写入证据。四组原版 Live（两固件×ISO/USB）另验 QMP 零写/零刷盘与介质/试验盘完整摘要一致。
- `guest-qemu`：同一源码用外置临时钩子，通过真实 VFS v1 表调用，检查不同文件 ID、替换写保原 ID、改名替换退旧目标、重新创建得到新 ID，旧快照字节仍是原内容。两个固件单独保全真实串口、QMP 实图与零写/刷盘、完整盘摘要；未把测试模式放入产品。
- 首轮宿主头文件错误暴露身份被绑定到 `RAMFS_RENAME`，另外真实默认 `make check` 的无配置宿主对象发现共享路径 helper 也错误依赖该开关。原始日志和补丁保留，修复后重新干净构建、裁剪及专测；不以中间树冒充验收。未验真机、KVM、SMP 或用户进程；脚本见 `reproduce.sh`。
