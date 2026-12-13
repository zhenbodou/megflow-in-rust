# 第一次打开编辑器，写出自己的第一行字

> 本页以 Mac 为例。请先准备好 Rust 和 Visual Studio Code。你只要能打字、复制、粘贴，就可以开始。今天写的文件叫 `hello.rs`。

<details>
<summary>第一次来，还没装工具或下载教程？</summary>

按照 [Rust 安装说明](https://www.rust-lang.org/tools/install)准备编译器，安装 [Visual Studio Code](https://code.visualstudio.com/)。如果你只是想跟着写，前四课可以从一个空文件夹开始。想同时保留完整答案，可以[下载本书的源码压缩包](https://github.com/zhenbodou/megflow-in-rust/archive/refs/heads/main.zip)，解压后把文件夹改名为 `megflow`，放进“文稿”。已有同名文件夹时，请保留原有内容，直接使用新解压的目录。

</details>

## 先认清两个地方

你会在一个叫 **Visual Studio Code** 的软件里工作，下面简称 VS Code。它有两块地方都能打字，但用途不同。

<div class="mf-desk">
<div><small>中间的大区域 · 编辑器</small><b>hello.rs</b><code>fn main() {<br>    println!("我写的第一行字");<br>}</code><span>写完按 ⌘ S，内容保存在文件里。</span></div>
<div><small>下方的面板 · 终端</small><code>… practice % <b>pwd</b></code><span>输入命令，按回车，让电脑马上做一件事。</span></div>
</div>

上面是位置示意。终端里光标前的用户名、目录名和 `%` 可能跟你看到的不同，电脑会自动显示它们。**只输入命令本身**。书里每个代码框上面都有操作提示，先读提示，再复制框里的内容。

## 第一步，找一个只放练习的文件夹

1. 同时按下 `⌘ Command` 和空格，输入 `Visual Studio Code`，按回车。
2. 在屏幕顶部选择“文件 → 打开文件夹…”。如果界面是英文，找 **File → Open Folder…**。也可以按 `⌘ O` 打开文件选择窗口。
3. 在文件选择窗口里按 `⇧ Shift + ⌘ Command + G`，粘贴下面这条路径，按回车。它会打开当前用户的“文稿”文件夹。

<div class="mf-instruction read">粘贴到“前往文件夹”窗口</div>

```text
~/Documents
```

4. 如果已经有本书源码，进入你存放源码的文件夹，里面能看到 `examples`、`engine` 和 `src`。从零开始的读者可以新建名为 `megflow` 的文件夹并进入。接着在里面新建 `practice`，最后打开 **practice**。已经有练习文件夹时，直接打开原来的继续。
5. 窗口左边的文件列表上方应显示 PRACTICE。若列表没有出现，按 `⇧ ⌘ E`。第一次打开，下面空空的很正常。

<details>
<summary>不明白文件名中间的斜杠，或者我的项目不在这个位置</summary>

把 `megflow/practice/examples/hello.rs` 从左往右读。打开 megflow 文件夹，进入 practice，再进入 examples，里面那份文件就是 hello.rs。斜杠代表进入下一层，不要把整串名字输入“新建文件”的名字栏。

如果你只带走了离线书，电脑上没有成品目录，可以直接在“文稿”里新建一个名为 megflow 的文件夹，在里面建 practice。前四课只用你亲手写的文件。

如果你把项目搬到了别处，先在访达里找到同时含有 book.toml 和 Cargo.toml 的那个 megflow 文件夹，再在里面新建 practice。之后所有练习都在自己选的 practice 里完成。

</details>

## 第二步，打开终端，确认位置

点屏幕上方“终端 → 新建终端”（Terminal → New Terminal）。底部面板里有一个闪动的光标。点光标旁边，输入三个英文字母，按回车。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
pwd
```

`pwd` 是在问电脑“我现在在哪个文件夹？”看刚打印的那一行。前面有多长都可以，末尾应该是 `/practice`，例如 `/megflow/practice`。若还留在上一层，回到第一步，打开里面的 practice，再新建终端。

然后用下面的命令问电脑“能找到 Rust 编译器吗？”

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
rustc --version
```

看到以 `rustc` 开头的一行版本信息就行。版本数字不需要和书里一样。如果看到 `command not found`，先重新打开软件再试。换到一台尚未装 Rust 的电脑时，先按 [Rust 安装页](https://www.rust-lang.org/tools/install)准备工具。

## 第三步，新建文件并保存

1. 鼠标移到左侧 PRACTICE 那一行，点带加号的**文件夹**图标，输入 `examples`，回车。已经有这个文件夹就展开它。
2. 右键点 examples，选“新建文件”（New File），输入 `hello.rs`，回车。末尾的 `.rs` 告诉编辑器这份文件是 Rust 代码。
3. 点击中间的空白编辑区，把这三行复制进去。按住 `⌘` 再按 `S` 保存。这个页面先不用背符号。

<div class="mf-instruction">新建 examples/hello.rs</div>

```rust
{{#include ../examples/hello.rs}}
```

如果刚刚没看清自己选的是哪个文件夹，到下方终端执行这个命令。`cat` 的作用是把指定文件里已经保存的文字显示出来。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cat examples/hello.rs
```

看到刚才三行原文就对了。此时显示的是代码本身。下一步才会看到程序运行的结果。

## 第四步，让电脑读懂代码，再运行

先在下方终端输入这一行，按回车，等到光标重新出现。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
rustc examples/hello.rs -o hello
```

如果没有出现红色错误，只是又出现一行提示符，通常说明成功了。`rustc` 把你写的文字翻译成电脑能执行的程序，这一步叫**编译**。`-o hello` 是告诉它给生成的程序取名 hello。

接着输入第二行，开头有一个英文句点和一个斜杠。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
./hello
```

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
我写的第一行字
```

`./` 指当前文件夹。`./hello` 表示运行这里名叫 hello 的程序。左边文件列表里，`examples/hello.rs` 是你要修改的文字，`hello` 是电脑生成的程序。以后只打开带 `.rs` 的那个改。

## 现在换成自己的一句话

把双引号里的文字换成“你好，今天是我第一次写 Rust”，引号保留。按 `⌘ S`。先只执行 `./hello`，再执行下面两行。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
rustc examples/hello.rs -o hello
./hello
```

<details>
<summary>为什么保存后第一次还是旧文字，重新编译才变了？</summary>

保存更新的是 hello.rs，运行读取的是上次生成的 hello。重新编译才会把新文字写进可执行程序。后面用的 Cargo 会帮你把检查改动、编译和运行放进一条命令。

</details>

| 如果看到 | 先做这件事 |
|---|---|
| `No such file or directory` | 再执行 `pwd` 和 `ls examples`，检查文件是不是叫 hello.rs，有没有多一个 .txt |
| `error` 后跟几行代码 | 确认第一行编译成功再执行第二行。失败时旧的 hello 可能还在 |
| 光标前只剩 `quote>` 或 `dquote>` | 可能把代码或半句带引号的文字贴进了终端。按 Control + C 取消，再复制正确的命令 |
| 打出来的仍是旧内容 | 先用 cat 确认新文字已保存，再检查上一条编译命令是否成功 |

<a id="resume"></a>

## 明天怎么接着学？

重新打开 VS Code，打开昨天的 practice 文件夹，点“终端 → 新建终端”，运行 `pwd` 确认末尾是 practice。**终端一直留在这里**。书里写 `examples/hello.rs` 时，打开左边对应的文件即可，无需让终端再进入 examples。

今天能把一句话改成自己的，再把它运行出来，就完成了。接下来去[看清这三行代码，亲手修一个错误](letters.md)。
