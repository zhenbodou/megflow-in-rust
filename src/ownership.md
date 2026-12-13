# 所有权、借用和共享

把一张图片同时交给两个节点时，有三个选择。可以把东西交出去，可以让别人临时看一眼，还可以让多个持有者共同保管。理解它们能帮你读懂后面几乎所有的 &、move 和 clone。

## 先猜两次赋值的区别

新建 `examples/ownership.rs`，先写这一小段。

<div class="mf-instruction">新建 examples/ownership.rs</div>

```rust
fn main() {
    let a = 30_u64;
    let b = a;
    println!("{a} 和 {b}");
}
```

运行 `cargo run --example ownership`，打印 `30 和 30`。小整数实现了 `Copy`，赋值时可以直接复制。接着，把第一行变量定义换成 `let a = vec![20_u8, 40];`，打印换成 `println!("{a:?} 和 {b:?}");`，再运行。

这次应该看到 `borrow of moved value: a`。先找代码标记指向的三行。第一处创建 a，第二处 `let b = a;` 把向量交给 b，第三处又想读旧名字 a。向量本身需要管理一块存储，默认赋值会转移管理权。若只需要打印内容，直接打印 b 就够了。

## 怎样把它交出去之前先看一眼？

把 `examples/ownership.rs` 整体替换为以下版本。

<div class="mf-instruction">替换 examples/ownership.rs</div>

```rust
{{#include ../examples/ownership.rs}}
```

执行 `cargo run --example ownership`，会出现两次“像素数 2”，接着是“持有者 2”和“持有者 1”。

1. vec! 创建一个可变长度的向量。此时由 a 管理这块像素存储。inspect 只借用切片，函数返回后仍然可以操作 a。
2. `let b = a;` 把向量的所有权移到 b。此时插入 `inspect(&a);`，运行会得到 E0382。旧名字已经不能再用，删掉插入的语句。
3. Arc::new 再次接手向量。Arc 可以在线程间安全地维护引用计数。clone 多产生一份持有权，两个指针指向同一个向量。ptr_eq 验证的是地址。
4. drop 主动交还一个持有权。最后一个持有者离开作用域，里面的向量才会释放。

**一个小陷阱**　如果在创建 Arc 之前直接写 `let c = b.clone();`，那是 Vec 的 clone，会另建一份像素。看见 clone 时先问“我正在克隆什么类型？”大型图片的代价可能相差很大。

## 借用多久才算结束？

`inspect(&a)` 中的 `&` 表示暂时借给函数看，接收方不能通过这份借用修改内容。想临时改内容，用 `&mut`。下面是独立实验，可以临时放进 main 开头，完成后移除。

<div class="mf-instruction">临时放进 examples/ownership.rs 的 main 开头</div>

```rust
let mut samples = vec![20_u8, 40];
let view = &samples;
println!("改前 {view:?}");
let editor = &mut samples;
editor[0] = 60;
println!("改后 {samples:?}");
```

`view` 最后一次被读取在第三行，接下来可以独占地借给 editor。把第三行挪到第五行后再编译。旧的只读借用稍后还要使用，同时又想通过 editor 修改，编译器会拒绝。把第三行移回原处就解决了。

这就是这里需要理解的**生命周期**，一个引用在哪一段代码里必须保持有效。在同一时间，同一份数据可以有多个普通只读借用，或一个独占的可变借用。这里不需要手写生命周期标注。

## 看到 Arc 时，想一张共享照片

`Arc` 后面的尖括号写它保管的内容。比如 `Arc<Vec<u8>>` 从里面读，先是一颗像素，再是一整份像素列表，外面是可以共享它的持有者。`Arc::clone` 让另一个人也能拿着同一张照片。

| 运行完哪一行 | 哪些名字现在能访问这份向量 | 共有几个 Arc 持有者 |
|---|---|---:|
| `let b = a;` | b，a 已经不能用 | 0 |
| `let shared = Arc::new(b);` | shared，b 已经交出去了 | 1 |
| `let other = Arc::clone(&shared);` | shared 和 other | 2 |
| `drop(other);` | 只剩 shared | 1 |

`assert!(条件)` 和见过的 `assert_eq!` 类似，只是这次只检查一个条件是否为 true。这里检查两个名字是否指向同一个对象。即使两张照片的像素完全相同，分别复制出两张独立照片也不能通过这个地址检查。

## 从这段代码走向异步任务

假设你把一张图交给后台任务，外层函数很快返回。后台若还借用一个已经销毁的局部变量就危险了。后面我们会用 async move 让任务带走它需要的值。任务需要共同读一份内容时，给它们各自的 Arc。

Arc 只保证持有关系安全。若要一起写计数器，还得使用原子整数或锁。相机实战里会用到这一点。

**复习**　把 drop(other) 移到 ptr_eq 前面会怎样？other 已经被交给 drop，再借用会报错。编译器提前帮我们查出了这个问题。
