# kernel

`kernel` 提供共享错误分类与组件关停信号。采用 Rust 2024，最低 Rust 版本为 1.88。

- `src/` 实现共享错误分类与组件关停信号。
- `tests/` 验证公开接口和行为契约。
- `benches/` 测量关键路径性能。
- `examples/` 演示消费方调用方式。
- `docs/` 说明接口和语义契约。
- `Cargo.toml` 声明依赖和构建目标。
- `fixtures/consumer/` 提供独立消费方样例。
- `scripts/` 提供 Node.js 验证回执脚本。
- [.github/](.github/CLAUDE.md) 提供 GitHub 主线的 PR 模板。
- [.gitlab/](.gitlab/CLAUDE.md) 定义本仓的 Rust 验证作业。
- [.gitlab-ci.yml](.gitlab-ci.yml) 引入固定版本的共享模板和本仓作业。
