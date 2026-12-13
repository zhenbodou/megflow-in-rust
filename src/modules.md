# 一个文件里的函数，另一个文件怎么用？

> 这页先在单独的小示例里练习。接下来的框架会分成多个文件，先学会让两个文件互相找到。主工程的 engine 目录依然保持原样。

## 先找到文件应该摆的位置

在左侧的 examples 上点右键，选“新建文件夹”，名字是 `lamp`。在这个新文件夹里建两个文件。下面末尾的缩进表示文件放在同一层。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
practice/
├── Cargo.toml
├── engine/
│   └── lib.rs
└── examples/
    └── lamp/
        ├── main.rs
        └── meter.rs
```

这里列出的是和本次练习有关的部分，前面的示例都保留。Cargo 也认识 `examples/名字/main.rs` 这种组织方式。别再额外创建 examples/lamp.rs，否则就有两个同名示例。

## 第一个文件只管回答问题

<div class="mf-instruction">新建 examples/lamp/meter.rs</div>

```rust
{{#include ../examples/lamp/meter.rs}}
```

`is_dark` 意思是“偏暗吗”。它交回一个 `bool`，只有 true 或 false。最前面多了一个 `pub`，意思是允许其他能访问这个模块的代码使用它。这个文件没有 main，因为它只提供一个可调用的功能。

## 第二个文件负责调用

<div class="mf-instruction">新建 examples/lamp/main.rs</div>

```rust
{{#include ../examples/lamp/main.rs}}
```

保存两个文件。终端仍在 practice，运行时只用文件夹名 lamp。

<div class="mf-instruction term">终端 · 输入后按回车</div>

```bash
cargo run --example lamp
```

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
30 偏暗吗？true
100 偏暗吗？false
```

| 语句 | 它具体做了什么 | 记忆方法 |
|---|---|---|
| `mod meter;` | 把 meter 这个模块接入当前程序，此处实现来自旁边的 meter.rs | 把文件接进来 |
| `use meter::is_dark;` | 让当前文件可以直接用 is_dark 这个短名字 | 少写前面的路径 |
| `pub fn is_dark` | 允许这个模块以外的代码调用此函数 | 把该功能公开 |

这里的 `::` 表示沿着名字找东西。`meter::is_dark` 就是“meter 里面那个叫 is_dark 的函数”。它和文件路径里的斜杠不是一个符号。

### 自己把 use 暂时拿掉

删除 main.rs 中 `use meter::is_dark;` 这一行，把两处调用改成 `meter::is_dark(30)` 和 `meter::is_dark(100)`。保存再运行，结果一样。接着只把 meter.rs 中的 pub 删掉，再运行。

<details>
<summary>为什么这次会看到 private？</summary>

程序找到了函数，但它没有公开，其他模块无法直接调用。把 pub 加回去。要是看到的是 `file not found for module`，应先检查 meter.rs 的名字和位置。两个问题一个发生在“能否访问”，一个发生在“能否找到”。

</details>

恢复成上面两份文件的原样，再确认能运行。

## 和下一页的代码对照

| 刚才这个独立示例 | 接下来要写的框架 |
|---|---|
| examples/lamp/main.rs 是这个程序的入口 | engine/lib.rs 是一组可以重复使用的功能的入口，叫库 |
| `mod meter;` 找 meter.rs | `mod envelope;` 找 envelope.rs |
| `use meter::is_dark;` 方便本文件调用 | `pub use envelope::*;` 把其中公开的名字也从库入口提供给别人 |
| 程序能直接写 `is_dark(30)` | 示例能先写 `use mini_flow::Envelope;`，再使用 Envelope |

`*` 在这个位置指“其中公开的名字”。后面还会看到 `crate::`，表示“从我当前所在的这份程序或库的根开始找”。如果这张表暂时只明白前两行，已经可以去动手写库了。等第一次调用成功，再回来读后两行。
