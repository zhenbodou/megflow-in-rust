# Actor 如何反复工作

<details>
<summary>跳到这一页才开始写？展开领取前面已经写好的部分</summary>

下载[本章开始前的工程 04](downloads/lesson-04.zip)，按[练习包说明](checkpoints.md)打开。已经跟着写到这里的读者，继续用自己的文件即可。

</details>

刚才的 Step 接收一个整数并直接返回结果。现在把它接到前面写的通道上。以后会有几十种节点，它们都需要准备、反复处理、最后收尾。我们把公共循环写一次，每个具体节点只交出自己的那一步。

## 约定节点接口

在 engine/actor.rs 末尾追加下面这段。

<div class="mf-instruction">追加到 engine/actor.rs</div>

```rust
{{#include ../engine/actor.rs:43:59}}
```

Ports 是两本按名字查询的通讯录。输入端拿到 Receiver，输出端拿到 Sender。`HashMap<String, Receiver>` 里的 String 就是将来配置中的 inp、a 或 b。

trait 是一组约定。实现 Actor 的类型必须给出 exec。initialize 和 finalize 有默认实现，暂时什么也不做。&mut self 意味着节点可以把上次运行的状态保留到下一次。&Ports 只借用通讯录，发送和接收动作本身不要求改动表里的键。

### 先找三个动词

| 名字 | 什么时候会被调用 | 具体能做什么 |
|---|---|---|
| `initialize` | 开工前一次 | 把计数器设好，或者打开需要的文件 |
| `exec` | 每次轮到它工作时 | 收信、处理、交给下一位 |
| `finalize` | 正常收工时一次 | 打印今天的统计结果 |

`exec` 返回的 `Result<bool>` 容易看反。最外面那层表示这一步有没有出错。里面的 true 或 false 只回答“还要再来一轮吗”。即使是 `Ok(false)`，这一步也成功了，只是工位准备收工。

### 第一次用 HashMap，先试着查个名字

把它想成一本词典，左边是名字，右边是这个名字对应的值。`insert` 添加或替换，`get` 借来看一下，`remove` 把值从词典里取走。下面是独立小实验，想试时临时新建 `examples/lookup.rs` 并运行 `cargo run --example lookup`。不需要把它放进 actor.rs。

<div class="mf-instruction">可选 · 单独新建 examples/lookup.rs</div>

```rust
use std::collections::HashMap;

fn main() {
    let mut ports = HashMap::new();
    assert_eq!(ports.insert("inp", 7), None);
    assert_eq!(ports.get("inp"), Some(&7));
    assert_eq!(ports.insert("inp", 8), Some(7));
    assert_eq!(ports.remove("inp"), Some(8));
    assert_eq!(ports.get("inp"), None);
}
```

这个程序不打印东西，正常退出就是五个断言全对。注意第三个断言，插入 8 时返回了旧值 7。以后检查“同一个端口是不是接了两次”，用的正是这个返回值。实际的 Ports 把示例里的整数换成了通道端点。

### 为什么是 `Box<dyn Actor>`

Transport 没有字段，Reorder 会带一个缓存，它们占的空间不同。Box 把具体实例放在堆上，dyn Actor 允许通过同一个接口调用两种实例。async_trait 帮我们把异步方法转换成可以通过这种对象调用的形式。trait 定义和具体 impl 都要写这个属性。

## 写出让工位持续工作的循环

追加到 `engine/actor.rs` 末尾，运行 `cargo check --lib`。

<div class="mf-instruction">追加到 engine/actor.rs</div>

```rust
{{#include ../engine/actor.rs:61:73}}
```

`actor` 放在 loop 外，执行完一次 exec 它还在。`continue` 回到循环顶部，`return` 离开整个 drive。`let _ = ...` 在错误分支里表示仍然尝试收尾，但不拿清理错误替换最初的错误。

### 把 drive 当成值班表读

| 当前返回值 | 框架动作 |
|---|---|
| initialize 返回错误 | 直接退出，尚未开始工作 |
| exec 返回 Ok(true) | 继续下一轮 |
| exec 返回 Ok(false) | 执行 finalize 并返回它的结果 |
| exec 返回 Err | 尝试收尾，优先返回原来的错误 |

任务被强制取消或发生 panic 时不能保证异步 finalize 被执行。把必须释放的同步资源交给 Rust 所有权和 Drop 管理。另一个坑是永远立即返回 Ok(true) 而没有等待，这会造成空转。

## 实现第一个具体节点

在 engine/lib.rs 追加下面两行。

<div class="mf-instruction">追加到 engine/lib.rs</div>

```rust
mod builtin;
pub use builtin::*;
```

新建 engine/builtin.rs，先写开头和 Transport。还没用到的导入在下一章会用上。

<div class="mf-instruction">新建 engine/builtin.rs</div>

```rust
{{#include ../engine/builtin.rs:1:4}}
{{#include ../engine/builtin.rs:transport}}
```

let Some(msg) = ... else 表示“有信就取名 msg，没有就退出”。如果没有这句退出，关闭后的空通道会立即返回 None，循环又会继续，白白消耗 CPU。

现在新建 examples/actor.rs，亲手接两条线。

<div class="mf-instruction">新建 examples/actor.rs</div>

```rust
{{#include ../examples/actor.rs}}
```

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
外面的 input ──→ rx [Transport] tx ──→ 外面的 output
                    inp        out
```

执行 `cargo run --example actor`，应该打印 16。顺着箭头看，图的 input 是发送端，节点的 inp 是接收端，这一对来自第一次 bounded。第二次 bounded 产生的 tx 和 output 也是一对。

### 第一次手动跟完整个生命周期

| 走到哪里 | 第一条通道 | 第二条通道 | 下一步 |
|---|---|---|---|
| send 完成，input 已关闭 | 有一封 16 | 空 | 进入 drive |
| 第一次 exec | 取走 16 | 放入 16 | 返回 true |
| 第二次 exec | 已关闭又为空 | 仍有 16 | 返回 false |
| finalize 完成 | 空 | 发送端随 Ports 释放 | drive 返回 |
| main 读取 output | 空 | 取出 16 | 打印后结束 |

这里很容易漏掉**第二次 exec**。第一次只知道自己成功处理了一封消息，必须再读一次才能确认上游确实结束。

**这次为什么可以先发后收？** 恰好只有一条消息，两只容量为 1 的队列分别够用。input.close() 让第二轮 exec 能够结束。以后处理多条消息要改用并发收发。

**动手试错**　把示例中的 inp 拼成 in，观察方括号索引找不到键时的 panic。恢复后继续。图构建器能检查配置与注册声明是否匹配。节点代码里的字符串是否和声明一致，还需要我们自己验证。
