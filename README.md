# tool-retry-policy

[![crates.io](https://img.shields.io/crates/v/tool-retry-policy.svg)](https://crates.io/crates/tool-retry-policy)

Declarative retry policy primitive. Tells you Retry(duration) or
GiveUp; you run the actual call. Exponential backoff, deterministic
jitter, per-policy attempt cap.

```rust
use tool_retry_policy::{Policy, Decision};
use std::time::Duration;
let p = Policy::default();
match p.next(2) {
    Decision::Retry(d) => println!("sleep {d:?}"),
    Decision::GiveUp => {},
}
```

Zero deps. MIT or Apache-2.0.
