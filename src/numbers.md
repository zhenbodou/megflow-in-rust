# 从两个数到一次判断

> 新建 `examples/brightness.rs`，让程序算出首页的亮度。这一页你会学会记住一个数、用它计算，再根据结果做选择。

## 先让电脑算一次

右键点 VS Code 左侧的 examples 文件夹，新建 brightness.rs。代码里左边的点叫 left，右边的点叫 right。

<div class="mf-instruction">新建 examples/brightness.rs</div>

```rust
fn main() {
    let left = 20;
    let right = 40;
    let total = left + right;
    let value = total / 2;
    println!("平均亮度是 {value}");
}
```

按 `⌘ S` 保存。注意这次要编译的是 brightness.rs，所以两条命令里的名字也跟着变了。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
rustc examples/brightness.rs -o brightness
./brightness
```

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
平均亮度是 30
```

### 一次只看一行

`let left = 20;` 读成“把 20 记下来，给它起名 left”。给数据起的名字叫**变量**。等号在这里表示把右边计算出来的结果交给左边。电脑没有自动理解 left 是照片的左半边，是我们给它取了个有意义的名字。

| 刚执行完哪一句 | 右边算了什么 | 现在可以用什么名字拿到结果 |
|---|---|---|
| `let left = 20;` | 20 | left 是 20 |
| `let right = 40;` | 40 | right 是 40 |
| `let total = left + right;` | 20 加 40 | total 是 60 |
| `let value = total / 2;` | 60 除以 2 | value 是 30 |

`println!("平均亮度是 {value}");` 里的 `{value}` 是一块预留的位置，程序会把当前的数放进去。试着只删去 value 两边的花括号，保留双引号，再编译运行。此时会打印“平均亮度是 value”。把花括号放回去。

## 让程序自己选一句话

第二次把整个文件换成下方版本。我们特意把输入改到刚好踩在界线上的 80 和 120。

<div class="mf-instruction">替换 examples/brightness.rs</div>

```rust
{{#include ../examples/brightness.rs}}
```

先想一下两句提醒会打印一句还是两句，然后保存、编译、运行。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
rustc examples/brightness.rs -o brightness
./brightness
```

<details>
<summary>核对屏幕上的两行</summary>

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
平均亮度是 100
正常
```

`if` 表示“如果”，`else` 表示“否则”。`value < 100` 问的是“value 比 100 小吗”。答案只有两个，成立叫 true，不成立叫 false。100 和 100 相等，这次不成立。程序跳过第一对大括号里的操作，执行 else 那一边。

</details>

## 这三个相似的符号别混在一起

| 表达式 | 在问什么或做什么 | value 恰好是 100 时 |
|---|---|---|
| `let value = 100;` | 把 100 记成 value | 创建变量 |
| `value == 100` | 两边相等吗 | 成立 |
| `value < 100` | 左边更小吗 | 不成立 |
| `value <= 100` | 更小或者相等吗 | 成立 |

**小练习**　只改条件中的一个地方，让 100 也触发“偏暗”。再改回来。每次改完都要先保存，再编译运行。

<details>
<summary>第一次自己改代码，可以先看提示</summary>

左边、右边和平均值都不需要改。看看表里哪一行同时包含“小于”和“等于”。

</details>

<details>
<summary>我改好了，看答案</summary>

把 `if value < 100 {` 换成 `if value <= 100 {`。输出第一行还是“平均亮度是 100”，只有第二行变成“偏暗”。改回 `<` 后，再把 left、right 分别改成 99 和 100。实际平均值是 99.5，这个程序用整数相除，只保留 99。对于本书用到的非负数，相当于舍去小数部分。

</details>

## 把自己的程序和网页对照

{{#include ../theme/steps/brightness.html}}

先点“试试 80 和 120”，再点“试试 99 和 100”。你能说出程序里的哪两行对应前两个滑块吗？第三个滑块对应的是 if 后面用来比较的 100。

保留最后能正常运行的版本。下一步我们要把两颗像素换成三颗，看看怎样少写几行重复代码。
