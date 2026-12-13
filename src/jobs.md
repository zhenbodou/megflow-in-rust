# 任务启动、退出和报错

先想清楚构建和运行的分界。图纸还没验证完时，任何一个节点都不应该开始消费数据。于是我们把准备好的实例和端口先存起来，用户拿好图的输入输出之后，再启动全部任务。

## 在 engine/graph.rs 末尾追加

<div class="mf-instruction">追加到 engine/graph.rs</div>

```rust
{{#include ../engine/graph.rs:78:99}}
```

执行 `cargo check --lib`。

### 从最底下的一次处理往上看

先假设节点 a 从队列拿到一封信。你能在文件中找到以下几个名字吗？它们负责的范围从小到大。

| 范围 | 代码 | 正常情况下，处理三封信会发生什么 |
|---|---|---|
| 一次工作 | `Transport::exec` | 转发三次，最后再接收一次看见关闭 |
| 一个工位的全部工作 | `drive` | 一个实例运行一次循环，等它收尾后才返回 |
| 一份待办工作 | `Job::run` | 这一份工作调用 drive，出错时加上工位名 |
| 整张图 | `Graph::start` | 稍后要写，负责启动所有工作、等大家结束 |

假设这里就一个 Transport 实例，且没有中途错误。当你在终端只看到三行打印时，别忘了最后那次看见关闭的调用并不打印数据。

### 一份 Job 有两种形态

enum 让一个值在几种形态里选一种。Node 带名字、具体实例和端口，调用前面写过的 drive。with_context 会给底层错误补上节点位置，例如“节点 b#0”下面再跟着“缺少序号 1”。Broadcast 是接线时自动补上的任务，从一个接收端读一条，对所有独立出口各发一次。

## 让调用者先拿到两端

仍然在 `engine/graph.rs` 末尾追加。注意 `impl Graph` 的大括号还需下一段补齐。

<div class="mf-instruction">追加到 engine/graph.rs · 下一段写完再编译</div>

```rust
{{#include ../engine/graph.rs:101:114}}
```

图和单个工位看待同一根线的角度相反。外面的人要往图里**放**，所以 `graph.input` 拿到 Sender。外面的人要从图里**取**，所以 `graph.output` 拿到 Receiver。若这一步看反了，回想一下是谁在调用 send。

### 为什么取端口要 remove

想象图里有一个发送端，调用方又拿到一个克隆。调用方发完数据释放自己的副本，图里如果还留着另一个发送端，消费者就不知道何时结束。remove 把句柄从表里拿走并交给用户，重复取同一个名字会得到 None。需要多个生产者时，由调用方明确地 clone。启动前取好要使用的端口，未取的端口会随图的剩余部分释放。

## 统一启动，等待所有任务结束

在刚才的 `impl Graph` 里面继续追加。最后一个大括号结束整个 impl。

<div class="mf-instruction">追加到 engine/graph.rs</div>

```rust
{{#include ../engine/graph.rs:116:128}}
```

执行 `cargo check --lib`。现在只追踪一个任务。比如 `Job::Node` 交给 `tasks.spawn` 后，运行时执行它的 run，随后调用前面写的 drive。drive 反复调用 exec。等这个工位结束，join_next 才能取回它的结果。

### 为什么 start 消耗 self

图的实例要归后台任务所有，不能再由调用方拿同一套实例启动第二遍。外层 spawn 立即返回一个 JoinHandle，调用者可以一边喂数据一边等。内层 JoinSet 管理每个工作任务，join_next 按完成顺序取出结果。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
done
├─ Err(JoinError)          某个任务 panic 或遭取消
└─ Ok
   ├─ Err(处理错误)         例如消息类型不匹配
   └─ Ok(())               正常退出
```

done?? 的第一个问号拆开任务层，第二个拆开业务层。任意一层失败都会离开这个函数，局部 JoinSet 被销毁，剩余工作任务随之被请求取消。丢弃外层 JoinHandle 本身只会让任务脱离调用方，所以示例都明确等待 handle。

**想一想**　如果用户还没有开始读取输出就先等待 handle，容量为 1 的出口收到第二条时会怎样？发送卡住，节点无法结束，handle 也就等不到。这解释了后面为什么要一起推进生产、消费与等待。

## 在还没有接线器时先试一次

临时新建 `examples/empty.rs`，执行 `cargo run --example empty`。这是一张专门用来观察启动过程的空图，绕过了 Builder。

<div class="mf-instruction">可选 · 单独新建 examples/empty.rs</div>

```rust
use mini_flow::Graph;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut graph = Graph::default();
    assert!(graph.input("in").is_none());
    let handle = graph.start();
    let result = handle.await?;
    result?;
    println!("没有待完成的任务");
    Ok(())
}
```

为什么立刻打印“没有待完成的任务”？jobs 里一个任务也没有，join_next 第一次就给出 None，循环没有进入。故意把 `let handle = graph.start();` 连写两次，第二次会因为图已经被移走而编译失败。删掉重复那行。这份小实验可以留着。

这里把 `handle.await??;` 分成了两行。第一行回答“等待这个后台任务本身成功了吗”，第二行回答“运行图成功了吗”。这和前面学习 Result 时拆掉一层的过程一样，只是做了两次。
