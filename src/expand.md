# 检查环，展开子图

<details>
<summary>跳到这一页才开始写？展开领取前面已经写好的部分</summary>

下载[本章开始前的工程 08](downloads/lesson-08.zip)，按[练习包说明](checkpoints.md)打开。已经跟着写到这里的读者，继续用自己的文件即可。

</details>

现在有了工厂、端口和待执行的任务，只差一个负责按图纸组装它们的人。最终要做到一句 `Builder::new().template(text).build()?` 就能拿到 Graph。

> 目标很具体。把 `flows/basic.toml` 变成 **2 个节点声明、3 个工作任务、3 条有效通道**。如果你分不清这三个数，读完本页再回头数一遍。

### 认清两个同名的 graph.rs

- `engine/graph.rs` 是我们一直在写的库。本章所有正式代码都写在这里。
- `examples/graph.rs` 是下一章才创建的使用者。那里会调用 build，不需要抄一遍实现。

## 第一步，找到主图，准备对外的两端

在 `engine/graph.rs` 中找到测试模块开头的 `#[cfg(test)]`，把本章的代码按顺序放在它**上方**，也就是上一个 impl 的右大括号之后。最外层会有两个独立的 `impl Builder` 和一个普通函数。Rust 允许对同一类型分几次写 impl。本章最后再编译。

<div class="mf-instruction">在 engine/graph.rs 的 #[cfg(test)] 上方插入 · 第 1 段，共 6 段</div>

```rust
{{#include ../engine/graph.rs:build}}
```

把 basic.toml 代进去。specs 是按名字索引的图纸库，只有 Example 一张。main 从里面借到 Example。循环创建两条边界通道，各自把一端交给 Graph 保存，另一端交给 boundary。试着在纸上画四个位置。

| 调用者能取到的 | 图内部用来接线的 |
|---|---|
| graph.inputs["in"] 持有发送端 | boundary.inputs["in"] 持有接收端 |
| graph.outputs["out"] 持有接收端 | boundary.outputs["out"] 持有发送端 |

这时还没有真正运行任何节点。即使接下来发现图纸有错，局部的队列和任务描述也会一起被释放。

<details>
<summary>为什么这里不用先找到第一个处理数据的节点？</summary>

`main` 指向一张图的名字。外部通道的去向由 inputs 声明给出。一张图可以有多个入口，也可以由内部节点自己产生数据，根本没有外部入口。找主图和找第一个节点是两个问题。

</details>

## 第二步，弄清每个节点拥有哪些端口

先看 expand 接收的五个参数。spec 是当前图纸，specs 让我们能找到其他图，boundary 是刚分配的端点，jobs 收集整张图的任务，stack 记录这一路经过的图名。每次进入子图只换当前图纸和边界，继续共用 jobs 和 stack。

<div class="mf-instruction">在 engine/graph.rs 的 #[cfg(test)] 上方插入 · 第 2 段，共 6 段</div>

```rust
{{#include ../engine/graph.rs:259:289}}
```

这段还停在遍历节点的 for 里面。把 `node.ty = "Transport"` 代进去，工厂有登记，所以 ins 得到 `["inp"]`，outs 得到 `["out"]`。如果类型名是另一张图，就取那张图公开的端口名。若两处都找不到，建图会在这里停止。

`HashSet` 是一组不会重复的值。`names.insert` 第一次看到名字会返回 true，第二次看到相同名字就返回 false。`stack` 解决另一个问题，它只记从主图到当前子图这一条路径上的图名。

**继续写在同一个循环里**，把查到的短名字转换成完整名字。

<div class="mf-instruction">在 engine/graph.rs 的 #[cfg(test)] 上方插入 · 第 3 段，共 6 段</div>

```rust
{{#include ../engine/graph.rs:290:301}}
```

`for (keys, is_input)` 会执行两轮。先给每个输入标 true，再给每个输出标 false。节点名禁止包含冒号，避免和端口分隔符混淆。

| 正在处理谁 | valid 新增的键值 | layouts 新增的一项 |
|---|---|---|
| a | `a:inp → true`、`a:out → false` | 输入 inp，输出 out |
| b | `b:inp → true`、`b:out → false` | 输入 inp，输出 out |

valid 按完整名字查方向，layouts 保持和 nodes 一样的顺序。前者回答“这是谁的哪一端”，后者回答“轮到这个工位时，要给它分配哪些端口”。

## 第三步，拿着声明接三类线

接着写，仍在 expand 函数里。

<div class="mf-instruction">在 engine/graph.rs 的 #[cfg(test)] 上方插入 · 第 4 段，共 6 段</div>

```rust
{{#include ../engine/graph.rs:303:323}}
```

**看 wiring。** 外部输入、外部输出、内部连接依次接线。每组边界连接只取一个外部端点，内部连接传空 Ports。connect 检查一条线的两端，take 再检查一个节点的所有声明是否都找到了线。这两种检查缺一不可。

| 刚执行完 | readers 中的键 | writers 中的键 |
|---|---|---|
| 图输入循环 | `a:inp` | 暂无 |
| 图输出循环 | `a:inp` | `b:out` |
| 内部连接循环 | `a:inp`、`b:inp` | `a:out`、`b:out` |

