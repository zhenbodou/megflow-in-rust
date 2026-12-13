# 用 Rust 从零实现 MegFlow 的核心机制

[在线阅读](https://zhenbodou.github.io/megflow-in-rust/) · [第一课](https://zhenbodou.github.io/megflow-in-rust/start.html) · [练习包](https://zhenbodou.github.io/megflow-in-rust/checkpoints.html)

这是一套可以逐章跟写的中文 mdBook，包含 Rust 教学框架 MiniFlow、23 个可运行示例和 10 份分阶段练习工程。[源码对照](src/reference.md)说明与原版的差异。

## 第一次写代码

先打开书的首页，拖动两个亮度滑块。再从[第一课](src/start.md)开始，跟着输入三行 Rust。前四课只用 rustc，不需要下载第三方库。练习写在独立的 practice 目录，遇到问题可查[排错页](src/help.md)或使用[对应阶段的工程](src/checkpoints.md)。

安装 mdBook 后，在项目根目录执行以下命令，打开生成的 book/index.html。已经拿到完整离线书的读者只需解压，双击里面的 index.html。

```bash
mdbook build
```

## 验证成品

使用稳定版 Rust 和 Cargo。以下命令在成品根目录执行。首次构建需要准备依赖。

```bash
cargo run --example pipeline
cargo run --example two_nodes
cargo run --example graph
cargo run --example camera
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
```

## 更新教学材料

- [目录](src/SUMMARY.md)按练习顺序排列。engine 是库，examples 是可运行的答案，flows 是图纸，tests 是测试。修改被 mdBook 按行引入的代码时，同步检查章节中截取的起止位置。
- [练习包生成脚本](teaching/package.sh)需要 sh 和 zip。改动库、示例或配置后，执行 `sh teaching/package.sh`，再运行 `mdbook build`。下载包仅含各阶段所需的源码和配置。
- 三种互动练习的规则来自 [Rust 源文件](teaching/widgets.rs)。浏览器使用预编译的 WebAssembly 和本地界面脚本。它们演示教学场景，完整的异步图仍在 Cargo 中运行。仅修改互动规则时才需要本机的 wasm32-unknown-unknown 工具链。执行 `sh teaching/build-widgets.sh` 会先运行三项测试，再更新内嵌模块。最后执行 `mdbook build`。

## 发布

推送到 `main` 后，[Pages 工作流](.github/workflows/pages.yml)使用 mdBook 0.5.4 生成静态网页，并将 `book/` 发布到 GitHub Pages。也可以在仓库 Actions 的 Publish mdBook 页面手动运行。
