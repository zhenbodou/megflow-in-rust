# 有界通道与背压

<details>
<summary>跳到这一页才开始写？展开领取前面已经写好的部分</summary>

下载[本章开始前的工程 03](downloads/lesson-03.zip)，按[练习包说明](checkpoints.md)打开。已经跟着写到这里的读者，继续用自己的文件即可。

</details>

先在桌上想象一个只能放一张照片的格子。摄影师放好第一张，第二张要等同事拿走第一张才能放。下游来不及处理时，上游会跟着慢下来，这个现象叫背压。

## 先把自己当成队列

按编号逐个点下面的步骤，也可以用 Tab 聚焦选项后用方向键切换。这个图只演示两条消息。读到第二步时，先别急着往下点，想一下数字 2 现在究竟在哪儿。

{{#include ../theme/steps/queue.html}}

把上面的两个角色记成 `tx` 和 `rx`。`tx` 是用来发送的那一端，`rx` 是用来接收的那一端。队列是它们中间共用的格子。

## 把下一步交给你决定

{{#include ../theme/steps/play-queue.html}}

试着依次点“放、放、取、关、取、取”。第二次放的时候，发件人正在等；第一次取走腾出空间，它才完成投递。最后两次取，一次读到最后一封，一次读到结束。

这个练习为了让你操作，按下一次代表走完一个小步骤。发送没完成时，模拟的同一个发件人无法再执行下一条命令，所以按钮暂时变灰。空队列上点击取信会提示需要等待，不会真的让网页停住。真实代码的等待交给下面的 await 完成。

## 第一步，创建一对端点

在 engine/lib.rs 末尾追加这两行。

<div class="mf-instruction">追加到 engine/lib.rs</div>

```rust
mod actor;
pub use actor::*;
```

新建 engine/actor.rs，先写下面这一部分。async_trait 和 HashMap 到[节点循环](line.md)才用到，暂时的 unused import 警告可以保留。

<div class="mf-instruction">新建 engine/actor.rs</div>

```rust
{{#include ../engine/actor.rs:1:4}}
{{#include ../engine/actor.rs:7:15}}
```

执行 `cargo check --lib`。这里的 Sender(...) 是只有一个匿名字段的结构体，self.0 访问包起来的底层通道。把字段保持私有，外部就必须通过我们提供的方法通信。直接调用 bounded 时 cap 要大于零，后面读取配置时会先验证它。

## 第二步，实现发送端

继续追加到 `engine/actor.rs`。

<div class="mf-instruction">追加到 engine/actor.rs</div>

```rust
{{#include ../engine/actor.rs:17:29}}
```

试着把 `tx.send(Envelope::new(7_u32)).await` 代进去。此时 T 是 u32，第一步调用 seal 包好数字，第二步调用 send_any，第三步才轮到底层的 `self.0.send` 尝试放入队列。

队满时会等。所有接收者都离开了，等待也不会再有结果，发送返回错误。`context` 在这里标出“下游已关闭”。这和“下游很慢”要分开处理。

## 第三步，实现接收端

继续追加，然后运行 `cargo check --lib`。

<div class="mf-instruction">追加到 engine/actor.rs</div>

```rust
{{#include ../engine/actor.rs:31:39}}
```

`recv_any` 中的 `.ok()` 把底层接收的成功值装进 Some，关门并取空时的接收错误变成 None。一个空着但还开着的队列会停在 await 等待，不会提前给出 None。

### 为什么需要两套收发方法

处理像素的节点知道自己要 `Vec<u8>`，所以用 `recv::<Vec<u8>>()`。负责转发或重排的节点只看信封编号，用 recv_any 可以省去拆开再封装的过程。已经封装过的消息应搭配 send_any，再用 send 会额外套一层共享指针，导致下游按原类型取回时失败。

### 把最长的那一行拆开

recv 的返回值从外往内读。Result 表示类型核对可能失败，Option 表示通道可能结束，Envelope 里是共享的 T。把 transpose 前后的三种情况写出来就很直观。

| 收到的情况 | 调用 map 之后 | transpose 之后 |
|---|---|---|
| 正好是需要的类型 | Some(Ok(信封)) | Ok(Some(信封)) |
| 队列已空且发送端关闭 | None | Ok(None) |
| 类型不对 | Some(Err(原因)) | Err(原因) |

这样调用者只需要先用 `?` 处理错误，再判断还有没有下一封信。这里的 map 属于 Option，它只在有信时尝试拆封。`Envelope::map` 则是[信封章节](nodes.md)给信封本身写的方法。方法名相同，要看左边的对象是谁。

<details>
<summary>还是看不懂 transpose？展开成一个 match</summary>

把 recv 方法体里最长的那一行换成下方代码，可以得到相同结果。两种写法保留一种即可。

<div class="mf-instruction">可选 · 替换 recv 的方法体</div>

```rust
match self.recv_any().await {
    None => Ok(None),
    Some(sealed) => {
        let message = sealed.typed::<T>()?;
        Ok(Some(message))
    }
}
```

先判断有没有消息，再尝试核对消息类型。核对失败，问号直接把错误交给外层。这正好对应[三种结果](outcome.md)。

</details>

## 让两个任务互相等一次

新建 examples/channel.rs。

<div class="mf-instruction">新建 examples/channel.rs</div>

```rust
{{#include ../examples/channel.rs}}
```

运行 `cargo run --example channel`，观察其中一段。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
准备放 2
取出 1
已放入 2
```

tokio::main 准备了执行异步代码的运行时。async move 定义一份尚待执行的工作，把用到的端点移入其中。执行到 await 时，如果当前操作无法完成，运行时有机会去推进另一份工作。try_join! 会一起推进两份工作，任何一边返回错误就提前返回。anyhow::Ok(()) 帮编译器确定错误类型，() 表示成功时没有额外结果。

逐步跟踪容量为 1 的情况。第一次 send 能完成，第二次发现格子已满。消费者 recv 取走第一项，第二次 send 才能成功。打印的具体交错会受调度影响，但第二次成功入队之前一定有一次取走。

**关门还有存货怎么办？** close 表示不再接受新消息，已入队的仍可取走。所有发送端都被销毁也会自然关闭。只要还留着一个没有关闭的发送端副本，接收端取空之后就可能永远等待。

**练习**　将容量改成 3，再把 try_join! 一行临时换成 `producer.await?; consumer.await?;`。三条刚好放得下。容量改回 1 时，生产者会卡在第二条，消费者还没机会启动。用 Ctrl+C 停止，再恢复原文件。
