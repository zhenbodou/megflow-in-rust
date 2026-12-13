# 原版源码对照与边界

阅读基准为 [MegEngine/MegFlow 的 41cb9f8 版本](https://github.com/MegEngine/MegFlow/tree/41cb9f85828aa080f6004674904fe430d8268052/flow-rs)。这套练习独立实现了其中一部分静态图机制。建议先打开官方例子，找到你刚写过的概念，再进入具体模块。

| 对照入口 | 在原版找什么 | 教学版对应位置与差异 |
|---|---|---|
| [graph.rs 示例](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/examples/graph.rs) | Transport、端口声明、注册、cloned、启动 | examples/graph.rs 用 Tokio。显式 register 和 Ports 代替原版派生宏及注册宏 |
| [配置结构](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/src/config/presentation.rs) | main、graphs、nodes、connections、具名输入输出 | engine/config.rs 支持书中静态字段。未实现 include、全局节点和资源配置。额外节点字段存入 args，不自动产生功能 |
| [信封](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/src/envelope/envelope.rs) | EnvelopeInfo、共享元数据、seal | engine/envelope.rs 用共享载荷和运行时类型检查，未实现原版空信封和取走消息的所有语义 |
| [静态子图测试](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/tests/01-subgraph.rs) | 两路输入怎样进入同一个子图 | flows/sum.toml 复现连接结构，用自己的加法节点。子图在构建时展开，边界直连父图 |
| [广播](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/src/node/bcast.rs)、[地址分发](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/src/node/demux.rs) | 发送给全部接收者与只发给一个地址 | 自动广播可接多个下游。手写 Bcast 和 Demux 固定两个出口，端口拼写为教学约定，未知地址报错 |
| [重排](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/src/node/reorder.rs) | partial_id、序号和缓存 | engine/builtin.rs 采用从零连续递增的规则，重复和可检测的缺号返回错误 |

## 值得继续做的三个实验

1. **共享资源。** 先把相机示例的计数器换成由名字查找的资源，再比较原版 [resource 目录](https://github.com/MegEngine/MegFlow/tree/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/src/resource)。需要解决资源类型、初始化顺序、共享范围和释放时机。
2. **动态子图。** 先读[动态子图测试](https://github.com/MegEngine/MegFlow/blob/41cb9f85828aa080f6004674904fe430d8268052/flow-rs/tests/02-dyn-subgraph.rs)。想象同一服务临时接入多路摄像机，列出每一路何时创建图、如何按地址路由、何时回收任务。现有静态 expand 在启动前就完成全部实例化。
3. **工程化。** 给每个节点加输入数、输出数和等待时间的测量。当前程序没有原版调试器、跨语言绑定、插件加载、视频解码或模型推理。长时间运行要额外处理停止信号、缓存上限和阻塞计算。

## 最终目录核对

<div class="mf-instruction read">示意图 · 不用输入</div>

```text
Cargo.toml
engine/
  lib.rs  envelope.rs  actor.rs  builtin.rs  config.rs  graph.rs
flows/
  basic.toml  sum.toml  camera.toml  lab.toml
examples/
  hello.rs  brightness.rs  loops.rs  first.rs  pipeline.rs
  ownership.rs  parcel.rs  outcome.rs  lamp/main.rs  lamp/meter.rs
  message.rs
  pause.rs  channel.rs  actions.rs  actor.rs  order.rs
  two_nodes.rs  config.rs  factory.rs  pairs.rs
  graph.rs  sum.rs  camera.rs  lab.rs
tests/
  runtime.rs
```

学习时临时创建的 `lookup.rs` 和 `empty.rs` 可以保留在自己的 examples 里，它们只在相应章节出现。

若某个类型找不到，核对 engine/lib.rs 是否导出了这五个模块。顺序可以不同。

<div class="mf-instruction">只对照 · 完成后的 engine/lib.rs</div>

```rust
{{#include ../engine/lib.rs}}
```
