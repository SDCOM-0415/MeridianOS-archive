# 3A-3：离线 ROOT 接收器宿主就绪检查

2026-12-28（UTC+8），Linux x86-64 普通容器，主仓 `af1209dfeb204e9812fccb5f91cbe6538757dc1e`。仅只读检查进程状态和固定文件元数据，不运行制备、远程构建、虚拟机或真机，无截图。

**结果：接收器所需的五个固定文件，元数据合格 0/5。** 调用者的非特权条件通过；这不证明工作目录已就绪。未查阅、取得或推定任何部署计划或凭据，未生成、发布、启动或挂载系统根卷。

## 复现

```sh
python3 -I -B - <<'PY'
import hashlib, os, stat, sys
rows = []
p = dict(s.split(":", 1) for s in open("/proc/self/status") if ":" in s)
ids = [p[k].split() for k in ("Uid", "Gid")]
plain = all(len(a) == 4 and len(set(a)) == 1 and int(a[0]) != 0 for a in ids)
plain &= all(int(p[k], 16) == 0 for k in ("CapInh", "CapPrm", "CapEff", "CapAmb"))
rows.append("non-root IDs and capability check: " + ("OK" if plain else "NO"))
count = 0
for path in ("/usr/bin/sha256sum", "/usr/sbin/mke2fs", "/usr/sbin/debugfs",
             "/usr/sbin/e2fsck", "/etc/mke2fs.conf"):
    try:
        m = os.lstat(path)
        ok = stat.S_ISREG(m.st_mode) and m.st_uid == 0 and (m.st_mode & 0o6022) == 0
        result = "OK" if ok else ("not root-owned" if m.st_uid else "wrong type or permissions")
        count += int(ok)
    except OSError as e:
        result = type(e).__name__
    rows.append(path + ": " + result)
rows.append("trusted metadata: %d/5" % count)
data = ("\n".join(rows) + "\n").encode("ascii")
sys.stdout.buffer.write(data)
print(hashlib.sha256(data).hexdigest(), file=sys.stderr)
PY
```

标准输出要点：进程检查 `OK`；`/usr/bin/sha256sum` 的所有者不是 root，以上其余四项均为 `FileNotFoundError`；`trusted metadata: 0/5`。标准输出全量 SHA-256（另写至标准错误）：`e47e0cb3bd9a79b61ff7dfb865f6c6f1424839bcbc9b3805fb73c2104a5adaf2`。脚本正常退出只表示检查已运行。

## 继续条件

1. 可信 Linux 系统安装：五项均为 root 所有的普通文件，无 set-ID，组和其他用户不可写。另核对工具可执行、系统库及配置可信，mke2fs 支持 `-d -` 读取 ustar。须用非特权调用者本人独占的 0700 本地工作目录，属主和组匹配，支持硬链接与目录同步。见 `src/resources/root_image.rs:59–70,104–129`。普通构建能算摘要，不表示严格工具合格。
2. 严格接收还须另有独立审定的计划、封装 PE 完整凭据和配套接收树；不能从候选件推导。现有 `.github/workflows/build.yml` 仅手动做常规构建、测试和双固件冒烟，不是上述检查。
3. 依 `docs/installed-system.md` 严格复核、制备、回读和发布均成功且无暂存遗留，才可接收离线镜像；真正切根、服务就绪和普通登录仍须分别验收。此前无需独立计划的普通构建、参数拒绝检查及惰性样本只能按各自范围记录。
