# 根卷首读：采样失败与绝对期限同时触发

2027-01-02（UTC+8），主仓干净检出 `e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de`。Linux x86-64 宿主，Rust 1.85.1、Clang 19.1.7 与 GCC 14.2，各 O0/O2。原有宿主双栈夹具实际执行 C mountd/init、Rust Exchange、代理和清退。用合成介质回调在 ROOT 复核处返回错误、用夹具时钟推进；不运行设备或来宾，不改生产源码、不改授权、不放宽期限。

| 宿主场景 | 对外 READ 状态 | 首读日志 cause/step/io | 结果 |
|---|---|---|---|
| 采样成功、第二轮到期（5，已有对照） | TIMEOUT 11 | 1 / 7 / 6 | 有成功样本时间拆分；未交付 READ、不发 READY |
| 采样失败、第二轮仍早于截止（47） | DENIED 6 | 2 / 8 / 5 | 代理撤权，最终交换拒绝；复位一次 |
| 采样失败、第二轮恰在截止（48） | TIMEOUT 11 | 1 / 7 / 5 | pending 已写 TIMEOUT，仍撤权并复位一次 |

后两行均零输出复制、零 READY、零下一服务 SPAWN，也不输出成功样本时间拆分。未使用真实 Virtio 通知，因此 io=5/6 的通知归属不可判。**同为 TIMEOUT/step 7 不能断定采样成功，须同时读 io 值；不能套用到旧树。** 根因没有定位，真实部署、双固件服务启动和登录提示仍未验收。

四档每档 42/42，共 168/168，含 16 次新失败分支断言。新旧三组对照的 JOIN 摘录四档摘要均相同。预试的两条断言误把撤权后的清退 WAIT 当有限截止；真实值为 0，修正夹具断言后复跑。更早的适配器因非唯一匹配拒绝生成测试，没有执行源码。无 QEMU 或截图。

## 复现

主仓干净检出到 `repo/`，从以下固定 raw 来源取文件至 `qa/`，执行前以 `git hash-object` 核对对应 Git 对象：
- `https://raw.githubusercontent.com/SDCOM-0415/MeridianOS-archive/87429a6375c4bf2766d59528923599c4c1adbc54/stage3/e0dd2b22334ad00bc4e86c2b5be1c65d9b71d1de/root-first-read-init-ready/qa/`：build.sh、run.sh、exchange.rs、parallel.c。
- `https://raw.githubusercontent.com/SDCOM-0415/MeridianOS-archive/f75ade703340e8e057ffe7377e8f24363e9c679a/stage3/30d908dfe861e9999e654a1b3ff94a48701cc1ab/root-first-read-exchange-host/qa/`：reader.rs、module.c、providers.rs。

```text
b577926b0562107e6bc46904e61826283dd73910  qa/build.sh
ba8c4c3675f2c073dd11ed1d39ddf3151f9cd24a  qa/run.sh
e51ad15660035f044bfb3fe41a508c2bf3ed6565  qa/exchange.rs
4b064fa4defd4e83366001dd79cfdebb488b1eba  qa/parallel.c
a6aca3400867369c2c57ec0156868126511d113a  qa/reader.rs
35df1eb1b510ed0397010184502790d79191ecb5  qa/module.c
bc309445d90feb78c0fbf6995cc612b3912132b2  qa/providers.rs
```

将下段保存为 `adapt.py` 后执行 `python3 adapt.py`（只改宿主夹具），然后运行：

```sh
for cc in clang gcc; do
  for opt in 0 2; do
    n=final-$cc-$opt
    bash qa/build.sh repo "$n" "$cc" "$opt" > "$n-build.log" 2>&1 || exit
    bash qa/run.sh "$n" > "$n.log" 2>&1 || exit
  done
done
```

```python
from pathlib import Path
p=Path("qa/exchange.rs")
s=p.read_text()
def rep(a,b):
    global s
    assert s.count(a)==1, a
    s=s.replace(a,b)
rep('        !(x.step==FIRST&&x.case==14)', '''        if x.step==FIRST && matches!(x.case,47|48) {
            x.now=if x.case==47 {199} else {200};
            return false;
        }
        !(x.step==FIRST&&x.case==14)''')
rep('vol*x.samples.iter().sum::<u32>()','vol*(x.samples.iter().sum::<u32>()-u32::from(matches!(id,47|48)))')
rep('u32::from(id!=5)','u32::from(!matches!(id,5|47|48))')
rep('5|7|8|9|13|28|38=>(1,0)','5|7|8|9|13|28|38|47|48=>(1,0)')
rep('            45=>[9,0,0,0,0,0,0,11,1,0,3],','''            45=>[9,0,0,0,0,0,0,11,1,0,3],
            47=>[13,7,0,0,0,6,999,6,0,0,0],
            48=>[13,6,0,0,0,11,999,6,0,0,0],''')
rep('let revoked=matches!(id,13|28|42);','let revoked=matches!(id,13|28|42|47|48);')
rep("c.b,if matches!(id,13|28|42){0}","c.b,if matches!(id,13|28|42|47|48){0}")
p.write_text(s)
p=Path("qa/run.sh")
s=p.read_text()
assert '44 45 46;' in s
p.write_text(s.replace('44 45 46;', '44 45 46 47 48;'))

```

关键串口等价宿主摘录，布局 A：
```text
case 5:  INSTALLED QA: first mount 2 1 7 1 6 1 1 3
case 47: INSTALLED QA: first mount 2 2 8 1 5 1 1 1
case 48: INSTALLED QA: first mount 2 1 7 1 5 1 1 1
```

完整日志 SHA-256（开头四行是三组关键摘录摘要，不是完整日志）：
```text
102210e0d57b76f1dd8b38070e44c163d4485e7916d20289dc5ecb710004b520  -
102210e0d57b76f1dd8b38070e44c163d4485e7916d20289dc5ecb710004b520  -
102210e0d57b76f1dd8b38070e44c163d4485e7916d20289dc5ecb710004b520  -
102210e0d57b76f1dd8b38070e44c163d4485e7916d20289dc5ecb710004b520  -
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  final-clang-0-build.log
e9ffbf368636e56e79852e14035b04531095d803b7376e0cbb71096ea81fedf1  final-clang-0.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  final-clang-2-build.log
cd2c327c8d09762bfee85d3f88cefc361eea6d3550b1d21e5d8e9a5083c7c2dd  final-clang-2.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  final-gcc-0-build.log
1b324faf5c64cd482177f4d531220354e7e33ca2fa3c6e4e336520a678f6f9f5  final-gcc-0.log
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  final-gcc-2-build.log
05a38c02cc64e10a008f51c934d73ac5e1e5c2feebf6b6270af6a168dfc13724  final-gcc-2.log
99a759103f6d7256bde23d5463307c9ab2ee4eb97936372c8f2bdfa32a788eb7  trial-47.log
9360358d8ae919a8dc6e42b92959c122538df74bfbdc9ff071b1b87091b1d33e  trial-48.log
9c248110d275be62c385839c178d64bc7efe4bc8228841682f58310b319ddf15  trial-5.log
```