## 第四步，把同一张图纸变成三个任务

继续追加，写完后 expand 和这一段 impl 才全部闭合。

<div class="mf-instruction">在 engine/graph.rs 的 #[cfg(test)] 上方插入 · 第 5 段，共 6 段</div>

```rust
{{#include ../engine/graph.rs:324:345}}
```

**看 jobs。** zip 将每个节点和它那一组端口声明配对。对 a 取出一套 Ports，工厂调用两次，得到 a#0、a#1。复制端口只会复制通道句柄。对 b 调用一次工厂，得到 b#0。最终有三个任务。Reorder 需要全局唯一的一份 next，给它也配两个副本会把序号拆散。

如果类型名指向另一张图，就将刚取出的端口作为子图边界，递归调用 expand。若在同一条路径上再次遇见同一张图，立即报错，避免无限展开。

### 模拟一次递归，不用猜调用顺序

递归就是一个函数在处理较小的一部分时再次调用自己。以稍后的[相机图](camera.md)为例，可以暂时只看下表。

| 执行位置 | 当前 stack | 接下来做什么 |
|---|---|---|
| 主图刚进来 | Camera | 发现 sensor 是 Measure 子图 |
| 进入 Measure | Camera、Measure | 给 mean 创建任务 |
| Measure 返回 | Camera | 继续创建 record 和 judge |
| 主图返回 | 空 | 把已收集的任务交给 Graph |

这里 jobs 始终是同一个列表。子图可以像一个节点那样接线，展开后实际工作的却是里面的节点。`stack.pop()` 让这条路径只保留还没有处理完的上层图名。

## 第五步，检查同一张图里的箭头

子图互相引用与一张图内首尾相连是两类问题。下面检查第二类。把这一段也追加到文件里。

<div class="mf-instruction">在 engine/graph.rs 的 #[cfg(test)] 上方插入 · 第 6 段，共 6 段</div>

```rust
{{#include ../engine/graph.rs:cycles}}
```

### 把最难读的几处换成日常说法

先将 `a:out → b:inp` 写在纸上。我们要得到一句话，“b 的前面有 a”。只围绕这根线读函数的前半段。

1. `HashMap<_, HashSet<_>>` 可以读成“每个名字对应一组不重复的名字”。一开始 a、b 的名单都是空的。下划线让 Rust 自己推断其中的类型。
2. `split(':').next()` 把 `"a:out"` 按冒号切开，取最左边的 `"a"`。因此即使端口名本身还有一个冒号，如 `"r:out:0"`，找出的节点名仍是 r。
3. `filter` 表示只保留满足条件的项。查方向时 true 是输入，因此 b:inp 进 target 那一层，a:out 进 source 那一层。
4. `deps.get_mut(...)` 找到 b 那张可以改的名单，`insert` 把 a 写上去。以后处理一条分叉的线，同一个上游出现在不同下游的名单上也很正常。

然后读 while 循环。`find` 先找一个前面没人、可以划掉的名字。找得到就从大表里删掉它，再从所有人的名单里划掉这个名字。大表非空却找不到能划掉的人，说明互相等待形成了环。

这里能按名字查 valid，是因为前面的 connect 已经拒绝了未知端口。若把检查顺序颠倒，用方括号查错误的名字就有可能直接中止程序。

| 当前依赖表 | 可以划掉谁 | 划掉之后 |
|---|---|---|
| a 无需等待，b 等 a | a | b 无需等待 |
| b 无需等待 | b | 全部清空 |
| a 等 b，b 等 a | 没有 | 报错 |

这是拓扑排序的简化写法。每轮重新扫描表，适合读懂小图。它只用于验图，运行阶段的节点是并发启动的。即使结构无环，多输入节点的错误收发约定仍可能造成等待。

执行 `cargo check --lib` 和 `cargo test --lib one_wire`。若报错找不到 expand 或 check_cycles，先看上一个右大括号，确认没有把函数写到测试模块里。

## 验收，先建图，暂时不启动

在 `examples/config.rs` 的 main 中，将下面几行临时放在 `let text = ...` 的下一行，保留原来的其他语句。

<div class="mf-instruction">临时插入 examples/config.rs，紧跟 let text 那行</div>

```rust
let mut built = mini_flow::Builder::new().template(text).build()?;
assert!(built.input("in").is_some());
assert!(built.input("in").is_none());
assert!(built.output("out").is_some());
println!("端口正确，图已建好");
```

执行 `cargo run --example config`。第一行应该是“端口正确，图已建好”。第二次取 in 得到 None，验证了端点确实被移走。这个实验没有保留端点，下一章会把它们放进变量。现在删掉临时五行。

<details>
<summary>回到开头数一遍，为什么两个声明能产生三个任务？</summary>

a 和 b 是两个节点声明。a 的 cloned 为 2，得到 a#0、a#1，b 默认只有一个 b#0。这里只数图内处理数据的三个任务，不包括管理它们的外层任务。入口队列、a 到 b 的队列、出口队列各一条。克隆的两个工位共享端点指向的队列，不会因此多出一条连接。

</details>
