# Envelope 和类型擦除

<details>
<summary>跳到这一页才开始写？展开领取前面已经写好的部分</summary>

下载[本章开始前的工程 02](downloads/lesson-02.zip)，按[练习包说明](checkpoints.md)打开。已经跟着写到这里的读者，继续用自己的文件即可。

</details>

假如每条消息只有数字 30，我们无法知道这是哪一帧。若改成 (帧号, 亮度)，下次换成图片或字符串又要改通道类型。原版用 Envelope 把路上需要的信息和具体内容放在一起。我们也从这里开始写库。

## 先分清谁在使用谁

| 现在会动到的文件 | 它要做的事 | 需要 main 吗 |
|---|---|---|
| `engine/lib.rs` | 告诉库去哪里找定义，哪些名字能给外面用 | 不需要 |
| `engine/envelope.rs` | 真正定义信封 | 不需要 |
| `examples/message.rs` | 像用户一样创建一封信，试试能不能拆开 | 需要 |

这和[上一页的 lamp](modules.md)是同样的分工。文件多了一个，因为库还有一个统一的入口。

## 建立第一个模块

在 engine/lib.rs 写入两行。

<div class="mf-instruction">写入空文件 engine/lib.rs</div>

```rust
mod envelope;
pub use envelope::*;
```

mod 告诉编译器去找同目录的 envelope.rs。pub use 把模块内公开的名字再从库根导出，示例便能写 mini_flow::Envelope。库里面的 crate 指当前库。

## 第一步，分开写“号码”和“内容”

新建 `engine/envelope.rs`，写入以下两种结构体。先看 `partial_id` 和 `msg` 两个字段。其他字段可以等真的用到再查。

<div class="mf-instruction">新建 engine/envelope.rs</div>

```rust
{{#include ../engine/envelope.rs:1:18}}
```

先执行 `cargo check --lib`。有暂时未使用的导入或字段很正常。`pub` 表示允许外部使用。我们给 msg 标了 pub，却没有给 info 标，所以外面的示例不能直接替换整张信息表。下一步会开放两个受控的访问方法。

### 为什么把 id 从包裹里搬走

EnvelopeInfo 是快递单。derive(Default) 让每个 Option 初始为 None，因此只发一条数字时不需要填一整张表。derive(Clone) 让我们可以复制一份快递单。

| 字段 | 可以写什么 | 本书在哪里用 |
|---|---|---|
| partial_id | 此消息在序列中的位置 | 重排和双输入配对 |
| from_addr、to_addr | 发件地址、收件地址 | Demux 读 to_addr |
| transfer_addr | 中转地址 | 保留字段 |
| tag | 标签字符串 | 验证复制后改标签 |
| extra_data | 自定义共享对象 | 留作扩展 |

序号 0 是合法的第一帧。所以用 None 表示没填，Some(0) 表示已填且为零。普通信封允许重复序号，后面的 Reorder 在自己的输入流上另有严格约束。

## 第二步，给包裹加上四个动作

在 `engine/envelope.rs` 末尾追加。试着把 [Parcel 练习](parcel.md)的 number 和 change 分别对应到 info 和 map。

<div class="mf-instruction">追加到 engine/envelope.rs</div>

```rust
{{#include ../engine/envelope.rs:20:42}}
```

执行 `cargo check --lib`。读这四个方法时，先在每个方法里找 self。

`Envelope<T>` 中的 T 是暂时空着的类型位置。创建 Envelope::new(7_u32) 后，编译器就知道 T 是 u32。`impl<T>` 把一组方法提供给所有这些具体类型。

- info 借出只读引用。返回类型是 &EnvelopeInfo，Rust 会通过 Arc 自动解引用。
- info_mut 需要独占地借用这个信封。Arc::make_mut 在多个信封共享快递单时先复制，再让你写。只有自己持有时能直接写。这叫写时复制。
- map 吃掉旧信封，保留 info，把 T 交给 f，拿回一个 U，再创建 `Envelope<U>`。FnOnce 表示允许这个函数只被调用一次，适合把内容移交出去。

试着在纸上展开 `Envelope::new(3_u32).map(|n| n.to_string())`。T 是 u32，U 是 String。竖线中间的 n 就是函数参数，整个表达式是一个没有显式名字的函数，叫闭包。

