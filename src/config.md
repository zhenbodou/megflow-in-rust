# 读懂原版风格的 TOML

到目前为止，换一根线就得改 Rust。我们要让使用者在一张图纸上写下“有哪些工位、每个工位叫什么、谁给谁发”，剩下的事由框架解决。

## 先把手工操作翻译成图纸

回忆上一章的 `two_nodes.rs`。哪几行无论传什么数据都得写？找出创建通道、把端点放进 Ports、构造 Reorder 这三处。图纸会替我们描述这三件事。

| 手写过的操作 | 图纸上要留下什么 | 由谁读 |
|---|---|---|
| `bounded(3)` | `cap`，愿意留几个格子 | 接线器 |
| `ports.inputs.insert("inp".into(), inp)` | 目标节点名和端口名 | 接线器 |
| `Box::<Reorder>::default()` | `ty = "Reorder"` | 工厂 |

前面接的是一个搬运工、一个重排工。现在要把搬运工从一个增加到两个，一起分担工作。这些工位都不用重新实现。

## 新建 flows/basic.toml

<div class="mf-instruction">新建 flows/basic.toml</div>

```toml
{{#include ../flows/basic.toml}}
```

先不用看 Rust，自己顺着图走一遍。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
                     ┌ a 的副本 0 ┐
in ─→ 一个共享的队列 ─┤            ├─→ 一条队列 ─→ b ─→ out
                     └ a 的副本 1 ┘
```

1. main 是整份文件的入口图名。双层方括号向 graphs 列表追加一张图，name 给这张图命名。
2. inputs 把外部的 in 暴露给调用者，内部连到 a:inp。冒号前是节点实例名，后面是端口名。outputs 同理，从 b:out 拿数据。
3. nodes 里 a 是此图中的一个节点实例名，Example 才是图名，Transport 是决定行为的类型。cloned = 2 创建两个独立实例，它们共享输入队列。b 省略了 cloned，默认只建一个实例。
4. connections 每一项描述一组相连的端口。cap 是这一组通道的容量。a:out 是发送端，b:inp 是接收端。把两者写反也应该能认出来，方向要由端口声明决定。
5. 这里有三段容量各为 1 的通道。还有正在节点里处理的消息，所以不能把 cap 理解成整张图最多有几条消息。

## 用结构体接住文本

在 engine/lib.rs 追加以下两行。

<div class="mf-instruction">追加到 engine/lib.rs</div>

```rust
mod config;
pub use config::*;
```

新建 engine/config.rs。

<div class="mf-instruction">新建 engine/config.rs</div>

```rust
{{#include ../engine/config.rs:1:22}}
```

这里先写外层。`Config` 表示整份文件，`GraphSpec` 表示其中一张图的说明。`nodes` 的元素类型还没有定义，先不急着编译。接着把图里的三类小部件写在同一个文件末尾。

<div class="mf-instruction">追加到 engine/config.rs</div>

```rust
{{#include ../engine/config.rs:24:}}
```

从 Config 开始读，graphs 对应 `Vec<GraphSpec>`。进入 GraphSpec，再找 nodes，对应 `Vec<NodeSpec>`。从外层一路向下就能找到 a 的 cloned。这里大部分代码都在描述数据长什么样。

derive(Deserialize) 让 Serde 生成读取结构体的实现。default 允许省略内部连接，例如只有一个节点的图。deny_unknown_fields 能发现把 connections 拼错的情况。NodeSpec 是个例外，节点可能需要 limit、路径等参数，flatten 把其余键值收进 args。这样写错 cloned 也可能被当成普通参数，排错时记得检查。

### 在纸上做一次解析器

只看 `{ name = "a", ty = "Transport", cloned = 2 }`。填好下面三行，再拿另一个节点 b 对一次。

| Rust 里怎样访问 | a 的值 | b 的值 |
|---|---|---|
| `node.name` | `"a"` | `"b"` |
| `node.ty` | `"Transport"` | `"Reorder"` |
| `node.cloned` | `Some(2)` | `None` |

省略字段和明确写 0 不一样。只有 None 会触发 `unwrap_or(1)` 的默认值。若明确写 0，解析能得到 Some(0)，后面的建图阶段会拒绝它。

<details>
<summary>改名练习　只把 a 改名叫 worker，应该改几个地方？</summary>

三处。节点声明里的 `name = "a"`、图入口中的 `a:inp`、内部连接中的 `a:out`。`ty = "Transport"` 描述它做什么，不需要跟着改。你可以现在动手改，执行下一节的程序看看，再恢复原名。

</details>

## 单独测试解析

新建 examples/config.rs。

<div class="mf-instruction">新建 examples/config.rs</div>

```rust
{{#include ../examples/config.rs}}
```

执行 `cargo run --example config`。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
Example / a = Transport × 2
Example / b = Reorder × 1
```

include_str! 在编译时从当前源文件所在位置读文本，所以路径先用 .. 退回工程根目录。稍后 template_file 在运行时读文件，路径从启动程序的目录计算。

**试两种坏图纸**　先把 cap 改成带引号的 "1"，解析会失败，因为字段需要整数。恢复后把 b:inp 改成 b:wrong，解析却能过。字符串形式没有错，只有知道节点声明的工厂才能判断这个端口是否存在。恢复文件，继续下一章。
