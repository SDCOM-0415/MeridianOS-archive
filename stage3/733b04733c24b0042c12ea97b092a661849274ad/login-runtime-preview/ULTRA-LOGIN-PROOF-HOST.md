# 部署登录：READY 后监督撤销边界（私有树、仅宿主）

2026-12-27 UTC，Linux x86_64 独立容器，rustc 1.85.1。没有使用来宾、加速器、实际硬盘、部署批准或认证输入。不是阶段验收。本轮精确输入和输出为临时 Git 树，不是主仓提交；后续合入须据实登记对应主仓提交和来宾证据。

- 输入树：`f0e66f31b03533d61c245682afe4648edb575fca`
- 输出树：`2e96413774ce4e7b9107994c538fce1827d77b6a`
- 补丁 SHA-256：`774bf5088428e77c99d484edc64e5a5c847d3bcea0a796564b96345b26ed5e11`。独立索引 `git read-tree` → `git apply --cached --check` → `git apply --cached` → `git write-tree` 与输出一致。`git diff --cached f0e66f31 --check` 通过。

## 编译

使用同一组既有五角色 ELF 的 SHA-256 和 native-clock.elf，分别编译两树的进程对象。配置对应独立部署登录档，不读取批准记录。首次实现的诊断打开档 Rust E0505（闭包持有观察值借用后又尝试移动），收窄为每个表达式内的局部借用，随后三档通过。首次准备宿主工具时缺临时目录参数、漏拷 SDK，补齐后执行以下测试。

```sh
rustc --edition=2021 -D warnings -C panic=abort -C no-vectorize-loops -C no-vectorize-slp \
  --target x86_64-unknown-uefi -C no-redzone=yes -C opt-level=s --crate-type=lib --emit=obj \
  --cfg os_installed_init --cfg os_native_context --cfg os_native_gate --cfg os_service_tasks \
  --cfg os_native_handles --cfg os_native_streams --cfg os_installed_authority \
  --cfg os_installed_login_files --cfg os_installed_login --cfg os_native_sessions \
  "${extra[@]}" src/kernel/process.rs -o process.obj
```

- 无额外选项：text=75416 data=18216 bss=1（两树相同）。旧、新对象 SHA-256 分别为 `37b79d4394b6e12df373f56668bb5c9004eed53ab39ddc9e4853bac59172e063`、`126f322bbaabe81f505164505ec344c5fbb3a571777b89e096f8fefa28dee2d8`。私有符号重命名，不能称整件逐字节相同；`objdump -s process.obj | tail -n+4` 两树均为 `6402429f055e55d07a88a8be7f000598a4efe18ba2e957795f49be5d6be8ab25`。
- 加 `--cfg os_installed_login_trace --cfg os_installed_login_trace_owner`：新对象 SHA-256 `e0f65511b29959acce36e63728b5f916f1d1c97e184e90ced771e546826f4658`。
- 再加 `--cfg os_installed_ready_trace --cfg os_installed_io_trace`：新对象 SHA-256 `f58e96d535d8edd8061bcc6790f43fc06e2d4700a4df1b21697f70853b7f6abf`。text 80722 → 80974，data=18632、bss=42 不变。

## 宿主对照

`bash host.sh base`、`bash host.sh revised`。在一次性副本附加模块内测试入口，Rust -Os 编译实际 process.rs、子进程账本、签发者、监督者，并链接 -O2 编译的实际 ipc.rs FIFO。进程映射、调度、挂载和受保护提供方用合成来源，不运行真实登录；接收失效用宿主链接包装器对一次正常 FIFO 读取返回失败。每例独立进程，初次 READY 后再次监督应零接收。正常、未就绪、停止、首失效保留、未开始时忽略、非法类别、多个条件同失效、工作进程脱离、撤销和新码 55–79 等 44 个输入 × 两树 × 开/关，176 次全部通过。四份宿主观察日志逐字相同（状态、已监控回调次数和顺序指纹、接收数），每份 SHA-256 `dc7235aa4b1e41e41c44c49ab0fb3a0ed2b32eb644c432e06914ff020304e328`。断言另核对原 43 → 新子类及原 42、39 先发优先。摘录：

```text
case=0 state=4 mounts=27 rx=0 calls=441 order=40074d41abee12a3
case=8 state=6 mounts=23 rx=0 calls=364 order=3b2eecdff3d283f8
case=12 state=6 mounts=24 rx=0 calls=387 order=db6eb97c98090c3c
case=79 state=6 mounts=27 rx=1 calls=452 order=8410f582033e17b6
```

0 为已消费后继续就绪，8 和 12 为挂载与设备工作进程脱离（新码 61、62），79 为未消费的首次收据失败。对于已宣布 READY 并进入采集的运行，首次收据必已消费；旧 43 不能归为再次收取失败。失效边界并非工作进程退出原因。未测试整机、输入、真实权限方、固件、Shell 或持久化，无截图，不勾路线图。
