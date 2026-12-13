# 三颗像素，为什么只写一次加法？

> 这一页新建 `examples/loops.rs`。把三颗像素看成三张写着数字的纸条，先学会一张接一张地处理。

## 先不用循环，手动做三次

先写下面的程序。左边的 `total` 就是纸上写的“当前总和”。

<div class="mf-instruction">新建 examples/loops.rs</div>

```rust
fn main() {
    let mut total = 0;
    total = total + 20;
    total = total + 40;
    total = total + 90;
    println!("总和是 {total}");
}
```

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
rustc examples/loops.rs -o loops
./loops
```

输出应该是 `总和是 150`。第一次加法时，先拿旧值 0，加 20，把得到的 20 重新写回 total。第二次用的是新值 20。`total = total + 20` 描述先后两步，可以缩写为 `total += 20`。

**为什么多了 mut？** 默认情况下，Rust 给一个名字赋值之后，不允许直接改写它。`mut` 是告诉编译器，这个总和之后还会被改。删去 mut 再编译，能看到 `cannot assign twice to immutable variable`，意思是“这个变量不允许再次赋值”。加回去就可以了。

## 把三张纸条放在一排

将 loops.rs 全部换成以下版本。

<div class="mf-instruction">替换 examples/loops.rs</div>

```rust
fn main() {
    let pixels = [20, 40, 90];
    println!("第一颗是 {}", pixels[0]);
    println!("最后一颗是 {}", pixels[2]);
    println!("一共有 {} 颗", pixels.len());
}
```

再运行上一组命令。`[20, 40, 90]` 把多个同类型的值排成一行，称为**数组**。用位置编号取出其中一项，位置编号也叫下标。

| 我们数到第几颗 | 第一颗 | 第二颗 | 第三颗 |
|---|---:|---:|---:|
| 离开头隔了几格 | 0 | 1 | 2 |
| 写在代码里 | `pixels[0]` | `pixels[1]` | `pixels[2]` |
| 对应的数 | 20 | 40 | 90 |

`pixels.len()` 问这一排一共有几个，答案是 3。**数量是 3，最后一个下标是 2**。`println!("第一颗是 {}", pixels[0]);` 把逗号后的结果放进引号里的空花括号。之前的 `{total}` 直接按名字取值，这次先取出第一个元素，再把值填进去。

## 只写一次，让电脑重复

再把 loops.rs 换成下面的最终版本。先不要急着背最后两行，盯住 for 到它下面那只右大括号。

<div class="mf-instruction">替换 examples/loops.rs · 最终版本</div>

```rust
{{#include ../examples/loops.rs}}
```

读成一句话，**按顺序从 pixels 里取出每一个数字，这一轮叫它 pixel，然后做一次大括号里的事**。这个重复的过程叫循环。pixel 和 pixels 都只是变量名，末尾多一个 s 表示我们在说一整排。

<div class="mf-instruction term">终端 · 逐行执行，等上一行成功再继续</div>

```bash
rustc examples/loops.rs -o loops
./loops
```

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
刚读到 20，现在总和是 20
刚读到 40，现在总和是 60
刚读到 90，现在总和是 150
平均亮度是 50
```

| 第几轮 | 进入本轮前 total | 现在的 pixel | 执行 += 之后 |
|---|---:|---:|---:|
| 1 | 0 | 20 | 20 |
| 2 | 20 | 40 | 60 |
| 3 | 60 | 90 | 150 |

**为什么最后一行只打印一次？** 它在 for 的右大括号之后，只有三轮全完成才执行。把初始化 total 的语句放在循环外也很重要，这样下一轮才用得上上一轮的总和。

<details>
<summary>最后的 as i32 是什么？</summary>

这里所有像素和总和都用一种叫 i32 的整数表示。len 得到的数量用另一种叫 usize 的整数表示。Rust 要求这次除法的两边类型一致，`as i32` 将小小的数量 3 转成 i32。这个例子固定只有三项。大数组的长度不一定能装进 i32，所以不要把这个简写照搬到任意大小的数据上。

这里每个元素都是小整数，整份固定长度数组可以复制，for 之后仍能使用 pixels。后面换成能随时增加内容的列表，就需要考虑是否把它交出去了。

</details>

**给自己一道题**　把 90 改成 30，再在数组末尾加一项 10。先预测最后两行，再运行。

<details>
<summary>我算好了</summary>

新数组是 `[20, 40, 30, 10]`。最后一轮打印“刚读到 10，现在总和是 100”，循环外打印“平均亮度是 25”。只改了数据，加法和除法都不用改。还原数组。别在这版里尝试空数组，后面会学怎样避免除以零。

</details>

**今天可以停在这里。** 你已经写过能计算、判断、重复操作的程序。接下来让 Cargo 帮你把“编译、再运行”合成一条命令。
