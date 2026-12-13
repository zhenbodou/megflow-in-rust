# 乱序、广播与按地址送达

让两个工位同时加工，先接单的那个可能后完工。假设播放顺序应为 0、1、2，收到序号 2 时该怎么办？先放在抽屉里，等 0 和 1 到齐。

## 先试试自己排一次

从左往右选一步，看“下一封要等的序号”。第四步和第五步是**同一封消息到达之后**发生的两次发送。

{{#include ../theme/steps/order.html}}

## 这一次你来决定谁先到

{{#include ../theme/steps/play-order.html}}

先把 3、1、2 都送进去，这时抽屉里有三封，出口一封都没有。最后送 0，会发生什么？重来一次，改按 0、1、2、3 的顺序。两种路线最后输出相同，途中需要暂存的信却不同。这个小练习固定四封，已投过的按钮会变灰。真正的节点还要处理重复编号和缺号。

## Reorder 的两件家当

在 engine/builtin.rs 末尾追加以下代码。

<div class="mf-instruction">追加到 engine/builtin.rs</div>

```rust
{{#include ../engine/builtin.rs:reorder}}
```

next 表示现在等几号。derive(Default) 让它从 0 开始。BTreeMap 把序号映射到整封消息。remove 同时取出并删除一项，所以缓存里不会留下已经发送的副本。

| 刚收到 | 先放进抽屉 | 这一轮发送 | 下一次等 |
|---|---|---|---:|
| 2 | 2 | 暂无 | 0 |
| 0 | 0、2 | 0 | 1 |
| 1 | 1、2 | 1、2 | 3 |

注意最后一行。若把 while let 换成 if let，这轮只会发出 1。即使 2 早已抵达，也没有下一封信来触发它。等图运行起来后可以故意改错，用逆序测试抓住这个问题。

ensure! 在条件不成立时返回错误。我们约定序号连续、不重复、从 0 开始。收到 0、2 后关门，能知道 1 缺失。只收到 0 就关门，无法凭空得知原本还该有几帧。若缺口迟迟不补，缓存会增长，有界队列也限制不了这块内存。

## 趁现在就验证 Reorder

新建 `examples/order.rs`。用和 Transport 一样的接线方式，把实例换成 Reorder。我们明确只发三封，因此这次为输入和输出各留三个格子。

<div class="mf-instruction">新建 examples/order.rs</div>

```rust
{{#include ../examples/order.rs}}
```

运行 `cargo run --example order`。序号和数字应当一起移动。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
Some(0) → 10
Some(1) → 11
Some(2) → 12
```

把 `[2, 0, 1]` 临时换成 `[2, 0]`。再次运行应该看到“缺少序号 1”。此时 0 已经送进输出队列，为什么没有打印 10？因为主程序在 `drive(...).await?` 处遇到错误并提前返回，尚未走到下面的打印循环。恢复原数组。

现在试试刚才说的 while let 改 if let。用这个小实验就能看到“缺少序号 2”，虽然 2 其实就在缓存里。错误信息表示收尾时仍在等待这个编号。恢复 while let 后再继续。

## Demux 与 Bcast

回到 `engine/builtin.rs`，先追加 Demux。

<div class="mf-instruction">追加到 engine/builtin.rs</div>

```rust
{{#include ../engine/builtin.rs:50:68}}
```

`format!` 构造一个字符串。若地址为 1，得到 `out:1`。这里用 get，因为地址来自消息，可能没有注册对应的输出。用 `context` 把找不到端口时的 None 转成一个可读的错误。

在同一个文件末尾追加 Bcast。

<div class="mf-instruction">追加到 engine/builtin.rs</div>

```rust
{{#include ../engine/builtin.rs:70:}}
```

执行 `cargo check --lib`。两种节点都只用 recv_any，因此不必事先知道信里装的是哪种类型。

- Demux 读 to_addr。例如 Some(1) 拼成 out:1，只有这个出口收到。缺少地址或找不到出口会报错。
- Bcast 遍历输出端，每个都发送一个信封副本。此时 clone 的是含 Arc 的 Sealed。一个慢分支会拖慢后续发送，遍历 HashMap 不承诺先发给谁。
- 若只把同一个 Receiver 克隆两份，两个消费者竞争取走队列里的数据，每条只会交给一个消费者。这个机制会用于 cloned。

**预测题**　输入三条消息，地址依次为 0、1、1。两边各收到几条？如果把两个工位接在同一个队列上，答案还一样吗？

<details>
<summary>核对三种接法</summary>

| 接法 | 左边收到 | 右边收到 | 合计 |
|---|---:|---:|---:|
| Demux 看地址 | 1 | 2 | 3 |
| Bcast 各发一次 | 3 | 3 | 6 |
| 两个副本从同一个队列取 | 可能 0 到 3 | 剩余部分 | 3 |

假定任务都正常完成。想让两边分别打印每一帧时，应选广播。想要两个工位分摊同一种计算时，才选副本。

</details>

本书把显式地址端口简化为 `out:0` 和 `out:1`，稍后还会实现由配置自动生成的任意多路广播。到这里，手工接线已经能处理消息。接下来要把“创建实例、准备端口、接好通道、启动任务”交给框架。
