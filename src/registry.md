# 节点注册表与工厂

<details>
<summary>跳到这一页才开始写？展开领取前面已经写好的部分</summary>

下载[本章开始前的工程 06](downloads/lesson-06.zip)，按[练习包说明](checkpoints.md)打开。已经跟着写到这里的读者，继续用自己的文件即可。

</details>

在 Rust 中写下 Transport 就能构造这个无字段结构体。但配置里拿到的是一段字符串 "Transport"，编译器不会替我们把任意字符串当成类型来执行。我们需要在程序里提前登记可用的构造方式。

## 第一次建立 graph.rs

在 engine/lib.rs 末尾追加以下两行。

<div class="mf-instruction">追加到 engine/lib.rs</div>

```rust
mod graph;
pub use graph::*;
```

新建 `engine/graph.rs`。除了中间独立的配对练习，接下来到“检查环，展开子图”这一段都在这个文件里追加。先把下表当作书签，写到一半回来时就知道该找哪一段。

| 目前要解决的事 | 文件里找哪个名字 | 完成后如何检查 |
|---|---|---|
| [把名字登记起来](registry.md) | `Builder`、`Entry` | 在 config 示例里读入文件 |
| [保存并启动任务](jobs.md) | `Job`、`Graph` | 启动一张没有任务的空图 |
| [分配两端](plan.md) | `Wiring` | 测试 one_wire |
| [组合前面三步](expand.md) | `build`、`expand`、`check_cycles` | 创建真实图，再在下一章运行 |

### 先准备一张空表

写入文件开头，只写一次导入。

<div class="mf-instruction">新建 engine/graph.rs</div>

```rust
{{#include ../engine/graph.rs:1:7}}
{{#include ../engine/graph.rs:10:20}}
```

Entry 是一行登记信息。比如 Transport 这一行，输入列表只有 inp，输出列表只有 out，最后一栏存一个创建 Transport 的函数。Builder 还记着待解析的配置文本。到这里先执行 `cargo check --lib`，允许有暂未使用的导入或字段警告。

## 先用刚写过的工厂读这张表

上一章通过 `make()` 得到计数器。接下来是 `(entry.factory)(node)`。先读第一对小括号，意思是从 entry 中拿出制造函数；再读第二对，把 node 作为这次的配置交给它。两个括号连着并不是调用了两遍。你也可以把它在脑子里拆成两句话，“找到做法”“按这份说明制造”。

`Entry` 把输入名、输出名和制造方法放在一行。程序在还没创建具体节点时就可以先查端口名。这就是为什么登记表里不能只留一个函数。

## 先读登记，再读类型

稍后会登记 Transport。先把这一行读作 `register("Transport", &["inp"], &["out"], |_| Ok(Box::new(Transport)))`。它给出四样东西，类型名、输入名列表、输出名列表，以及创建新节点的闭包。竖线里的下划线表示忽略配置，因为搬运工不需要额外参数。每次调用都创建新的 Box。

把最上方 Factory 的类型拆开。

| 从里面往外读 | 含义 |
|---|---|
| &NodeSpec | 借来配置，可以检查额外参数 |
| `Box<dyn Actor>` | 把任意具体节点装在统一接口后面 |
| Result | 参数不正确时可以拒绝构造 |
| Fn | 同一个创建函数可以反复调用 |
| 最外层 `Box<dyn ...>` | 不同闭包的具体类型不同，用同一种方式存进注册表 |

为什么存工厂而非一个做好的实例？a 有两个副本。如果节点是带计数器的，两个副本需要各自的计数器。后面的 expand 会调用两次工厂，同时克隆端口。状态是独立的，队列是共享的。

## 给新建的表装入常用节点

接着追加下段。最后一个大括号只结束 new，外层 `impl Builder` 还没结束。等下一段写完再编译。

<div class="mf-instruction">追加到 engine/graph.rs · 下一段写完再编译</div>

```rust
{{#include ../engine/graph.rs:22:45}}
```

注意登记时 `Transport` 和 `Transform` 都返回 Transport。在这个教学实现里它们是同一个转发动作的两个可用名字。Reorder 需要初始化 next 和缓存，所以调用了 default。

## 把一条登记信息写进表

继续追加到文件末尾。

<div class="mf-instruction">追加到 engine/graph.rs</div>

```rust
{{#include ../engine/graph.rs:47:74}}
```

执行 `cargo check --lib`。现在从 `register("Transport", &["inp"], &["out"], ...)` 出发，逐项追踪它们去哪儿了。

1. `ty: &str` 是临时借来的一段名字。写入表时用 `ty.into()` 得到表自己持有的 String。
2. `inputs: &[&str]` 表示借来一串名字，各个名字也是借来的文字。`iter()` 逐项看，`map` 把每项变成 String，`collect()` 收进新的列表。输出端用同一套操作。
3. `create` 要在函数返回后仍可调用，所以注册表用 Box 保存它。`'static` 约束这里的闭包不能依赖寿命太短的外部借用。闭包可以用 move 带走自己拥有的数据，等工厂释放时一起清理。
4. 最后的 `self` 把更新后的构建器还给调用者。整个登记过程中还没有启动任务，创建节点的闭包也还没有被调用。

## 读懂连续的点号

register 按值接收 mut self，修改表后返回自己。于是可以把上一步返回的 Builder 紧接着交给下一次 register。template 和 template_file 同样返回构建器，后者可能读文件失败，所以还包了一层 Result。Default 也走 new，两个入口都能用内置节点。

练习时在 examples/config.rs 的 main 里临时加入下面一行，再执行 `cargo run --example config`。

<div class="mf-instruction">临时插入 examples/config.rs 的 main 开头</div>

```rust
let _builder = mini_flow::Builder::new().template_file("flows/basic.toml")?;
```

把文件名改错会在读文件时失败。文件名正确但内容写错，要等 build 解析时才会被发现。删掉临时一行。这里同名 register 后一次会覆盖前一次，给自己的节点取独立名称可以避免意外替换。
