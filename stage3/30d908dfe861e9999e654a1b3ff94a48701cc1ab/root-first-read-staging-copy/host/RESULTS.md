# 根卷首读：只读 Virtio 负载拷贝 A/B（仅宿主）

2027-01-01；Debian 13 x86_64 隔离容器，Clang 19.1.7、GCC 14.2.0 + UBSan（边界与功能测试）、Rust 1.85.1。无虚拟机或加速。主仓基线 `b394545fab09739b6eed1ba32d4e9c9535233c8f`；本轮只替换 `src/arch/x86_64/virtio_blk.c`。以该文件的 SHA-256 为比对依据：

- 原版 `928f2e9a1d5b513f8ba541cdd3d105d1c8f112e41a6405450523ecbd61e506d3`。
- 候选 `dfdd47d46c6e7e1c08dbfa1d50c332f93a79cc7ffc05406affae21319c5ea4de`；统一差异文件（diff -u，a/、b/ 路径）`fe0c88baf8d383b3fb50a7f42fe970682e17b0ddb7d66ae2aea5b0480a9d2c08`。

## 范围和结论

只在 OS_INSTALLED_SELECTION && OS_INSTALLED_FIRST 里把私有暂存区与 DMA 负载间的整扇区拷贝改为固定 8 B 的内置拷贝，未修改公共 memcpy、编译标志、AHCI、权限、队列、读盘次数或期限。两块内存不重叠；不支持重叠并非新增限制。首次 map 前保留原读回模式；只有合法完成且 unmap 成功才回拷；无强转对齐或扩大访问。未将临时数据区、清单、测试时钟或凭据接入生产路径。

- 使用 [既有归档](https://github.com/SDCOM-0415/MeridianOS-archive/tree/1c48d24ce288a30e2ad3ec561826e296c8a685d2/stage3/b394545fab09739b6eed1ba32d4e9c9535233c8f/root-first-read-file-backed) 的原样 qa 脚本和同哈希 A/B 合成 GPT/ext4 普通文件。原版与候选各跑 Clang、GCC 两轮，每轮 49/49，四份输出逐字节相同，`PASS total=49 writes=0 flushes=0`。A/B 绑定、READ、SEND、RECV 各自仍 95/170 次通知，每阶段 1513/2532 扇区，GPT 55/100 次。模拟 READ 99 拍 + SEND 1 拍仍拒绝入队；RECV 故障可见已入队未收到；无签发方仍在 READ 前拒绝。
- 独立 C 边界：每编译器 4160 组（0..64 扇区 × 源/目标各 0..7 偏移，哨兵与源不变），另 256 组（1..64 扇区、只读源、两端不可访问保护页，源和目标分别贴左右边界）通过。0 扇区只测试辅助函数，驱动拒绝 0。
- 独立 DMA 夹具以已校验的 qa/drive.c 为底，使用真实 request 和内存模拟的 PCI/队列/假时钟。首次编译夹具 DRIVER 宏误撞同名枚举（expected identifier），改为 QA_STORAGE_SOURCE 后，原版/候选 × 两个编译器每轮 581/581：64 合法长度，512 个注入故障（map、unmap、过短、过长、状态、id、索引、失联）及 5 个边界。失败不回拷，第二次请求不重提，预填和尾部检查通过；每个样本都拒绝写及 flush。
- Clang -O2 实际 x86-64 COFF 的 request 中，基线先后两处 memcpy 调用（trace 版偏移 1925、1ba5）对应运行库按字节展开八次；候选两个循环分别在 dma_map 前及 dma_unmap 成功后做整数载入、写回，步长均 8（192d、1bae）。FIRST 开启时 .text 跟踪关 0x760b→0x762b、跟踪开 0x76bb→0x76eb。普通、Live、无 FIRST 和运行库对象的 `objdump -dr | sed '1,3d'` 分别与基线逐字节相同；不是含调试信息的完整对象相同。
- 内存微测（仅 Clang，x86-64 Linux，调用原运行库副本及 noinline 新例程，汇编核实均有 call）：同一对缓存内缓冲区，源偏移 1、目标偏移 7，预热、逐轮交替先后，各 15 轮，每轮 4 MiB 的线程 CPU 时间中位数（ns），按每次 1/8/32/64 扇区依次为 1402130→263973、1839076→282778、1838586→267901、1493200→278159。**没有计入设备、队列、清单或调度耗时**，不能推断来宾提速、原超时原因、真实 mountd 首读、服务或登录通过。无图形界面，无截图。

## 复现

在独立临时目录准备 repo/（基线副本和与上面归档相同的生成头、native 构建）、original.c、candidate.c（按上述散列），新建 logs/ 和 artifacts/。qa/ 的 build.sh、check.sh、drive.c、fixture.py、probe.c 通过上述完整存档提交的 raw HTTPS 地址逐个获取并核对原报告 SHA-256；data/{A,B} 使用同版合成夹具，不需要真实介质。以下操作**只用于临时副本**：

```bash
d=$PWD
bash obj.sh
bash extra.sh
for v in original candidate; do
  cp "$d/$v.c" "$d/repo/src/arch/x86_64/virtio_blk.c"
  for cc in clang gcc; do
    (cd "$d/repo" && CC="$cc" bash "$d/qa/build.sh" && bash "$d/qa/check.sh" "$cc")
  done
done
bash standalone/run.sh
bash standalone/dma.sh
```

## 全量日志 SHA-256（不收录原始日志）

以下各行前缀为日志摘要，多个相同输出合并列示：

```text
02b395742a24c4e38dc101b1c810900fc5c3314b4ac594d0279fd67bc9c839eb  既有 qa、A/B 和 native 输入核对
3bc085ec9c741ce7107da5a059244653f64b8fc7cd694afc700f02dfb1c355f6  两版本 objects
f43550ca2a8e34b213093a462ab8bc19edae9aa29544c05a69df8c603a77efd2  两版本 no-first
b3bb3d4a4ced5f63bf29890983e3c3d8e070a9ce21c356a8be8226467b2e45b6  原版 notrace-live
1dd56d35eb599f07f45e031e334361cc09c4be2a8ffa24474a7957c657fcecbf  候选 notrace-live
dbec65ede63bdb0fb42061339bed97752a42dc1571ab6e432c1056e3f9b6cb80  反汇编比较
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  四次 qa/build 无诊断
6bfd1edf7d2da7611532edf0d4d0627940779788682ec12ff47da6f1f8f4fb54  四次 qa/check 各 49/49
9565e72a4e87bc6e5f084ba55821a107f41fcc159ccfacfae52565d0cfb98408  边界及内存微测
37d119fc147a1d18eb39ee167353bb021d6bd0ca63f1910c9630a154df77f297  DMA 夹具首轮编译失败
a772b288cf7215a4e8a6993de5e244e71a9b0148d2165cb7c6f3f4e60bdf0078  修正夹具后四轮各 581/581
```
