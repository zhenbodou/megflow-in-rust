# 复现双输入子图实验

这次对照 [MegFlow 静态子图测试中的 test_basis](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/tests/01-subgraph.rs)。我们保留它的连接结构，自己实现一个有 a、b 两个输入和 c 一个输出的加法节点。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
       ┌→ t1 ─→ sub:a ─┐
inp ───┤               ├→ 加法 → sub:c ─→ t3 ─→ out
       └→ t2 ─→ sub:b ─┘
```

## 先写子图，再像使用普通节点一样使用它

新建 flows/sum.toml。

<div class="mf-instruction">新建 flows/sum.toml</div>

```toml
{{#include ../flows/sum.toml}}
```

Sum 把 add 的三个端口公开成 a、b、c。Double 中 sub 的类型就是 Sum，父图无需知道里面的节点叫 add。图输入一次指定两个接收者，所以构建器会插入广播任务。最后一条连接特意先写 t3:inp，[接线器](plan.md)中的端口方向检查保证它仍能工作。

## 新建 examples/sum.rs

<div class="mf-instruction">新建 examples/sum.rs</div>

```rust
{{#include ../examples/sum.rs:1:23}}
```

这段只实现加法。`try_join!` 等的是两个接收操作，各自的成功值仍是 Option。`(Some(a), Some(b))` 像同时打开两个盒子，两份内容都在才做计算。`bail!` 相当于立即返回一个带说明的错误。

**在同一个文件末尾追加**构造和启动逻辑。字符串 BinaryOpr 来自子图里 add 的 ty，闭包则返回刚写的 Rust 类型 Add。它们可以不同名。

<div class="mf-instruction">追加到 examples/sum.rs</div>

```rust
{{#include ../examples/sum.rs:25:}}
```

运行 `cargo run --example sum`。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
1 + 1 = 2
2 + 2 = 4
3 + 3 = 6
```

## 用输入 2 从头走一遍

| 当前位置 | 看到的消息 | 是谁把它送到下一步 |
|---|---|---|
| 外部 inp | 一封，内容 2 | 构建器插入的广播任务 |
| t1 和 t2 | 各一封，内容均为 2 | 两个独立的转发实例 |
| sub:a 和 sub:b | 左侧 2，右侧 2 | 子图内的 add 读取两条输入 |
| sub:c | 一封，内容 4 | t3 转交给图外 |
| 外部 out | 读到 4 | main 打印本轮结果 |

这里用 1、2、3 作为配对标识。加法只要求两路的编号相等，代码里没有放 Reorder，所以可以从 1 开始。若接入要求从 0 开始的 Reorder，就需要调整编号。这个简例里两边都缺编号时，两个 None 也会判为相等。实际要求强制带号时要另加存在性检查。

### 为什么这个例子要等两路

普通汇合只要有一条消息就能处理，加法需要两个操作数。try_join! 同时推进两次接收。某一路先到就暂存那一份，等另一边也完成后才进入 match。

| 左 | 右 | 现在做什么 |
|---|---|---|
| 有 | 有 | 检查两个序号相等，安全相加，沿用左边的信封信息 |
| 空且关闭 | 空且关闭 | 正常退出 |
| 有 | 空且关闭 | 返回长度不一致 |
| 空且关闭 | 有 | 同样返回错误 |

checked_add 让溢出变成 None，context 再补充原因。a.map 的闭包忽略旧内容，把和放回同一张快递单。主程序每发一次就读一次，因为这里一条输入必然产生一条输出。若换成攒够十条才输出的节点，这个写法会相互等待。

**边界实验**　把循环改成 `for n in [u32::MAX] {`。加法会失败，这个简短示例的调用方可能先看到“提前结束”。要看到任务内的错误，在发现输出关闭时先等待 handle 再返回。实际批处理可以沿用上一章的 join! 写法。

**进一步思考**　两路若各自并发，先到的两个值未必属于同一帧。当前节点检测序号不一致就报错。真正需要任意乱序配对时，可以先给两路各放一个 Reorder，或者用两个按序号索引的缓存，在双方到齐时才输出。
