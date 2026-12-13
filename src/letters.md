# 三行代码里，每个符号在做什么？

> 继续打开 `examples/hello.rs`。下面会故意写错一次，再把它修好。你的目标是知道发生错误时先看哪一行。

## 用手指从上往下读

<div class="mf-instruction">对照 examples/hello.rs 的原样</div>

```rust
{{#include ../examples/hello.rs}}
```

| 看到的内容 | 怎么读 |
|---|---|
| `fn` | 接下来要定义一个函数。函数就是一段起了名字、以后可以叫它做事的代码 |
| `main` | 这个函数名很特别，程序从这里开始工作 |
| `()` | 括号里通常写这个函数需要的东西。这里留空 |
| `{` 和 `}` | 把属于 main 的操作包在一起，读到配对的右大括号就结束 |
| `println!` | 显示一行文字，再换到下一行。叹号也是名字旁必须写的符号 |
| `("我写的第一行字")` | 小括号里放要打印的内容。双引号告诉电脑其中是原样输出的文字 |
| `;` | 这里表示这条打印语句结束。稍后会遇到另一种需要省略分号的写法 |

在编辑器里，第二行前面空四格表示它属于 main。Rust 主要靠大括号认出范围。缩进的作用是让你自己容易看出哪些行在一起。

<details>
<summary>键盘上怎么打这些符号？</summary>

先切换到英文输入法。使用常见的美式键盘布局时，按住 Shift 再按对应键。

| 想输入 | 按键 |
|---|---|
| `!` | Shift + 1 |
| `(` 和 `)` | Shift + 9 和 Shift + 0 |
| `{` 和 `}` | Shift + [ 和 Shift + ] |
| `"` | Shift + 单引号键 |
| `;` | 回车键左边附近的英文分号键 |

中文可以写在双引号里。外面的括号、引号和分号用英文半角。特别留心中文引号“ ”和英文引号 " " 的区别。

</details>

## 再加一条指令，看看先后顺序

把文件**整个替换**成下面的版本。点中间编辑区，按 `⌘ A` 选中当前文件里的全部内容，粘贴，按 `⌘ S` 保存。这样文件里只有一个 main。

<div class="mf-instruction">替换 examples/hello.rs</div>

```rust
fn main() {
    println!("先拿到一张照片");
    println!("再看照片亮不亮");
}
```

回到底部终端，先编译，成功后再运行。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
rustc examples/hello.rs -o hello
./hello
```

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
先拿到一张照片
再看照片亮不亮
```

试着交换两行 println! 的位置。保存、编译、运行，输出也会交换。普通的连续两行代码就这样一行一行执行。

## 第一次修错误，只动一个地方

把第二行的 `println!` 故意拼成 `printl!`，少一个 n。保存，这次只运行编译命令。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
rustc examples/hello.rs -o hello
```

找到类似下面的两行。后面可能还有很多英文，暂时忽略。

<div class="mf-instruction read">故意拼错后出现的错误 · 不用输入</div>

```text
error: cannot find macro `printl` in this scope
 --> examples/hello.rs:2:5
```

1. 先看箭头后面的文件名。你要改的是 `examples/hello.rs`。
2. 最后的 `2:5` 是第 2 行、第 5 列。行数从 1 开始。前面四个空格也计入列数，所以第 5 列是 p。
3. 再看第一行里的 printl。编译器没找到这个名字。与正确的 println 对比，把 n 补回去。
4. 保存，再编译一次。不再有 error 后运行 `./hello`。两个句子都能打印，说明修好了。

<details>
<summary>如果第一条就有十几个错误，我该怎么处理？</summary>

先修最上面一条并重新编译。例如漏了一只双引号，后面的代码可能都被误读，补回一个符号就能让好几条错误一起消失。遇到实在看不懂的单词，查[常见英文错误](help.md)。

</details>

下一页要让程序答一道真正的问题。给它两个数字，它能自己决定显示“偏暗”还是“正常”吗？
