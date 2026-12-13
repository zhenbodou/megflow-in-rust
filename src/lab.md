# 毕业练习与参考实现

目前一直是 main 往图里发消息。试试把生产和消费也做成节点，让调用者只需要启动图并等待。这次先别看答案，自己画两只盒子。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
Source 只有 out ─── 容量 1 ───→ Total 只有 inp
```

## 先写验收条件

新建 flows/lab.toml。

<div class="mf-instruction">新建 flows/lab.toml</div>

```toml
{{#include ../flows/lab.toml}}
```

要求从 1 发到 end，序号从 0 开始。Total 开工时只打印一次“开始统计”，每收到一个数就累加，结束时打印总和。把 end 设成 5 要得到 15，设成 0 要得到 0，负数应在创建节点时被拒绝。

## 给自己三次提示机会

先在纸上填空。Source 的输入列表是什么？Total 的输出列表是什么？谁会发出最后一条消息？谁会发现最后一条消息已经读完？

<details>
<summary>提示一　Source 需要记什么？</summary>

Source 保存 next 和 end。一次 exec 只发一条。检查结束条件要在发送前做，否则 end 为 0 也会多发一个数。

</details>

<details>
<summary>提示二　如何跨越多次 exec 保存总和？</summary>

Total 的状态不能放在 exec 的局部变量里，每次调用都会重新创建。用结构体字段保留总和。看到 None 时返回 Ok(false)，让 drive 调用 finalize。

</details>

<details>
<summary>提示三　没有外部入口时如何注册？</summary>

没有输入时把 register 的输入列表写成 &[]，没有输出也同理。配置没有 inputs 和 outputs，Serde 会生成空列表。

</details>

## 先手算 end 等于 2 的情况

| 谁在工作 | 这一次的动作 | 状态变化 |
|---|---|---|
| Source 第一次 | 给序号 0 装入数字 1 | next 从 0 变成 1 |
| Total 第一次收到 | 把 1 加入原本为 0 的总和 | 总和为 1 |
| Source 第二次 | 给序号 1 装入数字 2 | next 从 1 变成 2 |
| Source 再次执行 | 发现 next 已到 end，结束 | 最后一个发送端释放 |
| Total 取完队列 | 把 2 加进去，再读发现关闭 | 总和为 3，收尾 |

这是一种可能的交错。只要还没取完，发送端结束也不会丢掉已入队的值。

## 参考实现

新建 examples/lab.rs，或者对照你自己的版本逐行检查。

<div class="mf-instruction">新建 examples/lab.rs</div>

```rust
{{#include ../examples/lab.rs:1:22}}
```

注意先发后加一。循环运行到 next 等于 end 时就停，所以 end 为 5 时，序号是 0 到 4，内容才是 1 到 5。下面追加只消费数据的 Total。

<div class="mf-instruction">追加到 examples/lab.rs</div>

```rust
{{#include ../examples/lab.rs:24:46}}
```

`derive(Default)` 给里面的 u64 一个初始值 0。初始化和收尾方法只负责打印，计算全部在 exec 里。继续追加 main，把两个具体类型和配置中的字符串连在一起。

<div class="mf-instruction">追加到 examples/lab.rs</div>

```rust
{{#include ../examples/lab.rs:48:}}
```

执行 `cargo run --example lab`。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
开始统计
总和 15
```

Source 完成时，drive 释放它的唯一发送端。Total 先读完剩余数据，然后得到 None。这里不需要人手动发送结束标记。若运行出错，drive 也会尝试 finalize，所以错误路径打印的数字可能只是部分和，必须一起检查最终的 Result。

## 自己出一道能区分副本和广播的题

把 flows/lab.toml 里的第一项改成 `{ name = "numbers", ty = "Source", end = 5, cloned = 2 },`。运行前先选一个答案，15、30、还是出现两次 15？

<details>
<summary>核对结果和原因</summary>

两个源都从自己的 0 开始，各自生成 1 到 5，总和会到 30。它们没有共享输入可供分工。这和两个 Transport 竞争同一个入口队列是两种情况。实验后恢复配置。

</details>

学到这里，你已经能把新的输入源、处理逻辑和输出目的地接进同一个框架，无需改动接线器。如果想接着读原版，可以从[源码对照表](reference.md)中的静态子图测试开始。
