# 为具名端口接线

<details>
<summary>跳到这一页才开始写？展开领取前面已经写好的部分</summary>

下载[本章开始前的工程 07](downloads/lesson-07.zip)，按[练习包说明](checkpoints.md)打开。已经跟着写到这里的读者，继续用自己的文件即可。

</details>

> 本章在 `engine/graph.rs` 末尾追加代码。目标是让写进 a 的整数 16 从 b 读出来。两端在配置中的书写顺序不影响方向。

先把问题缩小。拿到一张只写着 `["b:inp", "a:out"]` 的纸条，没有箭头。你可以猜 inp 是输入，但下一张纸条写的是 `["sub:c", "t3:inp"]`，c 是什么？**端口方向要查注册声明。**

## 先用手接一条线

按顺序点击五步。左边和右边永远是同一条通道的两端，变的是谁保管它们。

{{#include ../theme/steps/wiring.html}}

| 表 | 键 | 对应的值 |
|---|---|---|
| valid | a:out | false，表示它不是输入，是节点输出 |
| valid | b:inp | true，表示它是节点输入 |
| writers | a:out | 发送端 tx |
| readers | b:inp | 接收端 rx |

现在读代码时，每次只追一张表。前两节写好后可以先做一次编译检查，后面四段需要接在一起。

## 第一步，一个接收者就直接传，多人接收才广播

在 `engine/graph.rs` 末尾追加。

<div class="mf-instruction">追加到 engine/graph.rs</div>

```rust
{{#include ../engine/graph.rs:132:145}}
```

看 `count == 1` 的分支。只把现成的 rx 装进一个长度为 1 的列表，返回给调用方。为什么不直接返回 rx？无论几个接收者，后面都能用同一段循环把端点分配给名字。

当 count 为 2 时，`0..count` 产生 0、1，两次调用 bounded。下划线表示只关心做两次，具体数字不用。`unzip` 把成对的数据拆成两列。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
两次创建       (tx0, rx0)     (tx1, rx1)
按列收集       发送端列表       [tx0, tx1]
              接收端列表       [rx0, rx1]

原来的 rx  →  广播任务  →  tx0 → rx0 → 第一个下游
                       →  tx1 → rx1 → 第二个下游
```

广播任务会接手原来的 rx 和所有新发送端。两个下游各有自己的队列，就不会相互抢走同一条消息。运行 `cargo check --lib`，此时部分函数还没有被调用。

## 第二步，把一组名字分成两列

继续追加。**从这里到第五步是同一个 impl，先不要补右大括号，也不要单独编译。**

<div class="mf-instruction">追加到 engine/graph.rs · 开始 impl Wiring</div>

```rust
{{#include ../engine/graph.rs:147:167}}
```

`names` 是纸条，`cap` 是容量，`outside` 表示图外已经准备好的端点，`jobs` 用来登记可能新增的广播任务，`valid` 用来查方向。`&mut self` 表示接线过程中会把分配好的端点记进 Wiring。

假设先读 b:inp。查 valid 得到 true，放进 targets。再读 a:out，得到 false，放进 sources。查不到名字时 `with_context` 报出缺失的那个键。到这里还没有创建通道。

## 第三步，检查这条线是否两头齐全

接着上一行继续写。

<div class="mf-instruction">追加到 engine/graph.rs · 继续 connect</div>

```rust
{{#include ../engine/graph.rs:168:179}}
```

`outside` 一次最多带来一个外部端点，内部连接则是空的。`drain()` 取出表中条目，`next()` 取第一项，`map(|(_, v)| v)` 丢掉名字只保留句柄。下面三种情况都合法。

| 这是什么线 | sources | targets | 外部已经给了什么 |
|---|---|---|---|
| 内部连接 | a:out | b:inp | 无 |
| 图入口 | 空 | a:inp | 接收外面数据的 rx |
| 图出口 | b:out | 空 | 送给外面的 tx |

`!` 放在条件前表示取反，`||` 表示两边至少满足一项。第一条 ensure 的意思是“至少有一个节点接收，或者数据有通往图外的出口”。第二条反过来检查谁提供数据。最后两条防止把图入口错接到节点输出，或者把图出口错接到节点输入。

## 第四步，分配通道，暂存端点

继续追加，写完这一段才结束 connect 方法。

<div class="mf-instruction">追加到 engine/graph.rs · 结束 connect</div>

```rust
{{#include ../engine/graph.rs:180:198}}
```

内部连接没有外部端点，`output.unwrap_or(tx)` 取新 tx，`input.unwrap_or(rx)` 取配对的新 rx。图边界已提供端点时，选择已有的那个，没用到的临时端点会释放。这里为统一写法也会创建暂时用不到的通道，以后可以按连接种类优化。

这两段循环看着很像，却有一个重要差别。

- **多个发送者**给同一个队列写。克隆同一个 writer，先写进去的先被取出，不承诺多个工位之间谁先写。
- **多个接收者**要各得一份。distribute 提供独立队列的接收端，`zip` 把第一个名字配给第一个接收端，第二个名字配给第二个接收端。

`insert(...).is_none()` 表示这个名字以前没放过值。如果重复接线，立刻中止建图，避免静悄悄地把上一根线换掉。

## 第五步，把端点交给真正的节点

继续追加，到最后一个大括号结束 `impl Wiring`。现在可以执行 `cargo check --lib`。

<div class="mf-instruction">追加到 engine/graph.rs · 结束 impl Wiring</div>

```rust
{{#include ../engine/graph.rs:200:222}}
```

拿 `take("a", &[], &["out".into()])` 为例。这里只单独测试 a 的输出。第一段循环没有输入可取，第二段把 a 和 out 拼成 `a:out`，从 writers 里移走对应的 tx，再用短名字 out 存进新 Ports。于是节点内部只需要写 `ports.outputs["out"]`。

<details>
<summary>为什么 connect 能成功，take 还可能报“未接线”？</summary>

connect 只检查图纸上写出来的线。假设某个节点声明了 a、b 两个输入，你只给 a 接了一根合法的线，这根线自身没有问题。take 按完整声明挨个找端点，查到 b 才发现漏了一根线。

</details>

## 第六步，用一条消息验收

在文件末尾追加测试模块。下一章的代码可以插在 `#[cfg(test)]` 的上方，让测试始终位于文件最末尾。

<div class="mf-instruction">追加到 engine/graph.rs · 测试模块</div>

```rust
{{#include ../engine/graph.rs:wire_test}}
```

执行 `cargo test --lib one_wire`，应看到 `1 passed`。测试把接收者写在前面，交换顺序重新运行，结果不变。最后一个断言检查这里没有额外广播任务。

**试一次失败**　仅在 wiring.connect 的参数里把 b:inp 改成 b:wrong，保留 valid 不动。再运行刚才的命令，应报告“未知端口 b:wrong”。恢复后重新跑通。到下一章，valid 会从节点声明自动生成。
