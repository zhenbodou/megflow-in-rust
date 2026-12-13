# 把编译和运行合成一条命令

前几页每次都要先运行 rustc，再运行 `./hello`。当程序开始用到别的文件、别人的代码时，我们希望有个工具记住这些东西在哪里。这个工具叫 **Cargo**。

> 这次只需要做三件事。确认自己在 practice，准备一份名叫 Cargo.toml 的说明文件，再用一条命令运行程序。

## 第一步，确认打开的文件夹

在 VS Code 下方终端逐行执行。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
pwd
cargo --version
```

应该看到路径以 `/practice` 结尾，以及一行以 cargo 开头的版本号。否则回到[第一次打开编辑器](start.md)。这里不需要安装或运行 mdBook，mdBook 负责制作你正在读的这本书。

还没建 practice 但想直接从这页开始？可以从[分阶段练习包](checkpoints.md)取第一份，在 VS Code 里打开解压后的工程文件夹，直接跳到本页第三步。

## 第二步，准备文件

**在 practice 里**逐行执行。已经建过的文件夹会保留原样。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
mkdir -p engine examples flows tests
touch engine/lib.rs
```

`mkdir` 创建文件夹，`-p` 让已经存在的目录也能继续使用。`touch` 在文件不存在时建一个空文件。先让 lib.rs 空着，后面会在里面加入框架的各个部分。

然后右键点 VS Code 左侧列表的空白处，选择“新建文件”，输入 `Cargo.toml`。要和 engine 文件夹并排，别放进 engine 或 examples 里面。整个文件的内容如下。

<div class="mf-instruction">新建 Cargo.toml · 放在 practice 最外层</div>

```toml
{{#include ../Cargo.toml}}
```

保存后看左侧，最关键的是下面几个位置。前面用 rustc 生成的 hello、brightness、loops 也可以留在原处。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
practice/
├── Cargo.toml
├── engine/
│   └── lib.rs
├── examples/
│   ├── hello.rs
│   ├── brightness.rs
│   └── loops.rs
├── flows/
└── tests/
```

如果发现 Cargo.toml 缩进到了 examples 下方，可以在左侧把它拖到 practice 文件夹上。终端输入 `ls` 应该能看到 Cargo.toml。

<details>
<summary>这几组英文要记下来吗？</summary>

暂时只要知道文件的作用。小方括号是分组标题，小标题下面是这组的设置。toml 是一种存放这些信息的文字格式。以后我们还要用它写图纸。

| 在文件里看到 | 作用 |
|---|---|
| package | 给工程起名。包名 mini-flow 在 Rust 代码中写成 mini_flow |
| lib | 指定重复使用的代码从 engine/lib.rs 这个文件开始 |
| dependencies | 下面列出需要借用的现成工具，叫做依赖 |
| anyhow | 帮我们把不同的失败原因交给调用方 |
| async-channel | 准备可以传递消息的队列 |
| async-trait | 帮不同工位使用同一套异步工作方法 |
| serde 和 toml | 一起将配置文本读成 Rust 程序能够使用的数据 |
| tokio | 帮助多份工作轮流推进，提供计时和测试工具 |

</details>

<a id="check"></a>

## 第三步，先检查，再运行

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cargo check --lib
```

第一次可能显示 Downloading、Compiling、Checking，这些分别表示下载、编译和检查。看到 Finished 并回到提示符，说明库能通过检查。出现的 Cargo.lock 记录本次选用的依赖版本，target 文件夹存放生成的文件。它们由 Cargo 管理。

**第一次检查可能需要联网。** 如果电脑上已经有成品使用的全部依赖，但当前网络不可用，能从原工程复制版本记录，再尝试离线检查。具体命令见[排错页](help.md#offline)。

运行之前写好的 hello。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cargo run --example hello
```

最后一行应该是你保存的文字。Cargo 现在根据 `examples/hello.rs` 重新生成并运行程序。以后不再执行旧的 `./hello`，那是之前用 rustc 单独编译的版本。

| 命令中的部分 | 读成一句话 |
|---|---|
| `cargo` | 请这个工具帮我做事 |
| `run` | 编译并运行 |
| `--example` | 这次我要运行 examples 文件夹里的一个示例 |
| `hello` | 选择 hello.rs。这里不写 .rs 后缀 |

## 做一次换文件练习

右键点 examples，新建 `first.rs`，写入并保存。

<div class="mf-instruction">新建 examples/first.rs</div>

```rust
fn main() {
    println!("第一帧来了");
}
```

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cargo run --example first
```

最后一行是 `第一帧来了` 就成功了。接着只把命令末尾的 first 改成 loops，应该又能看到三轮加法。两个不同的 main 各自在自己的示例文件里，不会冲突。

<details>
<summary>改完代码，为什么总看到上次的结果？</summary>

依次检查三件事。确认按过 `⌘ S`。在终端执行 `pwd` 检查是否在自己练习的文件夹。最后执行 `cat examples/first.rs` 看磁盘上的内容是否与编辑器一致。成品和练习都有同名文件，运行命令前检查所在位置比清理编译目录更有用。

</details>
