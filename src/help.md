# 卡住时查这里

如果上一章还跑得动，这一章突然报错，先别重写整个工程。保留你的文件，找出从哪一步开始结果不同。下面所有命令默认从自己的 `practice` 目录执行。

## 我还在用 rustc，没有 Cargo.toml 怎么办？

前四课可以先不管 Cargo。先运行 `pwd` 确认末尾是 practice。接着用 `ls examples` 看是否已有 hello.rs。运行 `cat examples/hello.rs` 核对保存的内容，最后用 `rustc examples/hello.rs -o hello` 编译，确认成功再执行 `./hello`。需要检查 brightness 或 loops 时，把命令中的 hello 全部换成对应名字。

如果你用了[练习包](checkpoints.md)，自己的工程文件夹就叫 lesson-01、lesson-02 等，下面提到的 practice 都换成那个文件夹。

## 开始用 Cargo 之后，先判断问题在哪儿

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
pwd
ls
cargo check --lib
```

1. 路径末尾没有 practice？先切到练习工程。能看到 Cargo.toml 和 engine 才继续。
2. `cargo check --lib` 失败？这一步只检查库及其依赖。先找第一个 error 指向的文件与行号，检查本章该追加的各段是否完整。
3. 库通过了，示例还编译不过？例如正在学接线，运行 `cargo check --example actor`。只检查你已经创建过的示例。
4. 编译通过，运行后才失败？先看有没有打印 `Error` 或 `panicked`。如果一直没回到终端提示符，按 Ctrl+C 停止，读[等待排查表](check.md)。
5. 程序能结束但数值不对？先把输入缩到一条，比较消息的帧号与内容。测 Reorder 时用 0 开始的连续编号。

**保留自己的代码，对照成品。** 在写完信封章节后，可以在练习目录运行 `diff -u ../engine/envelope.rs engine/envelope.rs`。减号开头是成品里的行，加号开头是你写的行。空行、注释与排版差异通常无关紧要。文件还没学完时，成品中多出来的后半段可以暂时跳过。

<a id="offline"></a>

## 首次下载依赖不顺利

先分清 `rustc` 能否运行。若 `rustc --version` 已有版本，但 Cargo 在下载时超时，你仍然可以先完成[前三行](start.md)、[数字判断](numbers.md)和[循环](loops.md)。这些小程序只用 Rust 自带的工具。

若你是按书中步骤在成品目录里自建的 practice，`ls ../Cargo.lock` 能找到上一级的版本文件，**而自己的 practice 还没有 Cargo.lock**，可以复制那份版本记录。`-n` 会跳过已存在的目标文件。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cp -n ../Cargo.lock .
```

下载的分阶段练习包已经含有 Cargo.lock，跳过上面一行。接着试试只用本机已保存的依赖。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cargo check --locked --offline --lib
```

如果看到 `attempting to make an HTTP request` 或没有匹配的 package，说明当前机器的本地缓存不够。联网后在练习目录执行 `cargo check --lib`。不要删除自己的源文件或把整个工程重新建一遍。

## 看到英文错误先看哪个词

| 看到的关键词 | 通俗意思 | 第一个检查动作 |
|---|---|---|
| `could not find Cargo.toml` | Cargo 不知道要编译谁 | 执行 `pwd`，回到 practice |
| `no example target` | 没有这个示例 | `ls examples`，命令只写文件名，省去 .rs |
| `unclosed delimiter` | 有一对括号没有合上 | 先确认本节是不是只让你写了半个 impl，再看缩进 |
| `E0583` / `file not found for module` | 声明了模块却没对应文件 | `mod actor;` 对应 `engine/actor.rs` |
| `unresolved import` | 找不到导入的名字 | 检查 lib.rs 有没有 `pub use actor::*;`，同时检查类型是否为 pub |
| `E0308` / `mismatched types` | 期待的类型与实际不同 | 对照 expected 和 found。若得到 ()，检查函数最后是不是多了分号 |
| `E0382` / `moved value` | 先交出去，后来又想用 | 找到第一次移动的位置，决定该借用、转交还是共享，[回顾所有权](ownership.md) |
| `E0502` / `also borrowed` | 借用时间重叠了 | 找到旧引用最后使用的那一行，再安排修改 |
| `E0596` / `as mutable` | 需要可变借用 | 调用 info_mut 或 graph.input 的变量是否声明成 `let mut` |
| `no method named context` | 缺少提供该方法的 trait | 检查所在文件的 `use anyhow::Context;` |
| `No such file or directory` | 运行时相对路径不对 | `ls flows`，确认实际从练习根目录运行 |
| `消息类型不匹配` | 信里的具体类型与读取要求不同 | 对比 `7_u32` 和 `recv::<u32>()`，还要看是否对 Sealed 重复调用 send |

### 一次完整的排错示范

在完成[信封](nodes.md)后，找到 examples/message.rs 的 `20_u8`，临时删掉 `_u8`。依次运行下面两行。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
cargo check --example message
cargo run --example message
```

