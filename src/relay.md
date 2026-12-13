# 用三条通道把两个节点接起来

<details>
<summary>跳到这一页才开始写？展开领取前面已经写好的部分</summary>

下载[本章开始前的工程 05](downloads/lesson-05.zip)，按[练习包说明](checkpoints.md)打开。已经跟着写到这里的读者，继续用自己的文件即可。

</details>

> 新建 `examples/two_nodes.rs`。前面一次只接了一个节点，这次让两个节点配合。下一章会把本页开头的接线操作写成一张图纸。

## 在纸上画六个端点

我们的两个工位叫 a 和 b。a 原样转发一封信，b 按编号从小到大送出。两端还需要有人输入和输出。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
输入的人             a 转发                 b 重排              读结果的人
 input ───→ left_in    left_out ───→ right_in    right_out ───→ output
        ①                        ②                         ③
```

箭头①从外面到 a，②从 a 到 b，③从 b 到外面。每条箭头都要有一端负责放，一端负责取。总共三条通道、六个端点。请记住中间那一对 `left_out` 和 `right_in`，接下来所有自动接线的代码都可以用这对端点理解。

## 第一步，先配成对，再分给节点

新文件写入以下开头。四段代码合成一个文件，最后一段才会补上 main 的右大括号。

<div class="mf-instruction">新建 examples/two_nodes.rs · 第 1 段，共 4 段</div>

```rust
{{#include ../examples/two_nodes.rs:1:14}}
```

每次调用 `bounded(1)`，括号里左边的名字拿到发送端，右边的名字拿到接收端。对照着检查，六个名字有没有漏掉。

| 这一端 | 最后放到哪里 | 为什么 |
|---|---|---|
| input | 留给下面的 send | 需要从图外发信 |
| left_in | a 的 inp | a 从这里收 |
| left_out | a 的 out | a 把信投递到中间队列 |
| right_in | b 的 inp | b 从同一个中间队列读 |
| right_out | b 的 out | b 送出排好序的信 |
| output | 留给下面的 read | 要从图外拿到结果 |

两个节点都叫自己的输入 inp，它们各有一份 Ports，所以不会互相覆盖。等到用一张表同时描述两个节点时，我们才需要加上 a 或 b 来区分。

## 第二步，安排一个发件人

<div class="mf-instruction">追加到 examples/two_nodes.rs · 第 2 段</div>

```rust
{{#include ../examples/two_nodes.rs:16:24}}
```

`10_u64 + id` 给编号 2 装入数字 12，给 0 装入 10，给 1 装入 11。把编号和内容故意设成不同的数，方便检查排序时有没有把信封和信弄混。这里创建了一份异步工作，还没有等它做完。

## 第三步，安排一个读者

<div class="mf-instruction">追加到 examples/two_nodes.rs · 第 3 段</div>

```rust
{{#include ../examples/two_nodes.rs:26:31}}
```

读者也只是先准备好。它不知道有几封信，每读到一条就打印，直到上游释放所有发送端且队列已空。注意它用的是 output，前面创建通道时最右边的那个名字。

## 第四步，同时推进四份工作

<div class="mf-instruction">追加到 examples/two_nodes.rs · 第 4 段</div>

```rust
{{#include ../examples/two_nodes.rs:33:}}
```

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cargo run --example two_nodes
```

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
Some(0) → 10
Some(1) → 11
Some(2) → 12
```

这次三条队列各自只有一个格子。四份工作一起推进，所以就算发件人正等空位，a 也能先把信取走。a 取完入口的消息就退出，持有的 left_out 随之释放。b 读完中间队列也退出，读者最终看到关闭。`try_join!` 让四份工作在同一任务里交替推进，这里并没有给每个工位创建一条独立线程。

## 只换掉一个工位

将 `drive(Box::<Reorder>::default(), b),` 这一行替换为 `drive(Box::new(Transport), b),`。其他代码都保留。保存并运行相同命令。

<details>
<summary>两次运行有何不同？</summary>

现在两个工位都只转发，每个工位只有一个实例，读出的序号就是 2、0、1，内容依次是 12、10、11。把这一行改回去，再运行一次确认输出恢复有序。这个实验能说明是谁改变了顺序。

</details>

最后回头看第一段。哪怕两个工位都只转发，也要写三行创建队列、四行放端点。如果多加十个工位，很容易把名字写错。下一步我们让框架来重复这些操作。
