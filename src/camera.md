# 从像素到两路结果

回到开头的摄像机问题。我们要证明三帧只算三次平均数，并让日志节点和判断节点同时拿到结果。

## 拿出一开始写的流水线

打开 [pipeline.rs 那一页](pipeline.md)。先把两个版本的三处工作对上号，后面看到新名字时就知道它负责哪件事。

| 当时你写的是 | 现在由谁做 | 新加的责任 |
|---|---|---|
| `average(pixels)` | Mean | 从端口取出图片，保留帧号，统计计算次数 |
| `label(value)` | Threshold | 从配置里读取判断界线 |
| `println!` 同时显示两种结果 | log 和 status 两个出口 | 分开接收两路数据，最后一起展示 |

平均值和判断规则都没变。这里真正值得检查的地方是，第二个消费者有没有让我们不得不重复计算。

## 先预测第二帧会发生什么

依次选择下方的五个位置。先盯着右边的帧号，再读一遍中间的内容。这里展示一帧在各处的值，两个出口没有固定的先后顺序。

{{#include ../theme/steps/camera.html}}

## 第一步，把计算藏进子图

新建 flows/camera.toml。

<div class="mf-instruction">新建 flows/camera.toml</div>

```toml
{{#include ../flows/camera.toml}}
```

读这条路径时把每一层的名字带上。外部 in 连到 sensor:pixels，sensor 的类型是 Measure，Measure 的 pixels 连到 mean:inp。计算结果从 mean:out 出来，对外叫 value。父图看到的是 sensor:value，再把结果广播给 record 和 judge。

## 第二步，实现算平均值的节点

新建 examples/camera.rs，先写导入和第一种节点。

<div class="mf-instruction">新建 examples/camera.rs</div>

```rust
{{#include ../examples/camera.rs:1:7}}
{{#include ../examples/camera.rs:mean}}
```

Mean(...) 把共享计数器保存在第 0 个字段。frame 的具体内容是 `Arc<Vec<u8>>`。iter() 依次借出像素，copied 把 &u8 变回 u8，map(u64::from) 扩宽每个像素，sum 汇总。这与[像素练习](first.md)里的循环做相同的计算。

| 把 `[80, 120]` 放进这段表达式 | 此时产生的值 |
|---|---|
| `pixels.iter()` | 依次借出两个像素 |
| `.copied()` | 依次得到两个 u8，80 和 120 |
| `.map(u64::from)` | 两个值都扩成 u64 |
| `.sum::<u64>()` | 200 |
| 除以像素个数 | 100 |

前三步描述怎么逐项处理，不用为每一行额外创建一整份图片。sum 需要结果时，前面的步骤才逐项推进。检查空帧要放在除法前，此处选择返回带帧号的错误。

fetch_add 用一次原子操作把计数加一。这里只统计次数，不依赖这个计数来决定其他数据什么时候可见，因此使用 Relaxed。最后会等待任务完成再读取计数。共享方式是工厂捕获 Arc，并未实现原版通过配置管理资源的完整机制。

## 第三步，加入可调阈值

在同一文件末尾追加。

<div class="mf-instruction">追加到 examples/camera.rs</div>

```rust
{{#include ../examples/camera.rs:threshold}}
```

self.0 是创建节点时传入的阈值。n 是 `Arc<u64>`，用 *n 读数。两条分支返回的都是字符串字面量，它们在程序运行期间一直有效，所以稍后接收类型写成 &'static str。如果把节点改成生成 String，接收端也需要同步更改。

## 第四步，把出口的内容收进列表

继续追加到文件末尾。

<div class="mf-instruction">追加到 examples/camera.rs</div>

```rust
{{#include ../examples/camera.rs:45:51}}
```

`item.msg` 是共享指针。`(*item.msg).clone()` 先读里面的 T，再克隆内容，最后得到 `Vec<T>`。这里两个 T 分别是整数和只读文字引用。若处理很大的图像，复制内容前要考虑内存开销。

## 第五步，登记两个工厂并读取阈值

继续追加，下一段 main 还没写完，等第六步之后再运行。

<div class="mf-instruction">追加到 examples/camera.rs · main 的开头</div>

```rust
{{#include ../examples/camera.rs:53:74}}
```

跟踪注册 Mean 时的两次克隆。第一次把一个句柄留在 main 用于读结果，把另一个用 move 交给工厂。第二次发生在工厂被调用时，给具体实例一个句柄。这样即使有多个实例，也能累加到同一个计数器。

Threshold 的工厂先从 args 找 limit，as_integer 检查是整数，try_into 再检查能否转成无符号数。把配置改成 limit = -1 会在建图时失败。这个数字不会进入处理循环。

## 第六步，一边发数据，一边读完两个出口

追加 main 剩下的部分。`enumerate()` 自动给三帧分配从零开始的下标。`to_vec()` 把固定长度数组换成接收方约定的向量。

<div class="mf-instruction">追加到 examples/camera.rs · main 的后半段</div>

```rust
{{#include ../examples/camera.rs:75:99}}
```

collect 是本例的小助手。它只为展示结果保留所有输出，适合有限输入。两个出口必须一起消费。假如先读完日志再读判断，判断出口可能填满，广播因此停住，日志也等不到结束。

执行 `cargo run --example camera`。

<div class="mf-instruction read">对照输出 · 不用输入</div>

```text
平均亮度 [30, 100, 180]，判断 ["偏暗", "正常", "正常"]，计算 3 次
```

**验收**　将 limit 从 100 改到 101。仅第二个判断应从正常变成偏暗。三条亮度和计算次数应保持不变。把阈值改回去。若要处理真实摄像头，下一步需要图像解码、逐条消费、停止信号和容量规划，本章没有引入相机依赖。
