# async 和 await 到底在等什么

> 新建 `examples/pause.rs`。这次只做一次乘法。猜一猜，是先打印“开始计算”，还是先打印“已创建工作”？

<div class="mf-instruction">新建 examples/pause.rs</div>

```rust
{{#include ../examples/pause.rs}}
```

执行 `cargo run --example pause`，再看答案。

<details>
<summary>展开真实的打印顺序</summary>

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
已创建工作
开始计算 3 × 2
结果是 6
```

`let work = double(3);` 得到了一个尚待执行的计算。执行到 `work.await`，里面的打印语句才有机会运行。

</details>

## 做一次只改两处的对照实验

把 `async fn double` 改成 `fn double`。函数里的其他代码保持原样。再把 `let answer = work.await;` 改成 `let answer = work;`。保留 main 上面的属性和 main 自己的 async。运行同一条命令。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
开始计算 3 × 2
已创建工作
结果是 6
```

普通函数在被调用时就开始计算。调用异步函数会先得到一个叫 **Future** 的值，你可以把它理解成一份“将来能给出答案的工作”。原例的 work 是这份工作，修改后的 work 已经是整数 6。把代码改回第一版。

## 那到底是谁让它往前走？

`#[tokio::main]` 帮我们建立一个运行时，让它来推进异步的 main。main 等到 double 时，运行时会尝试继续推进这份工作。乘法马上能完成，所以这次 await 并不需要暂停。

换个场景，假设工作是“把下一张图片放进一个已满的格子”。现在完成不了，就记录下等候者，把执行机会让给其他能推进的任务。等格子空了，等候者可以被唤醒，继续尝试。这样省去了自己写一个不停检查格子的死循环。

| 代码里看到的形式 | 谁能先往前走 | 适用场景 |
|---|---|---|
| `let a = read().await;` 再调用另一个函数 | 先得到 a，下一句才执行 | 先读一张图，再算它的亮度 |
| `tokio::join!(a, b)` | 同一个任务交替推进两份工作，等双方都结束 | 一边发一边收 |
| `tokio::try_join!(a, b)` | 同样一起推进，遇到一个 Err 就提前返回 | 一边出错，另一边也不必继续 |
| `tokio::spawn(work)` | 把工作交给运行时独立调度，返回一个等待结果的句柄 | 让不同节点各自运行 |

后三行只是阅读提示，下一章才动手写。`join!` 不需要两颗 CPU 才能让两件事交替进行。反过来，写了 async 也不会让一大段不让出执行机会的计算自动加速。

## 把 move 和 await 分开记

在原例里，试着只把 `let work = double(3);` 替换成下面两行。

<div class="mf-instruction">可选 · 只替换 main 里创建 work 的一行</div>

```rust
let numbers = vec![3_u32];
let work = async move { double(numbers[0]).await };
```

`move` 决定这份工作带走哪些值，`await` 决定当前代码在哪里等结果。把 `println!("{numbers:?}");` 插到创建 work 之后试试。向量已经交出，编译器会提示移动后又借用。删掉临时打印并恢复原例。

**接下来想一想**　如果先让发件人把所有照片都放完，再让收件人去拿，而桌上只能放一张，会卡在哪一句？[下一章](channel.md)可以逐步操作这个过程。
