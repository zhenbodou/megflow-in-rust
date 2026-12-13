# 分阶段练习包

**忘了昨天写到哪儿，或漏了一段代码？** 这里每份压缩包都是一个独立的 Rust 工程，内容停在某个教学步骤。只取最接近你进度的一份就够了。想从第一行开始手写的读者可以跳过本页。

## 先选一个地方继续

表里的“从这里继续”指练习包准备好之后，**你接下来要写的内容**。例如 08 装好了接线器，尚未替你完成子图展开。

| 选择一份下载 | 包里已经有什么 | 从这里继续 | 先执行这条命令验证 |
|---|---|---|---|
| [01 · 起步](downloads/lesson-01.zip) | 三个入门例子，Cargo 配置，空的库入口 | [准备工程的第三步](setup.md#check) | `cargo run --example hello` |
| [02 · 准备写库](downloads/lesson-02.zip) | 所有前置 Rust 练习 | [写第一封消息](nodes.md) | `cargo run --example lamp` |
| [03 · 已有信封](downloads/lesson-03.zip) | 信封和异步入门 | [实现有界通道](channel.md) | `cargo run --example message` |
| [04 · 已有通道](downloads/lesson-04.zip) | 发送端、接收端和同步工位 | [写 Actor 的循环](line.md) | `cargo run --example channel` |
| [05 · 已有内置节点](downloads/lesson-05.zip) | 搬运、重排、分发与广播 | [手工连接两个节点](relay.md) | `cargo run --example order` |
| [06 · 已能读取图纸](downloads/lesson-06.zip) | TOML 解析和小工厂练习 | [建立注册表](registry.md) | `cargo run --example config` |
| [07 · 已能启动任务](downloads/lesson-07.zip) | 工厂、任务和配对练习 | [实现接线器](plan.md) | `cargo run --example pairs` |
| [08 · 已有接线器](downloads/lesson-08.zip) | 接线器和单条连线的测试 | [检查环与展开子图](expand.md) | `cargo test --lib one_wire` |
| [09 · 库已完整](downloads/lesson-09.zip) | 静态图运行库和 basic.toml | [第一次运行整张图](graph.md) | `cargo test --lib one_wire` |
| [10 · 完整参考工程](downloads/lesson-10.zip) | 所有主线示例、图纸与测试 | [复习相机的两条分支](camera.md) | `cargo test` |

## 怎么用？以第 05 份为例

1. 点击表里的“05 · 已有内置节点”。如果你直接打开的是离线网页，也可以去电子书所在的 `book/downloads` 文件夹，找到 `lesson-05.zip`。
2. 在访达里双击压缩包解压。**把它放在原练习旁边，保留自己写的文件。** 不必把两份工程混到同一个文件夹。
3. 在 VS Code 点“文件 → 打开文件夹…”，打开能直接看到 Cargo.toml 的 `lesson-05`。如果还得点进一层才看见 Cargo.toml，就选里面那层。
4. 新建终端，输入 `pwd` 和 `ls`。这里用 lesson-05 代替原先的 practice。书里所有相对路径保持不变，例如 `examples/two_nodes.rs` 仍在当前工程的 examples 里。
5. 执行 `cargo run --example order`。最后三行的数字依次是 10、11、12，说明可以继续[手接两个节点](relay.md)。

## 我还是想用自己写的代码

可以只把练习包当作答案查看。比如怀疑自己的接线器漏掉一行，分别打开自己和 08 里面的 `engine/graph.rs`。先找同一个函数名，例如 `fn take`，再从这一段开始比较。行号、空行和注释不同不影响程序行为。

包里有 Rust 源码、配置和依赖版本记录。首次编译仍需要电脑具备 Rust 和相应依赖，未缓存时需要联网。中途的版本可能提示某些导入还没用上，这是后面的章节才会用到的内容。看到 `error` 则要先[查清原因](help.md)。正文中单独试过就删的临时改动没有放进包里。
