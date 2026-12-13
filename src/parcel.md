# 给帧贴号码，学会泛型和闭包

> 这一页只写 `examples/parcel.rs`。先用一个小包裹练习，暂时不动库代码。

想象日志里只有两条记录“偏暗”“正常”。如果第二张照片先处理完，还能靠打印顺序猜出哪一张偏暗吗？给照片加上号码，让这个号码陪它走完每一步。

## 先装一张照片

新建 `examples/parcel.rs`，先写一个可以独立运行的版本。

<div class="mf-instruction">新建 examples/parcel.rs</div>

```rust
struct Parcel {
    id: u64,
    data: [u8; 2],
}

fn main() {
    let frame = Parcel { id: 7, data: [20, 40] };
    println!("第 {} 帧有两个像素 {:?}", frame.id, frame.data);
}
```

运行 `cargo run --example parcel`。应该得到 `第 7 帧有两个像素 [20, 40]`。

- `struct` 定义一种数据的形状。`id` 和 `data` 是两个有名字的位置，叫字段。冒号右边写允许放什么。
- `[u8; 2]` 在类型位置表示两个小整数。`[20, 40]` 在值的位置提供具体内容。
- `frame.id` 取号码。`{}` 适合直接打印一个数，`{:?}` 用调试格式显示整个数组。

**新的需求**　算完平均数，要把结果 30 也装进去。尝试把创建包裹时的 `data: [20, 40]` 换成 `data: 30`。编译器会指出期望数组，实际拿到了整数。一个固定的字段类型装不下这两种东西。

## 把字段类型留给使用者决定

用下面三段依次**替换整个文件**，只在三段都写完后运行。第一段重新定义包裹。

<div class="mf-instruction">替换 examples/parcel.rs · 第 1 段，共 3 段</div>

```rust
{{#include ../examples/parcel.rs:1:4}}
```

`T` 是一个稍后要填的类型。代入 `[u8; 2]` 就得到装图片的包裹，代入 `u64` 就得到装数字的包裹。这种“写一份定义，允许代入多种类型”的做法叫**泛型**。对于一个具体的包裹，类型已经确定。内容换了类型，我们就返回另一个包裹。

第二段接在下面。读到 `change` 时先只看大括号里的两项。

<div class="mf-instruction">追加到 examples/parcel.rs · 第 2 段</div>

```rust
{{#include ../examples/parcel.rs:6:21}}
```

遇到最长的那行，先把它念成“交给我一种办法，我把内容换掉，再交回一个包裹”。代码的解释会紧跟在运行结果之后。第一次可以把 `impl FnOnce(T) -> U` 标个记号，等知道这个函数被谁调用以后再看。

`impl<T> Parcel<T>` 表示“对任意一种 T，给这种包裹加几个可以做的动作”。`Self` 表示当前类型，`self` 表示手里这一个具体值。两者大小写有区别。

| 调用 | 拿了什么 | 调用之后 |
|---|---|---|
| `Parcel::new(7, [20_u8, 40])` | 给定号码和数据 | 创建一个新包裹 |
| `frame.number()` | `&self`，临时借用 | 复制出一个小整数，原包裹还能用 |
| `frame.change(...)` | `self`，接手整个包裹 | 返回新包裹，旧名字不能再用 |

`Self { id, data }` 是 `Self { id: id, data: data }` 的简写。字段名和手上的变量同名时可以少写一遍。

第三段追加入口函数。

<div class="mf-instruction">追加到 examples/parcel.rs · 第 3 段</div>

```rust
{{#include ../examples/parcel.rs:23:}}
```

执行 `cargo run --example parcel`。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
收到第 7 帧
7 → 30
7 → 偏暗
```

## 把竖线里的代码单独读一次

在 `|[a, b]| ...` 里，竖线中间的部分接收参数。因为传入的数组恰好有两个值，所以把 20 命名为 a，40 命名为 b。竖线右边负责做计算。这种可以交给其他函数的短函数叫**闭包**。

如果这个写法有点挤，试着把 `let value = frame.change(...);` 那一整行临时换成下面四行，输出应该完全相同。

<div class="mf-instruction">可选 · 只替换 main 中计算 value 的一行</div>

```rust
fn mean(pixels: [u8; 2]) -> u64 {
    (u64::from(pixels[0]) + u64::from(pixels[1])) / 2
}
let value = frame.change(mean);
```

`mean` 表示把做法交出去，`mean([20, 40])` 表示现在就算出 30。`change` 需要的是前者，真正执行计算的位置在 `convert(self.data)`。

回头读 `convert: impl FnOnce(T) -> U`。`convert` 是参数名，`FnOnce` 表示只需保证能调用一次。旧类型叫 T，新类型叫 U。调用两次 change 时，它们分别是什么？

<details>
<summary>展开两次类型替换</summary>

| 这一次调用 | 送进去的 T | 拿回来的 U | 保留下来的字段 |
|---|---|---|---|
| 求平均 | `[u8; 2]` | `u64`，值为 30 | id 为 7 |
| 判断明暗 | `u64` | `&'static str`，指向文字“偏暗” | id 仍为 7 |

第二次的 `'static` 表示这段写在程序里的文字在程序运行期间一直有效。这里先把它当成可以长期使用的一段只读文字。

</details>

**再练一次**　把 7 改成 9，两个像素改成 80 和 120。先在纸上写三行输出，再运行核对。把 `frame.number()` 放在第一次 change 之后会触发上一章见过的所有权错误。恢复示例后继续。

到正式的 [Envelope](nodes.md) 里，`id` 会搬进一张信息表，`data` 改叫 `msg`，`change` 改叫 `map`。做的事情你已经写过一遍。
