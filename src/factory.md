# 先做一个最小工厂，造两只计数器

> 新建 `examples/factory.rs`。上一章的配置只告诉我们 `ty = "Transport"`。程序看到这串文字后，怎样造出一个真的搬运工？先把目标缩小到两只计数器。

## 假设每个工位门口有一个计数器

甲处理了两封信，乙刚收到第一封。现在甲要显示 2，乙要显示 1。如果在表里只保存一只计数器，两人轮流按同一只，最后看到的就会是 3。

所以我们在表里保存一个**能制造新计数器的函数**。需要几个，就调用它几次。这就是这里的“工厂”。

## 先写计数器和它的制造方法

<div class="mf-instruction">新建 examples/factory.rs</div>

```rust
{{#include ../examples/factory.rs:1:16}}
```

`Counter` 是计数器的类型，`value` 记录它当前数到几。每次执行 `step` 都把数字加一，再把新数字交回去。`make_counter` 还没被调用。它像一本装配说明，每次照做都会得到一只从零开始的新计数器。

## 登记一次，查一次，调用两次

追加 main。

<div class="mf-instruction">追加到 examples/factory.rs</div>

```rust
{{#include ../examples/factory.rs:18:}}
```

这三种写法只差引号和括号，作用却完全不同。

| 写法 | 此时手上有什么 | 如果这时停下来，造出了几只新计数器 |
|---|---|---:|
| `"Counter"` | 一串文字，查表时用它 | 0 |
| `make_counter` | 函数本身，可以存起来 | 0 |
| `make_counter()` | 一次调用产生的结果 | 1 |

`get` 用字符串找到函数。`expect` 表示“我在这段练习中确信能找到，找不到就停止并显示这句话”。函数存进表时叫 make_counter，取出来后我们给它起了个短名字 make。连续两次 `make()`，产生两个独立值。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cargo run --example factory
```

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
甲第一次 1
甲第二次 2
乙第一次 1
```

如果乙第一次是 1，说明它没接着甲的进度走。想更直观一点，可以在 `Counter { value: 0 }` 上一行加 `println!("造了一只");`，观察这句话出现几次。做完后移除。

## 离真正的注册表还差什么？

| 本页例子 | 下一页的 Builder |
|---|---|
| 表里只有 Counter 一个名字 | 同一张表还要登记 Transport、Reorder 等类型 |
| 所有工厂都创建计数器 | 工厂能创建不同工位，统一通过 Actor 操作 |
| 每次从零开始 | 创建时可以读配置，例如要求一个工位用 100 作阈值 |
| 登记后直接创建 | 先记住每个工位有哪些输入输出，接好线再创建 |

<details>
<summary>如果误把登记那一行改成 make_counter()，会怎样？</summary>

程序在登记时就会执行制造函数，表里存的变成了计数器。稍后从表里取出的是一只计数器，无法像函数那样再写 `make()`。把登记那一行末尾多加的小括号去掉即可。下一页看到 `factory` 这个字段，先把它读成“刚才表里那份制造方法”。

</details>
