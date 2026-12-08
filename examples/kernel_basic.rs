#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    reason = "示例程序允许直接断言与 expect"
)]
//! 最小消费者路径：生命周期转换、关停信号与错误分类。
//!
//! ```bash
//! cargo run -p kernel --example kernel_basic
//! ```

use std::time::Duration;

use kernel::{ComponentState, ErrorKind, ShutdownSignal, XError};

fn main() {
    let err = XError::invalid("bad input");
    assert_eq!(err.kind(), ErrorKind::Invalid, "错误分类应为 Invalid");
    assert!(!err.is_retryable(), "Invalid 错误不可自动重试");

    assert!(
        ComponentState::Created.can_transition_to(ComponentState::Starting),
        "Created 到 Starting 应为合法状态转换"
    );
    let next = ComponentState::Created
        .try_transition(ComponentState::Starting)
        .expect("Created → Starting is legal");
    assert_eq!(next, ComponentState::Starting, "转换结果应为 Starting");

    let (guard, signal) = ShutdownSignal::new();
    assert!(!signal.is_triggered(), "新创建的关停信号初始应未触发");
    guard.trigger();
    assert!(signal.is_triggered(), "触发后关停信号应立即变为已触发");
    assert!(
        signal.wait_timeout(Duration::from_millis(10)).expect("deadline 可表示"),
        "已触发信号的超时等待应返回 true"
    );

    let profile = std::env::var("KERNEL_LIVE_PROFILE").unwrap_or_else(|_| "development".into());
    #[expect(clippy::print_stdout, reason = "示例程序需要向标准输出展示运行结果")]
    {
        println!("kernel-consumer: ok state={next:?} shutdown_triggered=true profile={profile}");
    }
}