第一行成功，第二行在拆信时失败。这透露了一个重要线索。编译器确认两端的写法各自合法，具体内容到运行时才核对。把这次传输分成三站看。

| 站点 | 你以为的类型 | 这一次的实际类型 |
|---|---|---|
| 创建向量 | `Vec<u8>` | 没有其他类型约束，默认推断为 `Vec<i32>` |
| 封装 | `Sealed` | `Sealed`，内部保留原来的具体类型 |
| 接收 | 想读取 `Vec<u8>` | 与里面存的 `Vec<i32>` 对不上 |

恢复 `20_u8`。再次执行第二条命令，应该打印 `Some(0) [20, 40]`。同样的办法可以检查相机案例，分别写出发出的类型、通道传的形式、接收方要求的类型。

## Rust 符号随查

| 代码 | 读成一句话 | 去哪里动手 |
|---|---|---|
| `&x`、`&mut x`、`*x` | 借来看、独占地借来改、通过指针或引用取得里面的值 | [所有权](ownership.md) |
| `Type::new()`、`item.method()` | 通过类型创建一个值，拿着具体值调用方法 | [小包裹](parcel.md) |
| `Self`、`self`、`&self` | 当前类型、接手当前实例、临时借用当前实例 | [小包裹](parcel.md) |
| `<T>`、`::<u64>` | 留出类型位置、在调用时明确选用 u64 | [两次换内容](parcel.md) |
| `?`、`??` | 成功继续，失败提前返回。两层结果就拆两次 | [结果](outcome.md)、[任务](jobs.md) |
| `()`、`Ok(())` | 空元组、操作成功且没有额外结果要交回 | [通道](channel.md) |
| `=>`、`_` | 匹配到左边就执行右边、这个位置的具体值不关心 | [结果](outcome.md) |
| `.await`、`async move` | 等待工作完成、创建一份能带走所用值的工作 | [异步](pause.md) |
| `Box<dyn Actor>` | 拥有一个能按 Actor 约定工作的实例 | [两种工位](actions.md) |
| `#[derive(...)]` | 请编译器或宏生成一段常用实现 | [配置信息](config.md) |

## 同一个词出现在不同位置

| 你可能混在一起的词 | 区别 |
|---|---|
| `main` | Rust 的 main 是程序入口。TOML 的 main 是要启动的图名 |
| `name` 和 `ty` | name 是这一个工位叫什么，ty 决定用哪个工厂或哪张子图 |
| `in` 和 `inp` | in 是 basic 图给外部的名字，inp 是内部节点的端口名。两者由配置对应 |
| `clone()` 和 `cloned = 2` | 前者是 Rust 方法，具体复制什么由类型决定。后者让框架建两个工作实例 |
| `cap` 和 `cloned` | cap 决定能暂存几条，cloned 决定建几个工位 |
| `None` 和 `Err` | 在接收接口里，前者表示通道关闭且读空，后者表示读到了无法按要求还原的内容 |
| `build` 和 `start` | 前者读图纸、检查、分配，后者才启动实际工作 |
| `map` | 信封的 map 替换内容；Option 的 map 只处理有值的分支；迭代器的 map 逐项变换 |

如果准备从中途恢复练习，回到[学习路线](index.md)找到最后跑通的示例，再进入下一步。完整的模块导出和文件清单在[源码对照页](reference.md)底部。
