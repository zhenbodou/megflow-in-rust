# 测试、故障与定位

在练习工程根目录 `practice` 执行 `cargo test` 时，Cargo 会找到 tests 目录下的集成测试。它们像普通用户一样从 mini_flow 导入公开接口。[接线时](plan.md)写在 graph.rs 里的 one_wire 是单元测试，能看到模块内部的 Wiring。两种都要保留。

## 先读懂一条测试报告

在还没新建测试文件之前，执行 `cargo test --lib one_wire`。找包含 `test result` 的一行。`1 passed` 表示真正跑过而且通过了一项，`0 failed` 表示没有失败。命令正常退出但显示 `0 passed` 时，要留意是不是把过滤用的测试名拼错了。

打开上次的 one_wire，临时将 `assert_eq!(*item.msg, 16)` 改成 `assert_eq!(*item.msg, 17)`。再运行同一条命令，找到下面这两个数字。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
 left: 16
right: 17
```

左侧是断言第一个参数的值，这里是实际读到的 16。右侧是第二个参数的值，这里是我们故意写错的预期。恢复成 16，再看到 1 passed，说明你知道如何让这个测试报告错误了。

## 先测不需要启动任务的错误

新建 tests/runtime.rs，写入下方内容。这里的 r#"..."# 是原始字符串，可以直接包含 TOML 的双引号。ROUTE 稍后用于路由测试。

<div class="mf-instruction">新建 tests/runtime.rs</div>

```rust
{{#include ../tests/runtime.rs:1:34}}
```

执行 `cargo test --test runtime bad_config`。每次从同一份好图纸出发，只改坏一处。build().err() 取出错误，若本应失败的配置居然通过，unwrap 就会让测试变红。contains 进一步检查失败原因，防止碰巧因别的问题报错。

## 验证背压、关闭、并发与重排

继续追加以下代码。

<div class="mf-instruction">追加到 tests/runtime.rs</div>

```rust
{{#include ../tests/runtime.rs:35:48}}
```

运行 `cargo test --test runtime backpressure_and_close`。这里没有接收者在主动读，队列也已填满。第二次 send 只能等待。`timeout` 限制等待时间，所以本测试**期望的正是超时**。如果现在把容量改成 2，第二条就能放进去，超时断言反而会失败。

再追加一个辅助函数，让多条测试复用同一套收发流程。

<div class="mf-instruction">追加到 tests/runtime.rs</div>

```rust
{{#include ../tests/runtime.rs:50:74}}
```

`batch` 并不是一项测试，它自己没有测试属性。它把参数中的数字依次装进信封，把图的输出收集成列表，是 [graph 示例](graph.md)去掉打印后的写法。返回类型里的列表让我们可以一次比较内容、长度和顺序。

最后补上真正调用它的两项测试。

<div class="mf-instruction">追加到 tests/runtime.rs</div>

```rust
{{#include ../tests/runtime.rs:76:93}}
```

执行 `cargo test --test runtime cloned_reorder`。把结果和预期逐项比对，丢一条、多一条或次序错误都会失败。

- 第一项测试先塞满队列，没有安排读者。第二次发送应该等到超时。超时取消的是这次等待，已经放进去的 7 仍能在关闭后取出。
- batch 的 send 离开作用域会自动释放最后一个 tx。这里故意省略 close，用来验证另一条收尾路径。
- 把 100 个序号倒着发，重排节点通常会积累大量消息，直到 0 到达才有机会开始输出。两个副本的完成顺序不固定。三秒的限制帮助发现永远等不到结束的问题。
- 空输入、重复序号和缺口分别走不同分支。错误最外层是节点名，格式化时用 {e:#} 把原因链一并展开。

## 验证路由、广播和合并

在文件末尾追加最后两项。

<div class="mf-instruction">追加到 tests/runtime.rs</div>

```rust
{{#include ../tests/runtime.rs:95:114}}
```

`timeout(..., task).await???;` 为什么有三个问号？从左向右依次排除三种失败。第一层是超过两秒，第二层是等待任务时任务本身出错，第三层是图内部返回业务错误。只有这三层都正常，才继续检查两个出口。

再追加下面的合并测试。先试着自己推算 `for _ in 0..2` 为什么循环两遍。

<div class="mf-instruction">追加到 tests/runtime.rs</div>

```rust
{{#include ../tests/runtime.rs:116:}}
```

routes 只更换类型名。地址是 1 时，Demux 只送 b，Bcast 还要送 a。测试只发一条，每个出口能缓存一条，因此可以先等任务完成。merge 做相反方向的检查，广播后两个发送者共用一个图出口，应该读到两个 7，最后才收到关闭。

在练习目录运行以下命令。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
cargo test
cargo fmt
cargo clippy --all-targets
```

预期单元测试 1 项和集成测试 6 项通过。`cargo fmt` 会重新排版，之后练习代码的行号可能和成品略有不同。若你的测试模块放在其他实现前，Clippy 可能建议把测试移到文件末尾。

## 程序不退出时从哪里查

| 现象 | 先做什么 |
|---|---|
| 一条都没有 | 核对入口名、消息类型、是否调用 start，检查有没有先等待 handle |
| 只有开头几条 | 检查是否遗漏消费某个分支，把发送前后和接收后分别打印出来 |
| 数据完整但程序不结束 | 找还活着的发送端副本，显式关闭入口 |
| 某个节点报下游已关闭 | 顺着下游查最先退出的任务，确认调用者没有提前丢掉输出端 |
| Reorder 一直不发 | 打印 partial_id，检查是否从 0 开始、是否跳号 |
| 图能启动但节点崩溃 | 检查 register 声明和 Actor 中方括号使用的端口名是否一致 |

**最后一次故障注入**　把 Reorder 的 while let 改成 if let，再运行 `cargo test cloned_reorder`。通常会看到失败。要排除并发调度对演示的影响，也可以运行单实例的 `cargo run --example order`，输入顺序固定为 2、0、1。恢复后重新执行 cargo test。能让测试先失败再通过，说明你真正验证了那一处行为。