## 写到这里，先试一封最简单的信

现在就可以新建 `examples/message.rs`。先别写类型擦除。只试试一张快递单能不能陪内容走完一步。

<div class="mf-instruction">新建 examples/message.rs · 试运行</div>

```rust
use mini_flow::Envelope;

fn main() {
    let mut letter = Envelope::new(30_u64);
    letter.info_mut().partial_id = Some(7);
    let result = letter.map(|value| value < 100);
    println!("帧号 {:?}，偏暗吗？{}", result.info().partial_id, result.msg);
}
```

执行 `cargo run --example message`，看到 `帧号 Some(7)，偏暗吗？true`。写入号码要修改信息表，所以第一行变量前有 mut。后面的 result 只用来读，不需要 mut。这一次你亲眼看到数字变成了判断结果，号码却保留下来。现在再回到 `engine/envelope.rs`。

## 第三步，让通道只认一种外形

如果把通道的内容固定成 `Envelope<Vec<u8>>`，像素可以过，算完的 `Envelope<u64>` 却放不进去。我们希望接线器不用了解每个节点处理的具体类型。于是先把内容封起来，等真正需要计算时再核对类型。这个过程叫**类型擦除**。

继续在文件末尾追加，完成后运行 `cargo check --lib`。

<div class="mf-instruction">追加到 engine/envelope.rs</div>

```rust
{{#include ../engine/envelope.rs:44:}}
```

对照下面三个位置，尤其注意最后一行比第一行多了一个 Arc。

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
Envelope<Vec<u8>>
    │ seal，把具体值放进共享指针
    ▼
Envelope<Arc<dyn Any + Send + Sync>>   ← 所有通道用这一种外形
    │ typed::<Vec<u8>>()，运行时核对类型
    ▼
Envelope<Arc<Vec<u8>>>
```

Any 让程序在运行时辨认具体类型。Send 允许跨线程转移，Sync 允许跨线程共享引用。dyn 表示通过统一接口对待不同类型。它们组合在一起有点长，所以用 type 给整个信封取别名 Sealed。

downcast 做真实的类型检查，不会把字符串“30”自动转换成整数。map_err 把失败改写成看得懂的错误。问号表示成功就拆开继续，失败就从当前函数返回错误。与 Option 相比，Result 的 Err 还能带上原因。

### 两个 Arc 各管什么？

| 你做的动作 | 信息表 info | 像素内容 msg |
|---|---|---|
| 创建后调用 seal | 一人持有 | 一人持有 |
| `let mut copy = sealed.clone();` | 两份信封暂时共用 | 两份信封共用 |
| `copy.info_mut().tag = ...` | 写之前分成两张表 | 仍共用同一份像素 |
| 对原件执行 typed | 保留原来的标签 | 核对成功，得到可按像素读取的共享指针 |

这里的“隐藏”只改变访问方式。它没有压缩、加密或序列化数据。写在快递单上的 `partial_id` 仍然能被排序节点直接读到。

## 用一个实验同时验证三件事

把刚才试用的 `examples/message.rs` 整个替换成下面的版本。

<div class="mf-instruction">替换 examples/message.rs · 最终版本</div>

```rust
{{#include ../examples/message.rs}}
```

执行 `cargo run --example message`，看到 `Some(0) [20, 40]` 且程序正常结束。没有额外打印的两个断言也已执行。修改副本标签没有污染原件，拿 String 去拆像素消息也确实失败了。

**易错点**　把 20_u8 改为 20。没有其他约束时整数会推断成 i32。把 `Vec<i32>` 封装后再按 `Vec<u8>` 取回，会在运行时收到类型错误。恢复后再继续。

<details>
<summary>为什么最后一句用 copy 来试错？直接再用一次 sealed 行不行？</summary>

`typed` 接收的是 `self`。前一次核对类型时 sealed 已经被交给它。想再次尝试，需要在第一次调用之前保留副本。把最后一行的 copy 换成 sealed，就会得到移动后再次使用的编译错误。这和“拿 String 去拆像素”这种程序运行以后才发现的错误发生在不同阶段。

</details>
